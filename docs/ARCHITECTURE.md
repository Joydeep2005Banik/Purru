# Purru Architecture

Purru is organized as a lean Rust Cargo workspace (`Cargo.toml`) separating core simulation, OS windowing, application lifecycle, and build/packaging tasks into focused crates.

---

## Workspace Architecture

```mermaid
flowchart LR
    subgraph Tooling["Build & Asset Pipeline (xtask)"]
        Raw["Raw Sheet (assets/raw/coat/sprite.png)"] --> Pack["xtask pack-sprite"]
        Pack --> Packed["Atlas & Manifest (assets/pets/coat/)"]
        Pkg["Packaging Specs (packaging/linux/)"] --> BuildPkg["xtask build-rpm / build-appimage / build-tarball"]
    end

    subgraph Runtime["Runtime Workspace (crates/)"]
        Packed --> Core["purru-core (Manifest, Atlas, FSM, Brain)"]
        App["purru-app (CLI, Loop, zbus Tray)"] --> Core
        App --> Platform["purru-platform (OverlayBackend)"]
        Platform --> Wayland["Wayland (zwlr_layer_shell_v1 + wl_shm)"]
        Platform --> X11["X11 Fallback (x11rb + XFixes)"]
    end

    App -->|"Release Binary (purru)"| BuildPkg
```

| Path | Role |
| :--- | :--- |
| `Cargo.toml` | Workspace definition & LTO/size-optimized release profile |
| `crates/purru-core/` | OS-agnostic simulation, manifest, atlas blitter, FSM & brain |
| `crates/purru-platform/` | `OverlayBackend` trait + Wayland/X11 implementations |
| `crates/purru-app/` | CLI, embedded/disk coat registry, adaptive loop & D-Bus tray |
| `xtask/` | Build tooling (`pack-sprite`, `build-rpm`, `build-appimage`, `build-tarball`) |
| `assets/raw/<coat>/` | Source green-screen sprite sheet (`sprite.png`) |
| `assets/pets/<coat>/` | Packed runtime `atlas.png` + `pet.toml` |
| `packaging/linux/` | `purru.desktop`, `purru.spec`, `AppRun`, and hicolor icons |

---

## Crate Responsibilities

### 1. `purru-core` (`crates/purru-core/src/`)
Zero OS or GUI dependencies—can be tested completely headlessly (`cargo test -p purru-core`):
- `manifest.rs`: Deserializes and validates `pet.toml` schemas (states, frame counts, loop modes, transition targets, and atlas bounds).
- `atlas.rs`: Decodes RGBA PNG atlases and blits frames into premultiplied little-endian ARGB8888 (`[B, G, R, A]`) buffers using nearest-neighbor scaling and optional horizontal mirroring (`flip_x`).
- `fsm.rs`: Executes breadth-first search (`shortest_transition_path`) over state transition edges and enforces clean clip/cycle boundaries.
- `behavior.rs`: Weighted personality selector (`BehaviorBrain`) applying anti-repetition decay, `zoomie_cooldown_sec`, and screen-edge distance checks.
- `engine.rs`: Coordinates `PetEngine::tick(dt)` across movement, animation timing, state transitions, and next-wakeup duration calculation.

### 2. `purru-platform` (`crates/purru-platform/src/`)
Defines the cross-platform `OverlayBackend` trait (`lib.rs`) and Linux backends:
- **`linux_wayland.rs` (`WaylandLayerOverlay`):** Primary backend using `smithay-client-toolkit` (`default-features = false`, no `xkbcommon` or `calloop` dependency). Binds `zwlr_layer_shell_v1`, anchors `BOTTOM | LEFT`, sets `Layer::Overlay` + `exclusive_zone(-1)` for `ScreenBottom` (or `Layer::Top` + `exclusive_zone(0)` for `Workarea`), attaches an empty `wl_region` input mask for full click-through, and presents CPU-blitted frames via `wl_shm` (`SlotPool`).
- **`linux_x11.rs` (`X11Overlay`):** Pure-Rust fallback using `x11rb::rust_connection::RustConnection` (no `libxcb` or `libX11` C linkage). Creates a 32-bit ARGB TrueColor override-redirect window with `_NET_WM_WINDOW_TYPE_DOCK` and an empty `XFixes` input region.
- **`WakeupSignal` (`lib.rs`):** Non-blocking Linux `eventfd` polled alongside the Wayland/X11 socket so system tray actions wake the loop in `< 1 ms`.

### 3. `purru-app` (`crates/purru-app/src/`)
- `main.rs`: Parses CLI options (`clap`), manages `$XDG_RUNTIME_DIR/purru.pid`, installs `SIGINT`/`SIGTERM` handlers, and drives the adaptive sleep/render loop.
- `assets.rs`: Embeds the default `orange_tabby` (`atlas.png` + `pet.toml`) and tray icon via `include_bytes!`/`include_str!`, while scanning optional disk directories (`--pet-dir`, `$XDG_DATA_HOME/purru/pets`, `./assets/pets`).
- `tray.rs`: Pure-Rust D-Bus `org.kde.StatusNotifierItem` and `com.canonical.dbusmenu` server built with `zbus` (zero `libdbus-1-dev` or GTK3 dependencies).

### 4. `xtask` (`xtask/src/`)
- `pack.rs`: Chroma-key green removal, green despill, band/column detection, paw-baseline anchoring, crisp binary-alpha downscaling into `128 × 112` cells, and hicolor icon generation (`64×64`, `128×128`, `256×256`).
- `main.rs`: Automates `pack-sprite`, `build-rpm` (`rpmbuild`), `build-appimage` (`appimagetool`), and `build-tarball` (`tar`).

