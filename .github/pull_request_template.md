## Summary of Changes
<!-- Describe what this pull request changes and why. -->


## Related Issue
<!-- Use GitHub closing keywords so the linked issue closes automatically upon merge. -->
Fixes #

## Type of Change
<!-- Mark all boxes that apply with [x]. -->
- [ ] Bug fix (resolves a crash, animation glitch, tray bug, or overlay issue)
- [ ] New cat character / coat (`assets/raw/<coat>/sprite.png`, `assets/pets/<coat>/`)
- [ ] New cat behavior / state-machine update (`pet.toml`, `crates/purru-core/`)
- [ ] System control tray / overlay interaction enhancement (`crates/purru-app/src/tray.rs`, `crates/purru-platform/`)
- [ ] Packaging / CI / cross-platform support (`xtask/`, `packaging/linux/`, `.github/workflows/`)
- [ ] Documentation update (`README.md`, `ROADMAP.md`, `CHANGELOG.md`, `CONTRIBUTING.md`)

## Testing Environment
- **OS & Distro:** <!-- e.g., Fedora 45 -->
- **Desktop Environment:** <!-- e.g., KDE Plasma 6, GNOME, Sway, Hyprland -->
- **Display Server:** <!-- Wayland (zwlr_layer_shell_v1) or X11 fallback -->
- **Build / Package Format Tested:**
  - [ ] Source build (`cargo test --workspace` / `cargo run --release -p purru-app`)
  - [ ] Fedora `.rpm` (`cargo xtask build-rpm` → `dist/purru-x86_64.rpm`)
  - [ ] Portable AppImage (`cargo xtask build-appimage` → `dist/Purru-x86_64.AppImage`)
  - [ ] Portable tarball (`cargo xtask build-tarball` → `dist/purru-linux-x86_64.tar.gz`)

## Visual Evidence
<!-- Required for sprite, animation, overlay grounding, or system tray changes. Drag and drop screenshots or short screen recordings below. -->


## Contributor Checklist
- [ ] `cargo test --workspace` passes locally without warnings or errors (and `desktop-file-validate packaging/linux/purru.desktop` passes if desktop files changed).
- [ ] New/updated raw sprite sheets (`#00FF00` chroma-key green) were processed cleanly via `cargo xtask pack-sprite` with transparent backgrounds and no green fringe.
- [ ] Grounded animations align cleanly to the paw baseline along the bottom screen edge (and intentional airborne poses like `jump` land cleanly).
- [ ] New or updated `[states.*]` entries in `assets/pets/<coat>/pet.toml` define smooth `transitions` without abrupt pose cuts, and `once` clips finish cleanly.
- [ ] Manifest, documentation, or changelog files (`pet.toml`, `README.md`, `CHANGELOG.md`) are updated as needed.
- [ ] Overlay behavior remains click-through (input passthrough), stays lightweight on CPU/RAM, and does not steal keyboard focus.

