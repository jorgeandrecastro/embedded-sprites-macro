// Copyright (C) 2026 Jorge Andre Castro
// SPDX-License-Identifier: GPL-2.0-or-later

//! # embedded-sprites-macro
//!
//! Macro de compilation qui décode une image (PNG, BMP, JPEG, ...  tout ce
//! que supporte le crate [`image`]) et la convertit en tableau de pixels
//! RGB565, directement utilisable comme sprite pour un écran embarqué (SPI
//! TFT, OLED couleur, etc.). Tout le décodage et la conversion de format se
//! font à la compilation : aucun coût d'exécution, aucune dépendance
//! `no_std` requise pour l'utilisateur final puisque seul le `TokenStream`
//! généré (un simple tableau de `u16`, ou un tuple) atterrit dans le
//! binaire.
//!
//! ## Exemple simple
//!
//! ```ignore
//! use embedded_sprites_macro::include_png_as_rgb565;
//!
//! // Le type du tableau (donc sa taille N = largeur * hauteur) est déduit
//! // automatiquement par le compilateur.
//! const LAMA: [u16; 4096] = include_png_as_rgb565!("assets/lama.png");
//! ```
//!
//! ## Avec dimensions
//!
//! Si vous avez aussi besoin de la largeur et de la hauteur de l'image (pour
//! du blit, par exemple), utilisez [`include_png_as_rgb565_sized`] :
//!
//! ```ignore
//! use embedded_sprites_macro::include_png_as_rgb565_sized;
//!
//! // (largeur, hauteur, données RGB565)
//! const LAMA: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/lama.png");
//! let (width, height, pixels) = LAMA;
//! ```
//!
//! ## Transparence
//!
//! Le format RGB565 n'a pas de canal alpha. Les pixels dont l'alpha est
//! inférieur à `[`ALPHA_THRESHOLD`]`sont donc remplacés par une couleur
//! "chroma key" magenta `([`CHROMA_KEY`], `0xF81F`)` une convention courante
//! car cette teinte apparaît rarement dans un sprite légitime. À
//! l'affichage, il suffit de ne pas dessiner les pixels égaux à cette
//! couleur pour obtenir un rendu avec transparence.
//!
//! ## Résolution des chemins
//!
//! Le chemin passé à la macro est résolu par rapport à `CARGO_MANIFEST_DIR`
//! (le dossier contenant le `Cargo.toml` du projet qui invoque la macro),
//! donc indépendamment du répertoire courant au moment de la compilation.

use image::GenericImageView;
use proc_macro::TokenStream;
use quote::quote;
use std::path::PathBuf;
use syn::{parse_macro_input, LitStr};

/// Couleur "chroma key" utilisée pour représenter la transparence en RGB565.
/// Magenta pur (`0xF81F`) est une convention très répandue en développement
/// embarqué/rétrogaming car cette teinte apparaît rarement dans un sprite
/// légitime.
///
/// Non `pub` : un crate `proc-macro` ne peut exporter que des macros, pas
/// des items normaux (const, struct, fn...). Cette constante reste
/// disponible dans les tests internes via `super::*`.
const CHROMA_KEY: u16 = 0xF81F;

/// Seuil alpha (0-255) en dessous duquel un pixel est considéré comme
/// transparent et remplacé par [`CHROMA_KEY`].
const ALPHA_THRESHOLD: u8 = 128;

/// Convertit un pixel RGBA8888 en RGB565, avec gestion de la transparence via
/// chroma key.
fn rgba8888_to_rgb565(r: u8, g: u8, b: u8, a: u8) -> u16 {
    if a < ALPHA_THRESHOLD {
        return CHROMA_KEY;
    }

    let r5 = (r >> 3) as u16 & 0x1F;
    let g6 = (g >> 2) as u16 & 0x3F;
    let b5 = (b >> 3) as u16 & 0x1F;

    (r5 << 11) | (g6 << 5) | b5
}

/// Résout le chemin donné à la macro par rapport au dossier racine du projet
/// de l'utilisateur (là où se trouve son `Cargo.toml`).
fn resolve_manifest_path(relative_path: &str) -> PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let mut path = PathBuf::from(manifest_dir);
    path.push(relative_path);
    path
}

/// Charge une image au chemin donné et retourne ses dimensions ainsi que ses
/// pixels convertis en RGB565 (rangés ligne par ligne, de haut en bas et de
/// gauche à droite), ou un message d'erreur prêt à être injecté dans un
/// `compile_error!`.
fn load_and_convert(relative_path: &str) -> Result<(u32, u32, Vec<u16>), String> {
    let image_path = resolve_manifest_path(relative_path);

    let img = image::open(&image_path).map_err(|e| {
        format!(
            "impossible d'ouvrir l'image {} (résolue en {:?}) : {e}",
            relative_path, image_path
        )
    })?;

    let (width, height) = img.dimensions();

    if width == 0 || height == 0 {
        return Err(format!(
            "l'image {:?} a une dimension nulle ({width}x{height})",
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

/// Charge une image à la compilation et s'évalue en un tableau `[u16; N]` de
/// pixels au format RGB565, où `N = largeur * hauteur`.
///
/// # Syntaxe
///
/// ```ignore
/// include_png_as_rgb565!("chemin/relatif/depuis/Cargo.toml.png")
/// ```
///
/// Si vous avez également besoin des dimensions de l'image, utilisez plutôt
/// [`include_png_as_rgb565_sized!`](macro@include_png_as_rgb565_sized).
///
/// # Erreurs
///
/// Si le fichier n'existe pas, ne peut pas être décodé, ou a une dimension
/// nulle, la macro génère un `compile_error!` explicite (chemin absolu
/// recherché + cause)  jamais de panic à la compilation.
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

/// Identique à [`include_png_as_rgb565!`](macro@include_png_as_rgb565), mais
/// s'évalue en un tuple `(largeur, hauteur, [u16; N])` incluant les
/// dimensions de l'image, en pixels.
///
/// # Syntaxe
///
/// ```ignore
/// include_png_as_rgb565_sized!("chemin/relatif/depuis/Cargo.toml.png")
/// ```
///
/// # Exemple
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
        // Rouge pur, opaque.
        assert_eq!(rgba8888_to_rgb565(0xFF, 0x00, 0x00, 0xFF), 0b1111_1000_0000_0000);
        // Vert pur, opaque.
        assert_eq!(rgba8888_to_rgb565(0x00, 0xFF, 0x00, 0xFF), 0b0000_0111_1110_0000);
        // Bleu pur, opaque.
        assert_eq!(rgba8888_to_rgb565(0x00, 0x00, 0xFF, 0xFF), 0b0000_0000_0001_1111);
    }

    #[test]
    fn transparent_pixel_becomes_chroma_key() {
        assert_eq!(rgba8888_to_rgb565(0x12, 0x34, 0x56, 0), CHROMA_KEY);
        assert_eq!(rgba8888_to_rgb565(0xFF, 0xFF, 0xFF, ALPHA_THRESHOLD - 1), CHROMA_KEY);
    }

    #[test]
    fn boundary_alpha_is_opaque() {
        // À exactement ALPHA_THRESHOLD, le pixel est considéré opaque.
        assert_ne!(rgba8888_to_rgb565(0xFF, 0xFF, 0xFF, ALPHA_THRESHOLD), CHROMA_KEY);
    }
}