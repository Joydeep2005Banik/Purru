# Purru

**Purru** is an ultra-lightweight, open-source 2D pixel-art desktop pet written in Rust that lives quietly along the bottom edge of your screen as a cozy companion while you work—built in memory of a beloved ginger-and-white cat.

---

## Current Features (`v0.1.0` — Linux / Fedora)

- **Strict Bottom-Edge Grounding & Click-Through Overlay:**
  - Anchors flush to the bottom edge of your primary monitor (`--anchor screen-bottom`, default) or the top edge of your taskbar/panel (`--anchor workarea`).
  - Uses native Wayland (`zwlr_layer_shell_v1` with an empty `wl_region` input mask) and an X11 fallback (`x11rb` + `XFixes` empty input region) so mouse clicks, drags, and typing pass straight through to windows underneath.
- **Smooth Animations & Natural Cat Behavior:**
  - Delta-time (`dt`) decoupled sprite animation and horizontal movement with crisp nearest-neighbor pixel scaling and automatic left/right mirroring.
  - Breadth-first state-machine transition routing prevents abrupt cuts (e.g., `sleep` → `sit` → `idle` → `walk`), while `once` clips (`jump`, `stretch`) always complete cleanly back to the paw baseline.
  - Weighted cat behavior engine across 8 built-in behaviors (`idle`, `walk`, `run`, `sit` & tail wag, `sleep`, `jump`, playful `bat`, and full-body arch & `stretch`) with anti-repetition decay and zoomie cooldowns.
- **System Control Tray:**
  - Registers a lightweight D-Bus `StatusNotifierItem` tray icon with instant main-loop wakeup and menu controls:
    - **Nap (Sleep) / Wake Up** — smoothly curls up to nap or wakes back up
    - **Size** — `Small (0.75x)`, `Default (1.0x)`, `Large (1.25x)`, `XL (1.5x)`
    - **Coat** — select `Mochi (Orange Tabby)` or custom coats discovered on disk
    - **Quit Purru** — exits cleanly
- **Minimal Resource Footprint:**
  - Pure-CPU 2D `wl_shm` / X11 surface blitting with adaptive sleep between idle frames—no Electron, WebView, or GPU driver allocation (~6.7 MB RSS and ~0.1% CPU measured on Fedora KDE Plasma Wayland).

---

## Installation & Usage (Fedora / Linux)

Download packages from the **[`v0.1.0` Release](https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0)** or browse all versions on the **[Releases](https://github.com/Joydeep2005Banik/Purru/releases)** page.

### Option 1: Fedora RPM (Recommended on Fedora)
Install directly via `dnf` (installs `/usr/bin/purru`, desktop launcher entry, and icons):
```bash
sudo dnf install https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-x86_64.rpm
```
*(Or download `purru-0.1.0-1.x86_64.rpm` from the `v0.1.0` release page and run `sudo dnf install ./purru-0.1.0-1.x86_64.rpm`.)*

### Option 2: Portable AppImage (No Install Required)
Download `Purru-x86_64.AppImage` from the [`v0.1.0` release](https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0), make it executable, and run:
```bash
chmod +x Purru-x86_64.AppImage
./Purru-x86_64.AppImage
```

### Option 3: User-Local Terminal Installer (Any x86_64 Linux Distro)
Installs `purru`, `purru.desktop`, and icons into `~/.local/bin` and `~/.local/share` from `purru-linux-x86_64.tar.gz` without `sudo`:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh
```
To uninstall:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh -s -- --uninstall
```

### Launching & CLI Options
After installing via `.rpm` or `install.sh`, launch **Purru** from your desktop application launcher/search bar, or from the terminal:
```bash
purru
```

Supported CLI flags:
- `purru --anchor screen-bottom|workarea` — bottom edge anchoring mode (default: `screen-bottom`)
- `purru --scale <factor>` — display scale multiplier in `0.5..=4.0` (default: `1.0`)
- `purru --pet <id>` — coat ID to load (default: `orange_tabby`)
- `purru --pet-dir <path>` — extra directory to scan for custom coats
- `purru --state <name>` — starting state (`idle`, `walk`, `run`, `sit`, `sleep`, `jump`, `bat`, `stretch`)
- `purru --no-tray` — run without the system tray icon
- `purru --quit` — cleanly stop a running Purru instance

---

## Developer Extensibility

Purru separates core behavior from assets using a data-driven manifest (`assets/pets/<coat_id>/pet.toml`) and pre-keyed sprite atlas (`assets/pets/<coat_id>/atlas.png`):
- Drop a green-screen sprite sheet at `assets/raw/<coat_id>/sprite.png` and run `cargo xtask pack-sprite --pet <coat_id>` to chroma-key, baseline-align, and pack `atlas.png` + `pet.toml`.
- Add new `[states.<name>]` rows and transition edges directly in `pet.toml` without touching the rendering or windowing crates.
- At runtime, Purru also checks `./assets/pets`, `$XDG_DATA_HOME/purru/pets` (`~/.local/share/purru/pets`), and `--pet-dir`.

See **[CONTRIBUTING.md](CONTRIBUTING.md)** for full build instructions, schema details, and contribution guidelines.

---

## Roadmap

| Milestone | Summary | Status |
| :--- | :--- | :--- |
| Fedora / Linux `v0.1.0` | Wayland `wlr-layer-shell` + X11 fallback, 8-state FSM, D-Bus tray, RPM/AppImage/tarball | **Released** |
| Multi-Cat Roster | Black, Pure White, Gray, and Pure Orange cats with coat-specific personality weights | Planned |
| Subtle Audio Cues | Optional 1–3s low-frequency purrs & meows + Sound/Mute tray toggle | Planned |
| Interactive Repositioning | Grab and drop Purru onto an empty taskbar spot so icons stay uncovered | Planned |
| Windows & macOS | Native Win32 & AppKit overlay backends with `.exe`/`.msi` and `.app`/`.dmg` releases | Planned |

---

## Project Links
- **[ROADMAP.md](ROADMAP.md)** — Detailed upcoming milestones
- **[CHANGELOG.md](CHANGELOG.md)** — Release history
- **[CONTRIBUTING.md](CONTRIBUTING.md)** — Local build, sprite packing, and PR guide
- **[LICENSE](LICENSE)** — MIT License (`Copyright (c) 2026 Joydeep Banik`)
