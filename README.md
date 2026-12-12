# Purru

Cozy, ultra-lightweight 2D pixel-art desktop pet written in Rust.

## Features
- **Strict bottom-edge grounding & click-through overlay:** Anchors to the bottom edge of your primary monitor (`--anchor screen-bottom`, default, overlapping panels) or taskbar top edge (`--anchor workarea`), with an empty OS input region so clicks and typing pass straight through.
- **Smooth cat-like behavior:** Delta-time (`dt`) decoupled frame pacing with BFS state-transition routing (`sleep -> sit -> stretch -> idle -> walk`) so animations never cut abruptly.
- **Ultra-lightweight footprint:** Pure-CPU 2D `wl_shm` / X11 overlay with adaptive sleep between frames (no Electron, WebView, or GPU context overhead).
- **Developer-extensible:** Drop new rows or new coat folders (`atlas.png` + `pet.toml`) under `assets/pets/` or run `cargo xtask pack-sprite`.

## Quick Start (Linux / Fedora)
Run from source:
```bash
cargo run --release -p purru-app
```

CLI options:
- `purru --anchor screen-bottom|workarea` (default: `screen-bottom`)
- `purru --scale 1.0`
- `purru --pet orange_tabby`
- `purru --pet-dir ./assets/pets`
- `purru --quit` (cleanly stops a running instance)

## Adding New Behaviors or Coats
1. Add a new row to `assets/raw/<coat>/sprite.png` and run `cargo xtask pack-sprite --pet <coat>`.
2. Declare the new `[states.<name>]` block and valid `transitions` in `assets/pets/<coat>/pet.toml`.

## Packaging
- **Fedora RPM:** `cargo xtask build-rpm` → `dist/purru-0.1.0-1.x86_64.rpm`
- **AppImage:** `cargo xtask build-appimage` → `dist/Purru.AppDir` (and `dist/Purru-x86_64.AppImage` when `appimagetool` is present)

