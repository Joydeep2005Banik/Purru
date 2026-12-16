# Purru User Guide

This guide covers installing, launching, controlling, and customizing **Purru** (`v0.1.0`) on Linux.

---

## 1. Installation

Download **`Purru-x86_64.AppImage`** (and `SHA256SUMS.txt`) from the **[v0.1.0 Release](https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0)** or the **[Releases](https://github.com/Joydeep2005Banik/Purru/releases)** page.

### Universal Terminal Installer (`install.sh` — Any Linux Distro)
Verifies `SHA256SUMS.txt`, extracts `Purru-x86_64.AppImage`, and installs `purru` into `~/.local/bin/purru` plus the desktop launcher entry and icon into `~/.local/share/` without `sudo`:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh
```
To uninstall:
```bash
curl -fsSL https://raw.githubusercontent.com/Joydeep2005Banik/Purru/main/install.sh | sh -s -- --uninstall
```

### Portable AppImage (Zero Install)
Run `Purru-x86_64.AppImage` directly from any location:
```bash
chmod +x Purru-x86_64.AppImage
./Purru-x86_64.AppImage
```
*(Newer Ubuntu/Debian releases may require `sudo apt install libfuse2` or `libfuse2t64` to execute AppImages directly; the `install.sh` one-liner works without FUSE.)*

---

## 2. Launching Purru

- **Desktop Launcher:** Search for **Purru** in your application launcher (e.g., KDE Application Launcher) after installing via `.rpm` or `install.sh`.
- **Terminal:** Run `purru` directly.

---

## 3. System Control Tray

Because Purru's overlay is 100% click-through, you control it from the **Purru** icon in your system tray (`org.kde.StatusNotifierItem`):

- **Nap (Sleep) / Wake Up:** Smoothly puts Purru to sleep (or wakes it back up immediately) through valid intermediate postures.
- **Size:** Switch display size live between `Small (0.75x)`, `Default (1.0x)`, `Large (1.25x)`, and `XL (1.5x)`.
- **Coat:** Select the active cat character (defaults to `Mochi (Orange Tabby)`, plus any custom coats discovered on disk).
- **Quit Purru:** Exits Purru cleanly and removes its PID file.

---

## 4. CLI Options

| Flag | Default | Description |
| :--- | :--- | :--- |
| `--anchor <mode>` | `screen-bottom` | `screen-bottom` (absolute bottom edge overlapping panels) or `workarea` (top edge of panel/taskbar). |
| `--scale <factor>` | `1.0` | Display scale multiplier (`0.5` to `4.0`, where `1.0` renders `128 × 112` cells). |
| `--pet <id>` | `orange_tabby` | Coat ID to load (embedded `orange_tabby` or custom directory name). |
| `--pet-dir <path>` | — | Extra directory to scan for custom `<coat>/pet.toml` + `atlas.png` coats. |
| `--state <name>` | `sit` | Starting state (`idle`, `walk`, `run`, `sit`, `sleep`, `jump`, `bat`, `stretch`). |
| `--no-tray` | `false` | Disable the D-Bus system tray icon. |
| `--quit` | `false` | Signal a running Purru instance (`$XDG_RUNTIME_DIR/purru.pid` or `/tmp/purru-<uid>.pid`) to exit cleanly. |
| `--version` | — | Print Purru version and exit. |

---

## 5. Adding Custom Coats at Runtime

Purru discovers custom coat directories in:
1. Any path passed via `--pet-dir <path>`
2. `$XDG_DATA_HOME/purru/pets` (defaults to `~/.local/share/purru/pets`)
3. `./assets/pets` relative to the current working directory

Each coat folder must contain `pet.toml` and its referenced `atlas.png`. See [CONTRIBUTING.md](../CONTRIBUTING.md) for packing sprite sheets with `cargo xtask pack-sprite`.

