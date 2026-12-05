// Copyright (C) 2026 Jorge Andre Castro
// SPDX-License-Identifier: GPL-2.0-or-later

//! # embedded-sprites-macro
//!
//! Compile-time macro that decodes an image (PNG, BMP, JPEG, and any other
//! format supported by the [`image`] crate) and converts it into an RGB565
//! pixel array, ready to use as a sprite on an embedded display (SPI TFT,
//! color OLED, etc.). All decoding and format conversion happen at compile
//! time: there is no runtime cost and no `no_std` dependency required by the
//! end user, since only the generated `TokenStream` (a simple `u16` array or
//! tuple) ends up in the binary.
//!
//! ## Simple example
//!
//! ```ignore
//! use embedded_sprites_macro::include_png_as_rgb565;
//!
//! // The array type (and therefore its size, N = width * height) is inferred
//! // automatically by the compiler.
//! const LAMA: [u16; 4096] = include_png_as_rgb565!("assets/lama.png");
//! ```
//!
//! ## With dimensions
//!
//! If you also need the image width and height (for blitting, for example),
//! use [`include_png_as_rgb565_sized`]:
//!
//! ```ignore
//! use embedded_sprites_macro::include_png_as_rgb565_sized;
//!
//! // (width, height, RGB565 data)
//! const LAMA: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/lama.png");
//! let (width, height, pixels) = LAMA;
//! ```
//!
//! ## Transparency
//!
//! RGB565 has no alpha channel. Pixels with an alpha value below
//! [`ALPHA_THRESHOLD`] are therefore replaced with the magenta chroma key
//! color ([`CHROMA_KEY`], `0xF81F`), a common convention because this shade
//! rarely appears in a legitimate sprite. To render transparency, simply
//! skip pixels equal to this color when drawing.
//!
//! ## Path resolution
//!
//! The path passed to the macro is resolved relative to `CARGO_MANIFEST_DIR`
//! (the directory containing the `Cargo.toml` of the project invoking the
//! macro), regardless of the current working directory during compilation.

use image::GenericImageView;
use proc_macro::TokenStream;
use quote::quote;
use std::path::PathBuf;
use syn::{parse_macro_input, LitStr};

/// Chroma key color used to represent transparency in RGB565.
/// Pure magenta (`0xF81F`) is a common convention in embedded and retro game
/// development because this shade rarely appears in a legitimate sprite.
///
/// Not `pub`: a `proc-macro` crate can only export macros, not regular items
/// (constants, structs, functions, etc.). This constant remains available to
/// internal tests through `super::*`.
const CHROMA_KEY: u16 = 0xF81F;

/// Alpha threshold (0-255) below which a pixel is considered transparent and
/// replaced with [`CHROMA_KEY`].
const ALPHA_THRESHOLD: u8 = 128;

/// Converts an RGBA8888 pixel to RGB565, handling transparency with a chroma
/// key.
fn rgba8888_to_rgb565(r: u8, g: u8, b: u8, a: u8) -> u16 {
    if a < ALPHA_THRESHOLD {
        return CHROMA_KEY;
    }

    let r5 = (r >> 3) as u16 & 0x1F;
    let g6 = (g >> 2) as u16 & 0x3F;
    let b5 = (b >> 3) as u16 & 0x1F;

    (r5 << 11) | (g6 << 5) | b5
}

/// Resolves the path passed to the macro relative to the user's project root
/// (where their `Cargo.toml` is located).
fn resolve_manifest_path(relative_path: &str) -> PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let mut path = PathBuf::from(manifest_dir);
    path.push(relative_path);
    path
}

/// Loads an image from the given path and returns its dimensions and pixels
/// converted to RGB565 (stored row by row, from top to bottom and left to
/// right), or an error message ready to be injected into `compile_error!`.
fn load_and_convert(relative_path: &str) -> Result<(u32, u32, Vec<u16>), String> {
    let image_path = resolve_manifest_path(relative_path);

    let img = image::open(&image_path).map_err(|e| {
        format!(
            "could not open image {} (resolved to {:?}): {e}",
            relative_path, image_path
        )
    })?;

    let (width, height) = img.dimensions();

    if width == 0 || height == 0 {
        return Err(format!(
            "image {:?} has a zero dimension ({width}x{height})",
            image_path
        ));
    }

    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            let p = img.get_pixel(x, y);
            pixels.push(rgba8888_to_rgb565(p.0[0], p.0[1], p.0[2], p.0[3]));
        }
    }

    Ok((width, height, pixels))
}

/// Loads an image at compile time and evaluates to an RGB565 pixel array
/// `[u16; N]`, where `N = width * height`.
///
/// # Syntax
///
/// ```ignore
/// include_png_as_rgb565!("relative/path/from/Cargo.toml.png")
/// ```
///
/// If you also need the image dimensions, use
/// [`include_png_as_rgb565_sized!`](macro@include_png_as_rgb565_sized).
///
/// # Errors
///
/// If the file does not exist, cannot be decoded, or has a zero dimension,
/// the macro generates an explicit `compile_error!` (including the absolute
/// path searched and the cause). It never panics during compilation.
#[proc_macro]
pub fn include_png_as_rgb565(input: TokenStream) -> TokenStream {
    let relative_path = parse_macro_input!(input as LitStr).value();

    match load_and_convert(&relative_path) {
        Ok((_width, _height, pixels)) => quote! { [ #(#pixels),* ] }.into(),
        Err(err_msg) => {
            let err_msg = format!("include_png_as_rgb565!: {err_msg}");
            quote! { compile_error!(#err_msg) }.into()
        }
    }
}

/// Like [`include_png_as_rgb565!`](macro@include_png_as_rgb565), but
/// evaluates to a tuple `(width, height, [u16; N])` that includes the image
/// dimensions in pixels.
///
/// # Syntax
///
/// ```ignore
/// include_png_as_rgb565_sized!("relative/path/from/Cargo.toml.png")
/// ```
///
/// # Example
///
/// ```ignore
/// const LAMA: (u32, u32, [u16; 4096]) =
///     include_png_as_rgb565_sized!("assets/lama.png");
/// let (width, height, pixels) = LAMA;
/// ```
#[proc_macro]
pub fn include_png_as_rgb565_sized(input: TokenStream) -> TokenStream {
    let relative_path = parse_macro_input!(input as LitStr).value();

    match load_and_convert(&relative_path) {
        Ok((width, height, pixels)) => quote! { (#width, #height, [ #(#pixels),* ]) }.into(),
        Err(err_msg) => {
            let err_msg = format!("include_png_as_rgb565_sized!: {err_msg}");
            quote! { compile_error!(#err_msg) }.into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_pixel_is_converted() {
        // Pure red, opaque.
        assert_eq!(rgba8888_to_rgb565(0xFF, 0x00, 0x00, 0xFF), 0b1111_1000_0000_0000);
        // Pure green, opaque.
        assert_eq!(rgba8888_to_rgb565(0x00, 0xFF, 0x00, 0xFF), 0b0000_0111_1110_0000);
        // Pure blue, opaque.
        assert_eq!(rgba8888_to_rgb565(0x00, 0x00, 0xFF, 0xFF), 0b0000_0000_0001_1111);
    }

    #[test]
    fn transparent_pixel_becomes_chroma_key() {
        assert_eq!(rgba8888_to_rgb565(0x12, 0x34, 0x56, 0), CHROMA_KEY);
        assert_eq!(rgba8888_to_rgb565(0xFF, 0xFF, 0xFF, ALPHA_THRESHOLD - 1), CHROMA_KEY);
    }

    #[test]
    fn boundary_alpha_is_opaque() {
        // At exactly ALPHA_THRESHOLD, the pixel is considered opaque.
        assert_ne!(rgba8888_to_rgb565(0xFF, 0xFF, 0xFF, ALPHA_THRESHOLD), CHROMA_KEY);
    }
}