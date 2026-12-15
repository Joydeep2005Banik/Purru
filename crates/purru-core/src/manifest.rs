use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    pub fn flipped(self) -> Self {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }

    pub fn sign(self) -> f64 {
        match self {
            Facing::Left => -1.0,
            Facing::Right => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopMode {
    Loop,
    PingPong,
    Once,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetaConfig {
    pub id: String,
    pub display_name: String,
    pub atlas: String,
    pub cell_width: u32,
    pub cell_height: u32,
    #[serde(default)]
    pub baseline_from_bottom: i32,
    pub default_facing: Facing,
    pub start_state: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BehaviorConfig {
    pub decision_interval_sec: [f64; 2],
    #[serde(default = "default_edge_padding")]
    pub edge_padding_px: i32,
    #[serde(default = "default_zoomie_cooldown")]
    pub zoomie_cooldown_sec: f64,
}

fn default_edge_padding() -> i32 {
    16
}

fn default_zoomie_cooldown() -> f64 {
    45.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct StateConfig {
    pub row: u32,
    pub frames: u32,
    pub frame_ms: u32,
    pub loop_mode: LoopMode,
    pub next_after_once: Option<String>,
    #[serde(default)]
    pub speed_px_s: f64,
    #[serde(default = "default_min_dur")]
    pub min_duration_sec: f64,
    pub max_duration_sec: Option<f64>,
    #[serde(default)]
    pub weight: u32,
    #[serde(default)]
    pub transitions: Vec<String>,
}

fn default_min_dur() -> f64 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct PetManifest {
    pub meta: MetaConfig,
    pub behavior: BehaviorConfig,
    pub states: HashMap<String, StateConfig>,
}

impl PetManifest {
    pub fn from_toml_str(src: &str) -> Result<Self, String> {
        let manifest: Self = toml::from_str(src).map_err(|e| format!("invalid pet.toml: {e}"))?;
        manifest.validate_schema()?;
        Ok(manifest)
    }

    pub fn validate_schema(&self) -> Result<(), String> {
        let atlas_path = std::path::Path::new(&self.meta.atlas);
        if atlas_path.as_os_str().is_empty()
            || !atlas_path
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return Err(format!(
                "invalid meta.atlas path '{}': must be a clean relative path without parent traversal",
                self.meta.atlas
            ));
        }
        if self.meta.cell_width == 0 || self.meta.cell_height == 0 {
            return Err("cell_width and cell_height must be > 0".into());
        }
        if !self.states.contains_key(&self.meta.start_state) {
            return Err(format!(
                "start_state '{}' does not exist in [states]",
                self.meta.start_state
            ));
        }
        if self.behavior.decision_interval_sec[0] <= 0.0
            || self.behavior.decision_interval_sec[1] < self.behavior.decision_interval_sec[0]
        {
            return Err("invalid decision_interval_sec range".into());
        }

        let mut seen_names: HashSet<&str> = HashSet::new();
        for name in self.states.keys() {
            seen_names.insert(name.as_str());
        }

        for (name, st) in &self.states {
            if st.frames == 0 {
                return Err(format!("state '{name}' must have frames >= 1"));
            }
            if st.frame_ms == 0 {
                return Err(format!("state '{name}' must have frame_ms >= 1"));
            }
            if st.loop_mode == LoopMode::Once {
                let next = st.next_after_once.as_deref().ok_or_else(|| {
                    format!("once state '{name}' requires next_after_once")
                })?;
                if !seen_names.contains(next) {
                    return Err(format!(
                        "state '{name}' next_after_once '{next}' does not exist"
                    ));
                }
            }
            for target in &st.transitions {
                if !seen_names.contains(target.as_str()) {
                    return Err(format!(
                        "state '{name}' transitions to unknown state '{target}'"
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn validate_against_atlas(&self, atlas_w: u32, atlas_h: u32) -> Result<(), String> {
        for (name, st) in &self.states {
            let need_w = st.frames * self.meta.cell_width;
            let need_h = (st.row + 1) * self.meta.cell_height;
            if need_w > atlas_w || need_h > atlas_h {
                return Err(format!(
                    "state '{name}' (row={}, frames={}) exceeds atlas {}x{}",
                    st.row, st.frames, atlas_w, atlas_h
                ));
            }
        }
        Ok(())
    }
}

