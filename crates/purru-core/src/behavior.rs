use crate::fsm::{shortest_transition_path, StateMachine};
use crate::manifest::{Facing, PetManifest};

#[derive(Debug, Clone)]
pub struct BehaviorBrain {
    time_until_decision_sec: f64,
    rng: fastrand::Rng,
}

impl BehaviorBrain {
    pub fn new(seed: u64, manifest: &PetManifest) -> Self {
        let mut brain = Self {
            time_until_decision_sec: 3.0,
            rng: fastrand::Rng::with_seed(seed),
        };
        brain.reset_timer(manifest);
        brain
    }

    pub fn tick_and_maybe_decide(
        &mut self,
        dt_sec: f64,
        manifest: &PetManifest,
        fsm: &mut StateMachine,
        x_px: f64,
        facing: Facing,
        min_x: f64,
        max_x: f64,
    ) {
        let current = fsm.current().to_string();
        let Some(curr_cfg) = manifest.states.get(&current) else {
            return;
        };

        // Check max_duration_sec ceiling so the cat doesn't get stuck in a loop indefinitely.
        if !fsm.has_pending_transition() {
            if let Some(max_dur) = curr_cfg.max_duration_sec {
                if fsm.elapsed_in_state_sec() >= max_dur {
                    if let Some(target) = self.pick_weighted_target(
                        manifest,
                        fsm,
                        x_px,
                        facing,
                        min_x,
                        max_x,
                        true,
                    ) {
                        fsm.request_target(manifest, &target);
                        self.reset_timer(manifest);
                        return;
                    }
                }
            }
        }

        self.time_until_decision_sec -= dt_sec;
        if self.time_until_decision_sec > 0.0 {
            return;
        }

        self.reset_timer(manifest);
        if fsm.has_pending_transition() || fsm.elapsed_in_state_sec() < curr_cfg.min_duration_sec {
            return;
        }

        if let Some(target) =
            self.pick_weighted_target(manifest, fsm, x_px, facing, min_x, max_x, false)
        {
            fsm.request_target(manifest, &target);
        }
    }

    pub fn maybe_flip_facing(&mut self, x_px: f64, min_x: f64, max_x: f64, facing: Facing) -> Facing {
        let span = (max_x - min_x).max(1.0);
        if x_px <= min_x + 2.0 && facing == Facing::Left {
            return Facing::Right;
        }
        if x_px >= max_x - 2.0 && facing == Facing::Right {
            return Facing::Left;
        }
        // Occasional random direction flip when well away from edges.
        if x_px > min_x + span * 0.15 && x_px < max_x - span * 0.15 && self.rng.f64() < 0.22 {
            return facing.flipped();
        }
        facing
    }

    fn reset_timer(&mut self, manifest: &PetManifest) {
        let [lo, hi] = manifest.behavior.decision_interval_sec;
        let t = lo + self.rng.f64() * (hi - lo);
        self.time_until_decision_sec = t.max(0.5);
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_weighted_target(
        &mut self,
        manifest: &PetManifest,
        fsm: &StateMachine,
        x_px: f64,
        facing: Facing,
        min_x: f64,
        max_x: f64,
        exclude_current: bool,
    ) -> Option<String> {
        let current = fsm.current();
        let dist_ahead = match facing {
            Facing::Right => max_x - x_px,
            Facing::Left => x_px - min_x,
        };

        let mut candidates: Vec<(&str, f64)> = Vec::new();
        for (name, cfg) in &manifest.states {
            if cfg.weight == 0 {
                continue;
            }
            if exclude_current && name == current {
                continue;
            }
            if name == "run" && (!fsm.zoomie_ready() || dist_ahead < 140.0) {
                continue;
            }
            if (name == "walk" || name == "jump") && dist_ahead < 30.0 && (max_x - min_x) > 80.0 {
                continue;
            }
            if shortest_transition_path(manifest, current, name).is_none() {
                continue;
            }

            let mut w = cfg.weight as f64;
            if name == current {
                // Allow staying in calm states comfortably, discourage staying in active states.
                w *= if cfg.speed_px_s == 0.0 { 0.55 } else { 0.20 };
            } else if fsm.last_completed_state() == Some(name.as_str()) {
                w *= 0.35;
            }
            if w > 0.0 {
                candidates.push((name.as_str(), w));
            }
        }

        let total: f64 = candidates.iter().map(|(_, w)| *w).sum();
        if total <= 0.0 {
            return None;
        }
        let mut pick = self.rng.f64() * total;
        for (name, w) in &candidates {
            pick -= *w;
            if pick <= 0.0 {
                return Some((*name).to_string());
            }
        }
        candidates.last().map(|(name, _)| (*name).to_string())
    }
}

