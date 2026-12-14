use crate::atlas::SpriteAtlas;
use crate::behavior::BehaviorBrain;
use crate::fsm::StateMachine;
use crate::manifest::{Facing, LoopMode, PetManifest};

#[derive(Debug, Clone)]
pub struct TickOutput {
    pub needs_redraw: bool,
    pub position_changed: bool,
    pub x_px: i32,
    pub row: u32,
    pub col: u32,
    pub flip_x: bool,
    pub state: String,
    pub next_wake_after_sec: f64,
}

#[derive(Debug, Clone)]
struct Animator {
    frame_step: u32,
    elapsed_in_frame_sec: f64,
    ping_pong_dir: i32,
}

impl Animator {
    fn new() -> Self {
        Self {
            frame_step: 0,
            elapsed_in_frame_sec: 0.0,
            ping_pong_dir: 1,
        }
    }

    fn reset(&mut self) {
        self.frame_step = 0;
        self.elapsed_in_frame_sec = 0.0;
        self.ping_pong_dir = 1;
    }

    /// Returns `(frame_changed, cycle_boundary_reached, time_to_next_frame_sec)`.
    fn advance(&mut self, dt_sec: f64, frames: u32, frame_ms: u32, mode: LoopMode) -> (bool, bool, f64) {
        let frame_dur = (frame_ms as f64) / 1000.0;
        if frames <= 1 {
            return (false, true, frame_dur);
        }

        self.elapsed_in_frame_sec += dt_sec;
        let mut changed = false;
        let mut boundary = false;

        while self.elapsed_in_frame_sec >= frame_dur {
            self.elapsed_in_frame_sec -= frame_dur;
            changed = true;

            match mode {
                LoopMode::Loop => {
                    self.frame_step += 1;
                    if self.frame_step >= frames {
                        self.frame_step = 0;
                        boundary = true;
                    }
                }
                LoopMode::Once => {
                    if self.frame_step + 1 < frames {
                        self.frame_step += 1;
                    } else {
                        boundary = true;
                    }
                }
                LoopMode::PingPong => {
                    let next = self.frame_step as i32 + self.ping_pong_dir;
                    if next >= (frames as i32 - 1) {
                        self.frame_step = frames - 1;
                        self.ping_pong_dir = -1;
                    } else if next <= 0 {
                        self.frame_step = 0;
                        self.ping_pong_dir = 1;
                        boundary = true;
                    } else {
                        self.frame_step = next as u32;
                    }
                }
            }
        }

        let rem = (frame_dur - self.elapsed_in_frame_sec).max(0.005);
        (changed, boundary, rem)
    }
}

pub struct PetEngine {
    manifest: PetManifest,
    atlas: SpriteAtlas,
    fsm: StateMachine,
    brain: BehaviorBrain,
    animator: Animator,
    x_px: f64,
    last_drawn_x_px: i32,
    facing: Facing,
    screen_width: i32,
    render_width: u32,
    render_height: u32,
    paused_sleep: bool,
    autonomous_brain: bool,
    custom_x_bounds: Option<(f64, f64)>,
    force_redraw: bool,
}

impl PetEngine {
    pub fn new(
        manifest: PetManifest,
        atlas: SpriteAtlas,
        screen_width: i32,
        scale: f32,
        seed: u64,
    ) -> Result<Self, String> {
        manifest.validate_against_atlas(atlas.width, atlas.height)?;
        let render_width = ((manifest.meta.cell_width as f32) * scale).round().max(16.0) as u32;
        let render_height = ((manifest.meta.cell_height as f32) * scale).round().max(16.0) as u32;
        let start_x = ((screen_width - render_width as i32) / 2).max(0) as f64;
        let fsm = StateMachine::new(&manifest.meta.start_state);
        let brain = BehaviorBrain::new(seed, &manifest);
        let facing = manifest.meta.default_facing;

        Ok(Self {
            manifest,
            atlas,
            fsm,
            brain,
            animator: Animator::new(),
            x_px: start_x,
            last_drawn_x_px: start_x.round() as i32,
            facing,
            screen_width,
            render_width,
            render_height,
            paused_sleep: false,
            autonomous_brain: true,
            custom_x_bounds: None,
            force_redraw: true,
        })
    }

    pub fn manifest(&self) -> &PetManifest {
        &self.manifest
    }

    pub fn atlas(&self) -> &SpriteAtlas {
        &self.atlas
    }

    pub fn render_size(&self) -> (u32, u32) {
        (self.render_width, self.render_height)
    }

    pub fn current_state(&self) -> &str {
        self.fsm.current()
    }

    pub fn is_paused_sleep(&self) -> bool {
        self.paused_sleep
    }

    pub fn is_sleeping(&self) -> bool {
        self.paused_sleep
            || (self.fsm.current() == "sleep" && !self.fsm.has_pending_transition())
    }

    pub fn set_paused_sleep(&mut self, paused: bool) {
        self.paused_sleep = paused;
        if paused {
            self.fsm.request_urgent_target(&self.manifest, "sleep");
        } else {
            self.fsm.request_urgent_target(&self.manifest, "idle");
        }
        self.force_redraw = true;
    }

    pub fn toggle_sleep_or_wake(&mut self) -> bool {
        if self.is_sleeping() {
            self.set_paused_sleep(false);
        } else {
            self.set_paused_sleep(true);
        }
        self.is_sleeping()
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.render_width = ((self.manifest.meta.cell_width as f32) * scale).round().max(16.0) as u32;
        self.render_height = ((self.manifest.meta.cell_height as f32) * scale).round().max(16.0) as u32;
        let (min_x, max_x) = self.x_bounds();
        self.x_px = self.x_px.clamp(min_x, max_x);
        self.force_redraw = true;
    }

    pub fn set_screen_width(&mut self, width: i32) {
        self.screen_width = width.max(self.render_width as i32 + 16);
        let (min_x, max_x) = self.x_bounds();
        self.x_px = self.x_px.clamp(min_x, max_x);
        self.force_redraw = true;
    }

    pub fn swap_pet(&mut self, manifest: PetManifest, atlas: SpriteAtlas, scale: f32) -> Result<(), String> {
        manifest.validate_against_atlas(atlas.width, atlas.height)?;
        self.manifest = manifest;
        self.atlas = atlas;
        self.set_scale(scale);
        if !self.manifest.states.contains_key(self.fsm.current()) {
            self.fsm = StateMachine::new(&self.manifest.meta.start_state);
            self.animator.reset();
        }
        self.force_redraw = true;
        Ok(())
    }

    pub fn request_state(&mut self, target: &str) -> bool {
        self.fsm.request_target(&self.manifest, target)
    }

    pub fn request_urgent_state(&mut self, target: &str) -> bool {
        self.fsm.request_urgent_target(&self.manifest, target)
    }

    pub fn set_autonomous_brain(&mut self, enabled: bool) {
        self.autonomous_brain = enabled;
    }

    pub fn set_custom_x_bounds(&mut self, min_x: f64, max_x: f64) {
        let clamped_max = max_x.max(min_x);
        self.custom_x_bounds = Some((min_x, clamped_max));
        self.x_px = self.x_px.clamp(min_x, clamped_max);
        self.force_redraw = true;
    }

    pub fn set_facing(&mut self, facing: Facing) {
        if self.facing != facing {
            self.facing = facing;
            self.force_redraw = true;
        }
    }

    pub fn set_x_px(&mut self, x: f64) {
        let (min_x, max_x) = self.x_bounds();
        self.x_px = x.clamp(min_x, max_x);
        self.force_redraw = true;
    }

    pub fn x_bounds_px(&self) -> (f64, f64) {
        self.x_bounds()
    }

    fn x_bounds(&self) -> (f64, f64) {
        if let Some((min_x, max_x)) = self.custom_x_bounds {
            return (min_x, max_x);
        }
        let pad = self.manifest.behavior.edge_padding_px as f64;
        let min_x = pad;
        let max_x = (self.screen_width as f64 - self.render_width as f64 - pad).max(min_x);
        (min_x, max_x)
    }

    pub fn tick(&mut self, dt_sec: f64) -> TickOutput {
        let dt = dt_sec.clamp(0.0, 0.25);
        let (min_x, max_x) = self.x_bounds();
        let prev_facing = self.facing;

        self.fsm.tick_timers(dt);

        if !self.paused_sleep && self.autonomous_brain {
            self.brain.tick_and_maybe_decide(
                dt,
                &self.manifest,
                &mut self.fsm,
                self.x_px,
                self.facing,
                min_x,
                max_x,
            );
        }

        let curr_name = self.fsm.current().to_string();
        let cfg = self.manifest.states[&curr_name].clone();

        // Decoupled horizontal motion + edge bounce.
        if cfg.speed_px_s > 0.0 {
            self.x_px += self.facing.sign() * cfg.speed_px_s * dt;
            if self.x_px <= min_x {
                self.x_px = min_x;
                self.facing = Facing::Right;
            } else if self.x_px >= max_x {
                self.x_px = max_x;
                self.facing = Facing::Left;
            }
        }

        // Advance animation clock.
        let (frame_changed, cycle_boundary, rem_frame_sec) =
            self.animator.advance(dt, cfg.frames, cfg.frame_ms, cfg.loop_mode);

        let mut state_changed = false;
        if self
            .fsm
            .advance_if_ready(&self.manifest, cycle_boundary, frame_changed)
        {
            self.animator.reset();
            state_changed = true;
            // Re-evaluate gentle random turn when autonomous brain enters walk/run.
            let new_name = self.fsm.current();
            if self.autonomous_brain && (new_name == "walk" || new_name == "run") {
                self.facing = self.brain.maybe_flip_facing(self.x_px, min_x, max_x, self.facing);
            }
        }

        let active_name = self.fsm.current().to_string();
        let active_cfg = &self.manifest.states[&active_name];
        let x_int = self.x_px.round() as i32;
        let pos_changed = x_int != self.last_drawn_x_px;
        if pos_changed {
            self.last_drawn_x_px = x_int;
        }

        let flip_x = self.facing != self.manifest.meta.default_facing;
        let needs_redraw =
            self.force_redraw || frame_changed || state_changed || (self.facing != prev_facing);
        self.force_redraw = false;

        let next_wake_after_sec = if active_cfg.speed_px_s > 0.0 {
            (1.0 / 60.0_f64).min(rem_frame_sec)
        } else {
            rem_frame_sec
        };

        TickOutput {
            needs_redraw,
            position_changed: pos_changed,
            x_px: x_int,
            row: active_cfg.row,
            col: self.animator.frame_step.min(active_cfg.frames - 1),
            flip_x,
            state: active_name,
            next_wake_after_sec,
        }
    }

    pub fn render_current_bgra_premul(&self, dst: &mut [u8]) {
        self.render_current_sized_bgra_premul(self.render_width, self.render_height, dst);
    }

    pub fn render_current_sized_bgra_premul(&self, dst_w: u32, dst_h: u32, dst: &mut [u8]) {
        let cfg = &self.manifest.states[self.fsm.current()];
        let col = self.animator.frame_step.min(cfg.frames - 1);
        let flip_x = self.facing != self.manifest.meta.default_facing;
        self.atlas
            .render_frame_bgra_premul(cfg.row, col, flip_x, dst_w, dst_h, dst);
    }
}
