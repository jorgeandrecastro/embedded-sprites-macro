# embedded-sprites-macro

[![Crates.io](https://img.shields.io/crates/v/embedded-sprites-macro.svg)](https://crates.io/crates/embedded-sprites-macro)
[![Downloads](https://img.shields.io/crates/d/embedded-sprites-macro.svg)](https://crates.io/crates/embedded-sprites-macro)
[![Documentation](https://docs.rs/embedded-sprites-macro/badge.svg)](https://docs.rs/embedded-sprites-macro)
[![License: GPL-2.0-or-later](https://img.shields.io/crates/l/embedded-sprites-macro.svg)](LICENSE)

Macro de compilation Rust qui décode une image (PNG, BMP, JPEG, ...  tout ce
que supporte le crate [`image`](https://crates.io/crates/image)) et la
convertit en tableau de pixels **RGB565**, directement utilisable comme
sprite pour un écran embarqué (SPI TFT, OLED couleur, etc.).

Tout le décodage et la conversion de format se font **à la compilation** :
aucun coût à l'exécution, aucune dépendance supplémentaire dans le binaire
final — seul le tableau de `u16` généré atterrit dans votre firmware.

## Installation

```toml
[dependencies]
embedded-sprites-macro = "0.1"
```

## Utilisation

### Tableau simple

Le type du tableau (et donc sa taille `N = largeur × hauteur`) est déduit
automatiquement par le compilateur, vous n'avez rien à calculer à la main :

```rust
use embedded_sprites_macro::include_png_as_rgb565;

const LAMA: [u16; 4096] = include_png_as_rgb565!("assets/lama.png");
```

### Avec les dimensions

Si vous avez aussi besoin de la largeur et de la hauteur de l'image (pour du
blit sur écran, par exemple), utilisez `include_png_as_rgb565_sized!` :

```rust
use embedded_sprites_macro::include_png_as_rgb565_sized;

// (largeur, hauteur, données RGB565)
const LAMA: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/lama.png");

let (width, height, pixels) = LAMA;
```

## Résolution des chemins

Le chemin passé à la macro est résolu par rapport à `CARGO_MANIFEST_DIR`
(le dossier contenant le `Cargo.toml` du projet qui invoque la macro), donc
indépendamment du répertoire courant au moment de la compilation. Un chemin
comme `"assets/lama.png"` désigne donc `<racine_du_projet>/assets/lama.png`.

## Transparence

Le format RGB565 n'a pas de canal alpha. Les pixels dont l'alpha est
inférieur à 128 sont donc remplacés par une couleur **"chroma key"**
magenta (`0xF81F`)  une convention courante en développement
embarqué/rétrogaming, car cette teinte apparaît rarement dans un sprite
légitime. À l'affichage, il suffit d'ignorer les pixels égaux à cette
couleur pour obtenir un rendu avec transparence :

```rust
for &pixel in pixels.iter() {
    if pixel == 0xF81F {
        continue; // pixel transparent, on ne le dessine pas
    }
    // ... dessiner le pixel ...
}
```

## Erreurs

Si le fichier n'existe pas, ne peut pas être décodé, ou a une dimension
nulle, la macro génère un `compile_error!` explicite indiquant le chemin
relatif fourni et le chemin absolu réellement recherché jamais de panic
à la compilation.

```text
error: include_png_as_rgb565!: impossible d'ouvrir l'image assets/lama.png
       (résolue en "/home/vous/projet/assets/lama.png") : ...
```

## Pourquoi une `proc-macro` et pas un `build.rs` ?

Les deux approches sont valables. La macro évite d'avoir à écrire et
maintenir un script de build séparé, et garde la génération de sprite au
plus près du code qui l'utilise — pratique pour des petits projets ou des
bibliothèques de composants graphiques réutilisables.

## Limitations connues

- Le crate étant de type `proc-macro`, il ne peut exporter que des macros
  (contrainte du compilateur Rust) : pas de types ou fonctions publiques
  utilitaires pour l'instant.
- Aucun redimensionnement, rotation ou dithering n'est effectué : l'image
  source doit déjà être aux dimensions et à la palette souhaitées.
- Le tracking de dépendance (recompilation automatique si l'image change)
  n'est pas garanti par `cargo` pour les fichiers lus depuis une
  `proc-macro` ; en cas de doute après avoir modifié une image, faites
  `cargo clean -p embedded-sprites-macro` ou `touch` le fichier source qui
  invoque la macro.

## Licence

GPL-2.0-or-later :  voir [`LICENSE`](LICENSE).

Copyright (C) 2026 Jorge Andre Castro