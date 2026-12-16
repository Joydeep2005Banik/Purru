# Changelog

All notable changes to **Purru** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Developer-only recording runner scripts (`scripts/demo.py` and per-behavior `scripts/demo_*.py`) with `crates/purru-platform/examples/demo_stage.rs` and custom stage bounds helpers on `PetEngine` (`crates/purru-core/src/engine.rs`).
- Documentation suite under `docs/` (`GUIDE.md`, `ARCHITECTURE.md`, `SYSTEM_DESIGN.md`, `REPORTING_BUGS.md`, `FEATURE_REQUESTS.md`), `ROADMAP.md`, `CONTRIBUTING.md`, and `CHANGELOG.md`.
- Repository license and governance files (`LICENSE`, `CODE_OF_CONDUCT.md`, `PRIVACY.md`, `SECURITY.md`).
- Standardized GitHub YAML Issue Forms (`.github/ISSUE_TEMPLATE/`), pull request template (`.github/pull_request_template.md`), and automated GitHub release notes config (`.github/release.yml`).
- Animated WebP hero demo and 7 per-behavior WebP showcase clips under `docs/images/`.
- Zero-dependency static landing page (`website/`) deployed at [purru-desktop.vercel.app](https://purru-desktop.vercel.app/) with interactive behavior tabs, Light/Dark themes, Help/Privacy pages, and live GitHub Releases + Abacus visitor stats.

### Changed
- Revamped `README.md` into a product-focused landing page with hero preview, symmetrical **Behaviors** showcase, release download table, quick-jump links, live website link, and documentation links.
- Replaced ASCII architecture and state-machine diagrams in `README.md`, `docs/ARCHITECTURE.md`, and `docs/SYSTEM_DESIGN.md` with native Mermaid diagrams.
- Updated `.github/workflows/release.yml` to attach curated `CHANGELOG.md` release notes alongside categorized GitHub release notes and ship a single universal `Purru-x86_64.AppImage` Linux package (with `install.sh` extracting directly from the AppImage).
- Updated `.github/workflows/ci.yml` to skip Rust CI runs on `website/**`-only changes and hardened `.gitignore` for local `.env*`/`.vercel/` files.

### Fixed
- Trimmed the initial 1.0s notification toast from `docs/images/behavior-run.webp`.

## [0.1.0] - 2026-12-13

### Added
- **Core Animation & Behavior Engine (`purru-core`):**
  - Delta-time (`dt`) decoupled frame pacing and 1D bottom-edge movement with automatic horizontal sprite mirroring (`Facing::Left` / `Facing::Right`) and screen-edge clamping.
  - Breadth-first state-machine transition routing (`shortest_transition_path`) ensuring smooth intermediate transitions (`sleep` → `sit` → `idle` → `walk`, `run` → `idle` → `sit` → `sleep`) and non-interruptible `once` clips (`jump`, `stretch`).
  - Weighted cat behavior engine with anti-repetition decay, zoomie cooldowns, and edge-proximity awareness.
  - Data-driven `pet.toml` manifest schema and `atlas.png` validation.
- **Default Ginger-and-White Cat (`orange_tabby` — "Mochi"):**
  - Embedded 8-row × 4-column (`128 × 112` cell) pixel-art sprite atlas supporting `idle`, `walk`, `run`, `sit`, `sleep`, `jump`, `bat`, and `stretch`.
  - Build-time sprite preprocessor (`cargo xtask pack-sprite`) for chroma-key removal, green despill, and paw-baseline alignment.
- **Linux Desktop Overlay (`purru-platform`):**
  - Native Wayland overlay via `smithay-client-toolkit` (`zwlr_layer_shell_v1`) with `wl_shm` premultiplied BGRA rendering, empty `wl_region` click-through input passthrough, and `ScreenBottom` (default) / `Workarea` anchoring modes.
  - Pure-Rust X11 fallback backend (`x11rb` + `XFixes` empty input region).
- **Application, System Tray & Packaging (`purru-app`, `packaging/linux`):**
  - Pure-Rust D-Bus system tray (`org.kde.StatusNotifierItem` + `com.canonical.dbusmenu`) with **Nap (Sleep) / Wake Up**, **Size** (`0.75x`, `1.0x`, `1.25x`, `1.5x`), **Coat**, and **Quit Purru** controls, plus instant `eventfd` main-loop wakeup.
  - CLI options (`--anchor`, `--scale`, `--pet`, `--pet-dir`, `--state`, `--no-tray`, `--quit`).
  - Standalone Linux release artifacts (`purru-x86_64.rpm`, `purru-0.1.0-1.x86_64.rpm`, `Purru-x86_64.AppImage`, `purru-linux-x86_64.tar.gz`), desktop launcher entry (`purru.desktop`), app icons, `install.sh`, and automated GitHub CI/Release workflows.

[Unreleased]: https://github.com/Joydeep2005Banik/Purru/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Joydeep2005Banik/Purru/releases/tag/v0.1.0
