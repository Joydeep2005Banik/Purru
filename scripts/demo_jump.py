#!/usr/bin/env python3
"""Developer-only recording runner for Purru's 'jump' behavior (240x200 bottom-right zone)."""

from __future__ import annotations

import argparse
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

STAGE_WIDTH_PX = 240
RIGHT_PADDING_PX = 25
CENTER_FROM_RIGHT_PX = 140
CAPTURE_BOX = (240, 200)
# jump is LoopMode::Once (4 * 120ms = 0.48s, ~46px hop -> idle); alternate left/right to stay centered.
HOP_INTERVAL_SEC = 1.0


def find_cargo() -> str:
    cargo = shutil.which("cargo")
    if cargo:
        return cargo
    fallback = Path.home() / ".cargo" / "bin" / "cargo"
    if fallback.is_file():
        return str(fallback)
    sys.exit("Error: 'cargo' not found in PATH or ~/.cargo/bin.")


def ensure_repo_root() -> Path:
    cwd = Path.cwd().resolve()
    repo_root = Path(__file__).resolve().parent.parent
    if cwd != repo_root or not (cwd / "Cargo.toml").is_file():
        sys.exit(f"Run from repository root: cd {repo_root} && python3 scripts/demo_jump.py")
    if not (cwd / "assets/pets/orange_tabby/pet.toml").is_file():
        sys.exit("Missing assets/pets/orange_tabby/pet.toml in repository root.")
    return cwd


def main() -> int:
    repo_root = ensure_repo_root()
    parser = argparse.ArgumentParser(description="Purru demo runner: jump behavior.")
    parser.add_argument("--pet", default="orange_tabby")
    parser.add_argument("--scale", type=float, default=1.0)
    parser.add_argument("--anchor", choices=("screen-bottom", "workarea"), default="screen-bottom")
    parser.add_argument("--duration", type=float, default=0.0, help="Seconds to run (0 = until Ctrl+C)")
    args = parser.parse_args()

    res = subprocess.run(
        [find_cargo(), "build", "--quiet", "--release", "-p", "purru-platform", "--example", "demo_stage"],
        cwd=repo_root,
    )
    if res.returncode != 0:
        return res.returncode

    env = os.environ.copy()
    env.update({
        "PURRU_DEMO_PET": args.pet,
        "PURRU_DEMO_SCALE": str(args.scale),
        "PURRU_DEMO_STAGE_WIDTH": str(STAGE_WIDTH_PX),
        "PURRU_DEMO_RIGHT_PAD": str(RIGHT_PADDING_PX),
        "PURRU_DEMO_CENTER_FROM_RIGHT": str(CENTER_FROM_RIGHT_PX),
        "PURRU_DEMO_ANCHOR": args.anchor,
    })

    proc = subprocess.Popen(
        [str(repo_root / "target/release/examples/demo_stage")],
        cwd=repo_root,
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
        bufsize=1,
    )
    stop = False

    def on_sig(_s: int, _f: object) -> None:
        nonlocal stop
        stop = True

    signal.signal(signal.SIGINT, on_sig)
    signal.signal(signal.SIGTERM, on_sig)

    try:
        assert proc.stdout is not None and proc.stdin is not None
        ready = proc.stdout.readline().strip()
        if not ready.startswith("READY "):
            print(f"Unexpected startup: {ready}", file=sys.stderr)
            return 1
        meta = dict(p.split("=", 1) for p in ready.split()[1:] if "=" in p)
        sw = int(meta.get("screen_width", "1920"))
        print(
            f"[jump] {meta.get('backend')} x={meta.get('start_x')} stage=[{meta.get('min_x')}..{meta.get('max_x')}] "
            f"(Spectacle {CAPTURE_BOX[0]}x{CAPTURE_BOX[1]} at x={max(0, sw - CAPTURE_BOX[0])}..{sw})"
        )

        end_at = time.monotonic() + args.duration if args.duration > 0 else None
        facing = "left"
        while not stop and proc.poll() is None:
            proc.stdin.write(f"FACING {facing}\nSTATE jump\n")
            proc.stdin.flush()
            facing = "right" if facing == "left" else "left"
            next_at = time.monotonic() + HOP_INTERVAL_SEC
            while not stop and time.monotonic() < next_at and proc.poll() is None:
                if end_at is not None and time.monotonic() >= end_at:
                    stop = True
                    break
                time.sleep(0.05)
    finally:
        if proc.poll() is None:
            try:
                if proc.stdin:
                    proc.stdin.write("QUIT\n")
                    proc.stdin.flush()
            except OSError:
                pass
            try:
                proc.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                proc.terminate()
                proc.wait(timeout=2.0)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

