use crate::manifest::PetManifest;
use std::collections::{HashMap, HashSet, VecDeque};

/// Compute shortest valid transition sequence (excluding `from`, including `to`)
/// over `PetManifest.states[*].transitions` using BFS.
pub fn shortest_transition_path(
    manifest: &PetManifest,
    from: &str,
    to: &str,
) -> Option<Vec<String>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    let mut parent: HashMap<&str, &str> = HashMap::new();

    visited.insert(from);
    queue.push_back(from);

    while let Some(curr) = queue.pop_front() {
        let Some(cfg) = manifest.states.get(curr) else {
            continue;
        };
        for next in &cfg.transitions {
            let n = next.as_str();
            if visited.insert(n) {
                parent.insert(n, curr);
                if n == to {
                    let mut path = Vec::new();
                    let mut step = to;
                    while step != from {
                        path.push(step.to_string());
                        step = parent[step];
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(n);
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
pub struct StateMachine {
    current: String,
    queue: VecDeque<String>,
    elapsed_in_state_sec: f64,
    last_completed_state: Option<String>,
    zoomie_cooldown_sec: f64,
}

impl StateMachine {
    pub fn new(start_state: &str) -> Self {
        Self {
            current: start_state.to_string(),
            queue: VecDeque::new(),
            elapsed_in_state_sec: 0.0,
            last_completed_state: None,
            zoomie_cooldown_sec: 0.0,
        }
    }

    pub fn current(&self) -> &str {
        &self.current
    }

    pub fn elapsed_in_state_sec(&self) -> f64 {
        self.elapsed_in_state_sec
    }

    pub fn has_pending_transition(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn last_completed_state(&self) -> Option<&str> {
        self.last_completed_state.as_deref()
    }

    pub fn zoomie_ready(&self) -> bool {
        self.zoomie_cooldown_sec <= 0.0
    }

    pub fn tick_timers(&mut self, dt_sec: f64) {
        self.elapsed_in_state_sec += dt_sec;
        if self.zoomie_cooldown_sec > 0.0 {
            self.zoomie_cooldown_sec = (self.zoomie_cooldown_sec - dt_sec).max(0.0);
        }
    }

    /// Queue a smooth multi-hop transition path to `target`.
    pub fn request_target(&mut self, manifest: &PetManifest, target: &str) -> bool {
        if target == self.current {
            self.queue.clear();
            return true;
        }
        if let Some(path) = shortest_transition_path(manifest, &self.current, target) {
            self.queue = path.into();
            true
        } else {
            false
        }
    }

    /// Advance one step along the transition queue when the current state's clip/cycle
    /// permits a clean boundary transition. Returns `true` if state changed.
    pub fn advance_if_ready(&mut self, manifest: &PetManifest, clip_boundary_reached: bool) -> bool {
        let Some(cfg) = manifest.states.get(&self.current) else {
            return false;
        };

        // Once-clips MUST play to completion before leaving.
        if cfg.loop_mode == crate::manifest::LoopMode::Once {
            if !clip_boundary_reached {
                return false;
            }
            let next = self
                .queue
                .pop_front()
                .or_else(|| cfg.next_after_once.clone());
            if let Some(next_state) = next {
                return self.enter_state(manifest, next_state);
            }
            return false;
        }

        // Non-once states wait for both min_duration_sec and a clean cycle boundary (when queued).
        if let Some(next_state) = self.queue.front() {
            if self.elapsed_in_state_sec >= cfg.min_duration_sec && clip_boundary_reached {
                let next_state = next_state.clone();
                self.queue.pop_front();
                return self.enter_state(manifest, next_state);
            }
        }
        false
    }

    /// Force an immediate single valid step if max_duration_sec is exceeded.
    pub fn force_step(&mut self, manifest: &PetManifest, next_state: String) -> bool {
        self.queue.clear();
        self.enter_state(manifest, next_state)
    }

    fn enter_state(&mut self, manifest: &PetManifest, next_state: String) -> bool {
        if self.current == "run" && next_state != "run" {
            self.zoomie_cooldown_sec = manifest.behavior.zoomie_cooldown_sec;
        }
        self.last_completed_state = Some(std::mem::replace(&mut self.current, next_state));
        self.elapsed_in_state_sec = 0.0;
        true
    }
}

