# Purru

Cozy, ultra-lightweight 2D pixel-art desktop pet written in Rust.

## Features
- **Strict bottom-edge grounding & click-through overlay:** Anchors to the bottom edge of your primary monitor (`--anchor screen-bottom`, default, overlapping panels) or taskbar top edge (`--anchor workarea`), with an empty OS input region so clicks and typing pass straight through.
- **Smooth cat-like behavior:** Delta-time (`dt`) decoupled frame pacing with BFS state-transition routing (`sleep -> sit -> stretch -> idle -> walk`) so animations never cut abruptly.
- **System tray control:** Toggle **Nap (Sleep) / Wake Up**, change **Size**, switch **Coat**, or **Quit Purru** from the tray icon.
- **Ultra-lightweight footprint:** Pure-CPU 2D `wl_shm` / X11 overlay with adaptive sleep between frames (no Electron, WebView, or GPU context overhead).
- **Developer-extensible:** Drop new rows or new coat folders (`atlas.png` + `pet.toml`) under `assets/pets/` or run `cargo xtask pack-sprite`.

---

## Install (Linux)

### Option 1: One-Line Terminal Install (Any Linux Distro)
Installs `purru`, the desktop launcher entry, and icons into `~/.local/bin` and `~/.local/share`:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh
```
To uninstall:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh -s -- --uninstall
```

### Option 2: Fedora / RHEL (`.rpm` from Releases)
```bash
sudo dnf install https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-x86_64.rpm
```

### Option 3: Portable AppImage (No Install)
Download `Purru-x86_64.AppImage` from the [Releases](https://github.com/Joydeep2005Banik/Purru/releases) page, then run:
```bash
chmod +x Purru-x86_64.AppImage
./Purru-x86_64.AppImage
```

---

## CLI Options
- `purru --anchor screen-bottom|workarea` (default: `screen-bottom`)
- `purru --scale 1.0`
- `purru --pet orange_tabby`
- `purru --pet-dir ./assets/pets`
- `purru --quit` (cleanly stops a running instance)

## Adding New Behaviors or Coats
1. Add a new row to `assets/raw/<coat>/sprite.png` and run `cargo xtask pack-sprite --pet <coat>`.
2. Declare the new `[states.<name>]` block and valid `transitions` in `assets/pets/<coat>/pet.toml`.

## Building & Cutting a Release
Build locally:
- **Tarball:** `cargo xtask build-tarball` → `dist/purru-linux-x86_64.tar.gz`
- **Fedora RPM:** `cargo xtask build-rpm` → `dist/purru-x86_64.rpm`
- **AppImage:** `cargo xtask build-appimage` → `dist/Purru-x86_64.AppImage`

Publish an automated GitHub Release:
```bash
git tag v0.1.0
git push origin v0.1.0
```
