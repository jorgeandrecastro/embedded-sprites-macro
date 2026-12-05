# embedded-sprites-macro

[![Crates.io](https://img.shields.io/crates/v/embedded-sprites-macro.svg)](https://crates.io/crates/embedded-sprites-macro)
[![Downloads](https://img.shields.io/crates/d/embedded-sprites-macro.svg)](https://crates.io/crates/embedded-sprites-macro)
[![Documentation](https://docs.rs/embedded-sprites-macro/badge.svg)](https://docs.rs/embedded-sprites-macro)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Rust compile-time macro that decodes an image (PNG, BMP, JPEG, and any other
format supported by the [`image`](https://crates.io/crates/image) crate) and
converts it into an **RGB565** pixel array, ready to use as a sprite on an
embedded display (SPI TFT, color OLED, etc.).

All decoding and format conversion happen **at compile time**: there is no
runtime cost or additional dependency in the final binary; only the generated
`u16` array ends up in your firmware.

## Installation

```toml
[dependencies]
embedded-sprites-macro = "0.2"
```

## Usage

### Simple array

The array type (and therefore its size, `N = width × height`) is inferred
automatically by the compiler, so there is no need to calculate it manually:

```rust
use embedded_sprites_macro::include_png_as_rgb565;

const LAMA: [u16; 4096] = include_png_as_rgb565!("assets/lama.png");
```

### With dimensions

If you also need the image width and height (for blitting to a display, for
example), use `include_png_as_rgb565_sized!`:

```rust
use embedded_sprites_macro::include_png_as_rgb565_sized;

// (width, height, RGB565 data)
const LAMA: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/lama.png");

let (width, height, pixels) = LAMA;
```

## Path resolution

The path passed to the macro is resolved relative to `CARGO_MANIFEST_DIR`
(the directory containing the `Cargo.toml` of the project invoking the
macro), regardless of the current working directory during compilation. A
path such as `"assets/lama.png"` therefore refers to
`<project-root>/assets/lama.png`.

## Transparency

RGB565 has no alpha channel. Pixels with an alpha value below 128 are
therefore replaced with the magenta **chroma key** color (`0xF81F`), a common
convention in embedded and retro game development because this shade rarely
appears in a legitimate sprite. To render transparency, simply skip pixels
equal to this color when drawing:

```rust
for &pixel in pixels.iter() {
    if pixel == 0xF81F {
        continue; // Transparent pixel; do not draw it.
    }
    // ... draw the pixel ...
}
```

## Errors

If the file does not exist, cannot be decoded, or has a zero dimension, the
macro generates an explicit `compile_error!` showing the supplied relative
path and the absolute path that was actually searched. It never panics during
compilation.

```text
error: include_png_as_rgb565!: could not open image assets/lama.png
       (resolved to "/home/you/project/assets/lama.png"): ...
```

## Why a `proc-macro` instead of a `build.rs`?

Both approaches are valid. The macro avoids writing and maintaining a
separate build script, and keeps sprite generation close to the code that
uses it. This is convenient for small projects and reusable graphics
component libraries.

## Known limitations

- Because this crate is a `proc-macro`, it can only export macros (a Rust
  compiler limitation); it cannot currently provide public utility types or
  functions.
- No resizing, rotation, or dithering is performed; the source image must
  already have the desired dimensions and palette.
- `cargo` does not guarantee dependency tracking (automatic recompilation
  when the image changes) for files read by a `proc-macro`. If needed after
  modifying an image, run `cargo clean -p embedded-sprites-macro` or `touch`
  the source file that invokes the macro.

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.

## Author

Jorge Andre Castro
