#!/usr/bin/env python3
"""Developer-only demo choreography runner for recording README showcase clips.

Must be run from the Purru repository root:
    python3 scripts/demo.py
"""

from __future__ import annotations

import argparse
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

STAGE_WIDTH_PX = 420
RIGHT_PADDING_PX = 25
CAPTURE_BOX = (460, 220)

# Deterministic ~12.0s choreography loop tailored to the 420px bottom-right stage.
CHOREOGRAPHY: list[tuple[str, float, list[str]]] = [
    ("Brisk walk left", 1.4, ["FACING left", "STATE walk"]),
    ("Curious look", 0.5, ["STATE idle"]),
    ("Walk right", 0.6, ["FACING right", "STATE walk"]),
    ("Cute hop / jump", 1.2, ["STATE jump"]),
    ("Sit & tail wag", 2.0, ["STATE sit"]),
    ("Playful batting", 1.8, ["STATE bat"]),
    ("Mini zoomie run", 1.5, ["FACING left", "STATE run"]),
    ("Arch & stretch", 1.5, ["FACING right", "STATE stretch"]),
    ("Cozy curl-up nap", 1.5, ["STATE sleep"]),
]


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
        sys.exit(
            f"Run this script from the Purru repository root:\n  cd {repo_root} && python3 scripts/demo.py"
        )
    if not (cwd / "assets/pets/orange_tabby/pet.toml").is_file():
        sys.exit("Missing assets/pets/orange_tabby/pet.toml in repository root.")
    return cwd


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Developer-only Purru demo choreography runner (420px bottom-right stage)."
    )
    parser.add_argument("--pet", default="orange_tabby", help="Coat ID under assets/pets/")
    parser.add_argument("--scale", type=float, default=1.0, help="Display scale factor (default: 1.0)")
    parser.add_argument(
        "--anchor",
        choices=("screen-bottom", "workarea"),
        default="screen-bottom",
        help="Overlay bottom anchor mode",
    )
    parser.add_argument(
        "--loops",
        type=int,
        default=0,
        help="Number of ~12s cycles to run (0 = loop until Ctrl+C)",
    )
    return parser.parse_args()


def main() -> int:
    repo_root = ensure_repo_root()
    args = parse_args()
    cargo = find_cargo()

    print("Building dev-only demo stage (purru-platform --example demo_stage)...")
    build_res = subprocess.run(
        [cargo, "build", "--quiet", "--release", "-p", "purru-platform", "--example", "demo_stage"],
        cwd=repo_root,
    )
    if build_res.returncode != 0:
        return build_res.returncode

    stage_bin = repo_root / "target" / "release" / "examples" / "demo_stage"
    env = os.environ.copy()
    env.update(
        {
            "PURRU_DEMO_PET": args.pet,
            "PURRU_DEMO_SCALE": str(args.scale),
            "PURRU_DEMO_STAGE_WIDTH": str(STAGE_WIDTH_PX),
            "PURRU_DEMO_RIGHT_PAD": str(RIGHT_PADDING_PX),
            "PURRU_DEMO_ANCHOR": args.anchor,
        }
    )

    proc = subprocess.Popen(
        [str(stage_bin)],
        cwd=repo_root,
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
        bufsize=1,
    )

    stop_requested = False

    def handle_sig(_signum: int, _frame: object) -> None:
        nonlocal stop_requested
        stop_requested = True

    signal.signal(signal.SIGINT, handle_sig)
    signal.signal(signal.SIGTERM, handle_sig)

    try:
        assert proc.stdout is not None and proc.stdin is not None
        ready_line = proc.stdout.readline().strip()
        if not ready_line.startswith("READY "):
            print(f"Unexpected demo_stage startup output: {ready_line}", file=sys.stderr)
            return 1

        meta = dict(part.split("=", 1) for part in ready_line.split()[1:] if "=" in part)
        screen_w = int(meta.get("screen_width", "1920"))
        crop_x = max(0, screen_w - CAPTURE_BOX[0])
        print(
            f"Demo stage live ({meta.get('backend', 'overlay')}): "
            f"x in [{meta.get('min_x')}..{meta.get('max_x')}] px "
            f"(rightmost {STAGE_WIDTH_PX}px, {RIGHT_PADDING_PX}px right pad)"
        )
        print(
            f"Suggested {CAPTURE_BOX[0]}x{CAPTURE_BOX[1]} capture region: "
            f"bottom-right x={crop_x}..{screen_w}, bottom {CAPTURE_BOX[1]}px"
        )
        print("Press Ctrl+C to stop.")

        cycle = 0
        while not stop_requested and proc.poll() is None:
            cycle += 1
            for label, duration_sec, cmds in CHOREOGRAPHY:
                if stop_requested or proc.poll() is not None:
                    break
                print(f"[cycle {cycle}] {label} ({duration_sec:.1f}s)")
                for cmd in cmds:
                    proc.stdin.write(cmd + "\n")
                proc.stdin.flush()

                deadline = time.monotonic() + duration_sec
                while not stop_requested and time.monotonic() < deadline:
                    if proc.poll() is not None:
                        break
                    time.sleep(min(0.05, max(0.0, deadline - time.monotonic())))

            if args.loops > 0 and cycle >= args.loops:
                break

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

    print("Demo stage stopped cleanly.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

