# Purru System Design

This document describes the core runtime mechanics, sprite preprocessing pipeline, state-machine routing, and performance model of Purru `v0.1.0`.

---

## 1. Runtime Data & Control Flow

```mermaid
flowchart TD
    Tray["D-Bus Tray Thread (zbus)"] -->|"TrayCommand + WakeupSignal (eventfd)"| Loop["Main Event Loop (purru-app)"]
    Fd["Wayland / X11 Socket Fd"] -->|"poll(fds, next_wake_after_sec)"| Loop
    Loop -->|"dt (Instant)"| Tick["PetEngine::tick (crates/purru-core)"]

    subgraph Engine["PetEngine Pipeline"]
        Tick --> Brain["BehaviorBrain (Weighted Goal Selection)"]
        Brain --> FSM["StateMachine (BFS Transition Queue)"]
        FSM --> Anim["Animator (Decoupled Frame Timer)"]
        Anim --> Mover["1D Mover (x_px, facing)"]
    end

    Mover -->|"when needs_redraw"| Blit["SpriteAtlas::render_frame_bgra_premul"]
    Blit -->|"64 KB - 256 KB buffer"| Overlay["OverlayBackend (wl_shm / XPutImage)"]
```

---

## 2. Overlay Grounding & Memory Efficiency

- **Compact Moving Surface:** Rather than allocating a full-screen transparent strip (e.g., `3840 × 160` on 4K displays), Purru creates an overlay sized to a single rendered cell (`128 × 112` at `1.0x`) and moves horizontally along the bottom edge (`zwlr_layer_surface_v1::set_margin` on Wayland; `configure_window` on X11).
- **Zero GPU Context Overhead:** Frames are CPU-blitted directly into `wl_shm` slots (`Argb8888` premultiplied), keeping runtime memory around **~6.7 MB RSS** and avoiding GPU driver shader/context allocations.
- **Adaptive Sleep Pacing:** When stationary (`speed_px_s == 0.0`, e.g., `sleep` or `sit`), `PetEngine::tick` returns `next_wake_after_sec` equal to the remaining time until the next animation frame (capped at `250 ms` in the main loop). When walking, running, or jumping, wakeups run up to 60 Hz for smooth horizontal motion.

---

## 3. State Machine & Non-Abrupt Transitions

Valid transitions are declared per state in `assets/pets/<coat>/pet.toml`:

```mermaid
stateDiagram-v2
    [*] --> sit
    sleep --> sit : wake up
    sit --> sleep : curl up
    sit --> bat : playful paw
    sit --> stretch : stand and stretch
    sit --> idle : stand up
    bat --> sit : settle down
    bat --> idle : stand up
    stretch --> idle : finish stretch
    stretch --> sit : sit back down
    idle --> sit : sit down
    idle --> bat : drop and bat
    idle --> stretch : stretch
    idle --> walk : start walking
    idle --> run : zoomies
    idle --> jump : hop
    walk --> idle : slow down
    walk --> run : accelerate
    walk --> jump : hop
    run --> walk : decelerate
    run --> idle : skid to stop
    run --> jump : leap
    jump --> idle : land
    jump --> walk : land in stride
```

- **BFS Path Routing (`crates/purru-core/src/fsm.rs`):** When `BehaviorBrain` selects a goal not directly adjacent to the current state (e.g., `sleep` → `walk`), `shortest_transition_path` computes and queues the intermediate path (`sit` → `idle` → `walk`).
- **Clip Integrity:** `LoopMode::Once` states (`jump`, `stretch`) cannot be interrupted mid-clip—transitions wait until the final frame completes.
- **Urgent User Actions:** Tray **Nap (Sleep) / Wake Up** calls `request_urgent_target`, bypassing `min_duration_sec` holds on looping states while still stepping through every valid intermediate pose.

---

## 4. Sprite Atlas Pipeline & Schema (`pet.toml`)

Raw sheets (`assets/raw/<coat>/sprite.png`) undergo preprocessing via `cargo xtask pack-sprite`:
1. **Chroma-Key & Despill:** Keys background green and green-tinted motion-blur halos to transparent while clamping edge green spill (`g <= max(r, b)`).
2. **Band & Stride Registration:** Detects horizontal bands and common column stride (`424 px` on the baseline `1792 × 2400` sheet) so wagging tails, `Zzz` bubbles, and stretching paws remain body-registered without horizontal jitter.
3. **Baseline Anchoring:** Anchors each row's bottom contact line (`y1`) to the bottom of the normalized `128 × 112` cell, keeping grounded rows level to the pixel while preserving intentional airborne elevation in `jump`.

