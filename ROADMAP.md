# Purru Roadmap

This roadmap tracks upcoming milestones for **Purru** beyond the initial `v0.1.0` Linux release. Planned features focus on keeping Purru cozy, ultra-lightweight, and non-intrusive while expanding personality, interactivity, and platform support.

---

## Upcoming Milestones

### 1. Multi-Cat Roster with Coat-Based Personalities
Expand beyond the default ginger-and-white cat (`orange_tabby`) to a multi-cat roster selectable from the **Coat** system tray submenu and `--pet` CLI flag:
- **Planned Coats:** **Black**, **Pure White**, **Gray**, and **Pure Orange** cat characters.
- **Distinct Behavior Profiles:** Each coat will ship its own tuned `pet.toml` behavior weights, decision intervals, and zoomie cooldowns—not just a palette swap:
  - **Pure Orange:** Higher energy—more frequent `run` bursts, `jump` hops, and playful `bat` animations with shorter naps.
  - **Pure White:** Calmer temperament—prefers gentle `walk` strolls, `sit`, `stretch`, and longer lounging/sleeping sessions.
  - **Black & Gray:** Balanced companion profiles with distinct idle/play ratios.

### 2. Subtle, Non-Disruptive Audio Cues (Purring & Meowing)
- Add occasional, brief (1–3 second), low-frequency purr and gentle meow cues tied naturally to states such as `sleep`, `stretch`, or `idle`.
- Keep audio strictly non-intrusive so it adds warmth without breaking focus during work.
- Add a dedicated **Sound / Mute** toggle directly to Purru's system control tray alongside the existing **Nap (Sleep) / Wake Up**, **Size**, **Coat**, and **Quit Purru** items.

### 3. Interactive Drag-and-Drop Repositioning Along the Taskbar
- While default OS click-through lets mouse clicks pass straight through to taskbar icons underneath Purru, a resting or sleeping cat sitting over an icon (such as Firefox, Terminal, or Chrome) can still visually cover it.
- Add a grab/reposition mode (e.g., modifier + drag or a tray toggle) allowing users to gently lift Purru and drop it onto an open spot along the bottom edge or taskbar—just like lifting a real cat off your laptop keyboard and setting it down beside you.

### 4. Cross-Platform Standalone Releases (Windows & macOS)
- Implement native lightweight overlay backends inside `crates/purru-platform/` sharing the same `purru-core` engine:
  - **Windows:** Win32 layered transparent window (`UpdateLayeredWindow` + `WS_EX_TRANSPARENT`) packaged as standalone `.exe` / `.msi` installers.
  - **macOS:** Borderless transparent `NSWindow` (`ignoresMouseEvents`) packaged as a universal `.app` bundle and `.dmg` disk image.
- Extend `.github/workflows/release.yml` to publish Linux, Windows, and macOS binaries together on tagged releases.

---

## Milestone Summary

| Area | Status | Target Focus |
| :--- | :--- | :--- |
| Fedora / Linux Core (`wlr-layer-shell` + X11, Tray, Packaging) | Shipped (`v0.1.0`) | `purru-core`, `purru-platform`, `purru-app` |
| Multi-Cat Roster (Black, Pure White, Gray, Pure Orange) | Planned | Distinct `pet.toml` profiles + `atlas.png` sheets |
| Subtle Purr / Meow Audio + Tray Mute Toggle | Planned | Lightweight audio playback + `tray.rs` toggle |
| Drag-and-Drop Taskbar Repositioning | Planned | Temporary input-region grab & drop |
| Windows (`.exe`/`.msi`) & macOS (`.app`/`.dmg`) | Planned | `purru-platform` backends + CI matrix |

