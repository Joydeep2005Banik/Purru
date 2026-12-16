<div align="center">

<img src="packaging/linux/icons/purru_256.png" alt="Purru Logo" width="110" />

# Purru

*A little pixel cat that roams, naps, and keeps you company along your screen border.*

<p>
  <img src="docs/images/purru-demo.webp" alt="Purru walking, hopping, and resting along the bottom screen border" width="460" />
</p>

A lightweight 2D pixel-art companion that walks, naps, and plays along the bottom edge of your screen while you work.

[![Latest Release](https://img.shields.io/badge/release-v0.1.0-orange?style=flat-square)](https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%26%20macOS%20planned-lightgrey?style=flat-square)](#download--releases)

[What It Does](#what-it-does) · [Behaviors](#behaviors) · [What's New](#whats-new-in-v010) · [Downloads](#download--releases) · [How It Works](#how-it-works) · [Architecture](#architecture--system-design) · [Roadmap](#roadmap)

</div>

---

## What It Does

- **Bottom-Border Grounded:** Anchors flush along the bottom edge of your primary monitor (`--anchor screen-bottom`) or taskbar (`--anchor workarea`), keeping paws grounded with zero floating mid-screen.
- **Click-Through Overlay:** Uses an empty Wayland `wl_region` (or X11 `XFixes` shape) input mask so clicks, drags, and typing pass straight through to apps underneath.
- **Natural Cat Behavior:** Decoupled delta-time (`dt`) animations route smoothly across `idle`, `walk`, `run`, `sit`, `sleep`, `jump`, `bat`, and `stretch` using weighted personality probabilities.
- **System Control Tray:** Adjust display size (`0.75x`–`1.5x`), toggle **Nap (Sleep) / Wake Up**, switch coats, or quit cleanly from the D-Bus system tray.
- **Ultra-Lightweight Footprint:** Pure-CPU 2D `wl_shm` / X11 blitting with adaptive idle sleep—no Electron or GPU driver bloat (~6.7 MB RAM, ~0.1% CPU on Fedora KDE Plasma Wayland).

---

## Behaviors

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="docs/images/behavior-walk.webp" alt="Purru walking along the taskbar" width="340" /><br />
        <sub><b>Walking</b></sub>
      </td>
      <td align="center">
        <img src="docs/images/behavior-run.webp" alt="Purru running along the taskbar" width="340" /><br />
        <sub><b>Zoomies & Running</b></sub>
      </td>
    </tr>
  </table>
  <table>
    <tr>
      <td align="center">
        <img src="docs/images/behavior-jump.webp" alt="Purru hopping playfully" width="220" /><br />
        <sub><b>Playful Hop</b></sub>
      </td>
      <td align="center">
        <img src="docs/images/behavior-play.webp" alt="Purru waving its paw playfully" width="220" /><br />
        <sub><b>Playful Pawing</b></sub>
      </td>
      <td align="center">
        <img src="docs/images/behavior-stretch.webp" alt="Purru arching and stretching" width="220" /><br />
        <sub><b>Big Stretch</b></sub>
      </td>
    </tr>
  </table>
  <table>
    <tr>
      <td align="center">
        <img src="docs/images/behavior-sit.webp" alt="Purru sitting and wagging its tail" width="220" /><br />
        <sub><b>Sitting & Tail Wag</b></sub>
      </td>
      <td align="center">
        <img src="docs/images/behavior-stand.webp" alt="Purru standing alertly" width="220" /><br />
        <sub><b>Curious Stand</b></sub>
      </td>
    </tr>
  </table>
</div>

---

## What's New in `v0.1.0`

**Purru `v0.1.0`** marks the initial Fedora & Linux release, shipping the embedded ginger-and-white cat (**Mochi**), `zwlr_layer_shell_v1` Wayland overlay + X11 fallback, 8-state smooth FSM transitions, D-Bus system tray controls, and standalone `.rpm`, `AppImage`, and `.tar.gz` packages.

See **[CHANGELOG.md](CHANGELOG.md)** or visit the **[v0.1.0 GitHub Release](https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0)** for full release notes.

---

## Download & Releases

**`v0.1.0`** is the **Latest & Stable** release on **[GitHub Releases](https://github.com/Joydeep2005Banik/Purru/releases/latest)** (checksums: [`SHA256SUMS.txt`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/SHA256SUMS.txt)).

| Platform / Distro | Direct Download Package | Install Type |
| :--- | :--- | :--- |
| **Fedora / RHEL / openSUSE** (`rpm`-based) | [`purru-x86_64.rpm`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-x86_64.rpm) | System-wide (`/usr/bin/purru` + App Menu) |
| **Ubuntu / Debian / Linux Mint / Pop!_OS** (`deb`-based, no `.deb` yet) | [`purru-linux-x86_64.tar.gz`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-linux-x86_64.tar.gz) + [`install.sh`](install.sh)<br />or [`Purru-x86_64.AppImage`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/Purru-x86_64.AppImage) | User-local (`~/.local` + App Menu) or portable single file |
| **Arch / Manjaro / Other Linux Distros** | [`Purru-x86_64.AppImage`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/Purru-x86_64.AppImage)<br />or [`purru-linux-x86_64.tar.gz`](https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-linux-x86_64.tar.gz) + [`install.sh`](install.sh) | Portable single file or rootless `~/.local` install + App Menu |
| **Windows** | — | Planned (see [ROADMAP.md](ROADMAP.md)) |
| **macOS** | — | Planned (see [ROADMAP.md](ROADMAP.md)) |

### Terminal Quick-Install

**Fedora / RHEL (`.rpm` via `dnf`):**
```bash
sudo dnf install https://github.com/Joydeep2005Banik/Purru/releases/latest/download/purru-x86_64.rpm
```

**Ubuntu / Debian / Linux Mint & Arch — User-Local Install (`~/.local` + App Menu):**
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh
```
*(Verifies `SHA256SUMS.txt` automatically and installs to `~/.local/bin/purru`.)*

**Ubuntu / Debian / Arch / Any Linux — Portable `AppImage` (No Install):**
```bash
curl -fLO https://github.com/Joydeep2005Banik/Purru/releases/latest/download/Purru-x86_64.AppImage && chmod +x Purru-x86_64.AppImage && ./Purru-x86_64.AppImage
```
*(Note: Newer Ubuntu/Debian releases may require `sudo apt install libfuse2` or `libfuse2t64` to run AppImages.)*

---

## How It Works

1. **Launch:** Open **Purru** from your desktop app launcher or run `purru` in your terminal (`--anchor`, `--scale`, `--pet`, `--quit`).
2. **Overlay:** Purru creates a frameless, transparent overlay anchored to the bottom monitor border with click-through passthrough enabled.
3. **Control:** Use the **Purru** system tray icon anytime to toggle **Nap (Sleep) / Wake Up**, change **Size**, switch **Coat**, or **Quit Purru**.

Read the full step-by-step usage and CLI reference in **[docs/GUIDE.md](docs/GUIDE.md)**.

---

## Build from Source

Requires Rust (`rustc`/`cargo`) on Fedora (`sudo dnf install rust cargo` or `rustup`), with zero extra C `-dev` libraries needed:

```bash
git clone https://github.com/Joydeep2005Banik/Purru.git
cd Purru
cargo test --workspace
cargo run --release -p purru-app
```

For deeper technical details, see **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** and **[docs/SYSTEM_DESIGN.md](docs/SYSTEM_DESIGN.md)**.

---

## Architecture & System Design

```mermaid
flowchart LR
    Assets["Coat Assets (pet.toml + atlas.png)"] --> App["purru-app (Event Loop + D-Bus Tray)"]
    App -->|"dt & State Step"| Core["purru-core (Animator, BFS FSM, Brain)"]
    Core -->|"Premultiplied BGRA Buffer"| App
    App -->|"Buffer, Position, Size & Present"| Platform["purru-platform (Wayland wlr-layer-shell / X11)"]
```

- **`purru-core` (`crates/purru-core/`):** OS-agnostic manifest loader, nearest-neighbor sprite blitter, BFS state router, and weighted cat behavior engine.
- **`purru-platform` (`crates/purru-platform/`):** Wayland (`zwlr_layer_shell_v1` + `wl_shm`) and pure-Rust X11 (`x11rb` + `XFixes`) click-through overlay backends.
- **`purru-app` (`crates/purru-app/`):** CLI entrypoint, adaptive frame-sleep loop, `eventfd` wakeup, and `zbus` D-Bus `StatusNotifierItem` tray.
- **`xtask` (`xtask/`):** Build-time sprite sheet chroma-key packer (`pack-sprite`) and `.rpm` / `AppImage` / `.tar.gz` packagers.

Deep-dive docs: **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** • **[docs/SYSTEM_DESIGN.md](docs/SYSTEM_DESIGN.md)**.

---

## Roadmap

- **`v0.1.0` (Released):** Core Fedora Linux release with default ginger-and-white cat, smooth state transitions, and tray controls.
- **Multi-Cat Roster:** Black, pure white, gray, and pure orange cats with unique coat-based behavior personalities.
- **Subtle Audio Cues:** Occasional 1–3s purrs and meows with a mute toggle in the system control tray.
- **Interactive Taskbar Repositioning & Cross-Platform Builds:** Drag-and-drop Purru along the taskbar to uncover hidden icons, plus standalone Windows and macOS releases.

View the full milestone plan in **[ROADMAP.md](ROADMAP.md)**.

---

## Contributing

Contributions, sprite coats, bug reports, and ideas are always welcome! Before contributing, please check:

- [How to Report a Bug](docs/REPORTING_BUGS.md) ([Bug Report Form](https://github.com/Joydeep2005Banik/Purru/issues/new?template=bug_report.yml))
- [How to Request a Feature](docs/FEATURE_REQUESTS.md) ([Feature Request Form](https://github.com/Joydeep2005Banik/Purru/issues/new?template=feature_request.yml))
- [Contributor Guidelines](CONTRIBUTING.md)
- [Contributor Roadmap](ROADMAP.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)

---

## Privacy & Security

- **Privacy:** Purru runs 100% locally with zero telemetry, zero analytics, zero network calls, and zero screen or keystroke capture—see **[PRIVACY.md](PRIVACY.md)**.
- **Security:** Verify official release artifacts against `SHA256SUMS.txt` and report vulnerabilities privately—see **[SECURITY.md](SECURITY.md)**.

---

## License & Contact

- **License:** Released under the [MIT License](LICENSE) (`Copyright (c) 2026 Joydeep Banik`).
- **Contact:** [GitHub Issues](https://github.com/Joydeep2005Banik/Purru/issues) • [@Joydeep2005Banik](https://github.com/Joydeep2005Banik)
