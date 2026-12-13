# Contributing to Purru

**Purru** is an open-source project maintained by **Joydeep Banik** under the [MIT License](LICENSE). Community pull requests, bug reports, new cat coat sprites, and behavior proposals are warmly welcome and reviewed before merging.

---

## Local Development Setup (Fedora Linux)

### Prerequisites
- **Rust toolchain (`rustc` / `cargo`):** Install via [rustup](https://rustup.rs/) or Fedora packages (`sudo dnf install rust cargo`).
- **Optional packaging/validation tools:** `desktop-file-utils` (`desktop-file-validate`) and `rpm-build` (`rpmbuild`) if building RPM packages locally.

> Note: Purru's core workspace has **zero C `-dev` library dependencies** (`libxkbcommon-dev` / `libxcb-devel` are not required).

### Clone, Test & Run
```bash
git clone https://github.com/Joydeep2005Banik/Purru.git
cd Purru

# Run unit and integration tests
cargo test --workspace

# Run Purru in release mode
cargo run --release -p purru-app
```

### Local Packaging Targets
```bash
# Build portable tarball (dist/purru-linux-x86_64.tar.gz)
cargo xtask build-tarball

# Build Fedora RPM (dist/purru-x86_64.rpm)
cargo xtask build-rpm

# Build AppImage (dist/Purru-x86_64.AppImage, requires appimagetool)
cargo xtask build-appimage
```

---

## Adding New Behaviors, Sprite Rows, or Coat Variants

Purru uses a data-driven sprite and behavior registry (`crates/purru-core/src/manifest.rs`) so new animations and coats can be added without modifying the rendering or windowing engine.

### 1. Adding a New Coat Variant
1. Place a chroma-key green-screen sprite sheet at `assets/raw/<coat_id>/sprite.png`.
2. Run the sprite atlas packer to key out the background, preserve paw baselines, and generate `atlas.png` + a starter `pet.toml`:
   ```bash
   cargo xtask pack-sprite --pet <coat_id>
   ```
3. Customize `assets/pets/<coat_id>/pet.toml` (`id`, `display_name`, animation timings, behavior `weight`s, and `transitions`).
4. Test your coat immediately from source without recompiling:
   ```bash
   cargo run --release -p purru-app -- --pet <coat_id> --pet-dir ./assets/pets
   ```
   Purru also scans `$XDG_DATA_HOME/purru/pets` (`~/.local/share/purru/pets`) at runtime and lists discovered coats in the **Coat** tray submenu.

### 2. Adding a New Animation Row (e.g., Row 9)
1. Append the new horizontal row band to `assets/raw/<coat_id>/sprite.png` and re-run `cargo xtask pack-sprite --pet <coat_id>` (without `--regen-toml` so existing manifest edits are preserved).
2. Declare the new state in `assets/pets/<coat_id>/pet.toml` and wire it into valid `transitions`:
   ```toml
   [states.groom]
   row = 8            # 0-indexed row in atlas.png
   frames = 4
   frame_ms = 210
   loop_mode = "loop" # "loop" | "ping_pong" | "once"
   speed_px_s = 0.0
   min_duration_sec = 3.0
   max_duration_sec = 7.0
   weight = 12
   transitions = ["sit"]
   ```
   Then add `"groom"` to `transitions` on an existing connected state (such as `[states.sit]`).
3. Verify schema integrity with `cargo test --workspace`.

---

## Reporting Bugs

When opening an issue at `https://github.com/Joydeep2005Banik/Purru/issues`, please include:
- **Purru version:** output of `purru --version` (or release tag, e.g., `v0.1.0`)
- **Desktop environment:** e.g., KDE Plasma, GNOME, Sway, Hyprland
- **Display server:** Wayland or X11 (`echo $XDG_SESSION_TYPE`)
- **Install method:** `.rpm`, `.AppImage`, `install.sh`, or built from source
- **Steps to reproduce** and any terminal logs (`RUST_LOG=debug purru`)

