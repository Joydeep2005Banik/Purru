# Privacy Policy

**Purru** is built to be a quiet, trustworthy desktop companion that runs 100% locally on your computer.

## What Purru Does Not Do
- **Zero Telemetry or Analytics:** Purru collects no usage metrics, crash reports, device identifiers, or statistics.
- **Zero Network Calls:** Once installed, the `purru` binary makes no outbound or inbound network connections.
- **Zero Screen or Input Capture:** Purru does not read your screen contents, clipboard, or files outside your explicitly configured coat directory (`--pet-dir`, `~/.local/share/purru/pets`, `./assets/pets`).
- **True Click-Through Transparency:** On Wayland (`wl_region`) and X11 (`XFixes`), Purru sets an empty input region and `KeyboardInteractivity::None`, meaning mouse clicks, scrolls, and keystrokes never reach Purru's overlay window.

## Local Files Created at Runtime
- `$XDG_RUNTIME_DIR/purru.pid` (or `/tmp/purru-<uid>.pid` fallback): Stores Purru's process ID solely so `purru --quit` can stop a running instance cleanly, and is removed on exit.

