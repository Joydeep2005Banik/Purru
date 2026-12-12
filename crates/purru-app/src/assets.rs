use purru_core::atlas::decode_png_rgba;
use purru_core::{PetManifest, SpriteAtlas};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const EMBED_TOML: &str = include_str!("../../../assets/pets/orange_tabby/pet.toml");
const EMBED_ATLAS: &[u8] = include_bytes!("../../../assets/pets/orange_tabby/atlas.png");
const EMBED_ICON_64: &[u8] = include_bytes!("../../../packaging/linux/icons/purru_64.png");

#[derive(Clone)]
pub struct CoatInfo {
    pub id: String,
    pub display_name: String,
    pub dir: Option<PathBuf>,
}

pub struct CoatRegistry {
    coats: BTreeMap<String, CoatInfo>,
}

impl CoatRegistry {
    pub fn discover(extra_dir: Option<&Path>) -> Self {
        let mut coats = BTreeMap::new();
        if let Ok(m) = PetManifest::from_toml_str(EMBED_TOML) {
            coats.insert(
                m.meta.id.clone(),
                CoatInfo {
                    id: m.meta.id,
                    display_name: m.meta.display_name,
                    dir: None,
                },
            );
        }

        let mut search_roots = Vec::new();
        if let Some(d) = extra_dir {
            search_roots.push(d.to_path_buf());
        }
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            search_roots.push(PathBuf::from(xdg).join("purru/pets"));
        } else if let Some(home) = std::env::var_os("HOME") {
            search_roots.push(PathBuf::from(home).join(".local/share/purru/pets"));
        }
        if let Ok(cwd) = std::env::current_dir() {
            search_roots.push(cwd.join("assets/pets"));
        }

        for root in search_roots {
            let Ok(entries) = std::fs::read_dir(&root) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let toml_path = path.join("pet.toml");
                if !toml_path.is_file() {
                    continue;
                }
                let Ok(txt) = std::fs::read_to_string(&toml_path) else {
                    continue;
                };
                if let Ok(m) = PetManifest::from_toml_str(&txt) {
                    if path.join(&m.meta.atlas).is_file() {
                        coats.insert(
                            m.meta.id.clone(),
                            CoatInfo {
                                id: m.meta.id,
                                display_name: m.meta.display_name,
                                dir: Some(path),
                            },
                        );
                    }
                }
            }
        }

        Self { coats }
    }

    pub fn list(&self) -> Vec<CoatInfo> {
        self.coats.values().cloned().collect()
    }

    pub fn load(&self, id: &str) -> Result<(PetManifest, SpriteAtlas), String> {
        let info = self
            .coats
            .get(id)
            .ok_or_else(|| format!("unknown pet coat '{id}'"))?;

        match &info.dir {
            Some(dir) => {
                let toml_str = std::fs::read_to_string(dir.join("pet.toml"))
                    .map_err(|e| format!("read pet.toml: {e}"))?;
                let manifest = PetManifest::from_toml_str(&toml_str)?;
                let png_bytes = std::fs::read(dir.join(&manifest.meta.atlas))
                    .map_err(|e| format!("read atlas {}: {e}", manifest.meta.atlas))?;
                let atlas = SpriteAtlas::from_png_bytes(
                    &png_bytes,
                    manifest.meta.cell_width,
                    manifest.meta.cell_height,
                )?;
                manifest.validate_against_atlas(atlas.width, atlas.height)?;
                Ok((manifest, atlas))
            }
            None => {
                let manifest = PetManifest::from_toml_str(EMBED_TOML)?;
                let atlas = SpriteAtlas::from_png_bytes(
                    EMBED_ATLAS,
                    manifest.meta.cell_width,
                    manifest.meta.cell_height,
                )?;
                manifest.validate_against_atlas(atlas.width, atlas.height)?;
                Ok((manifest, atlas))
            }
        }
    }
}

/// Returns `(width, height, ARGB32 network-byte-order bytes)` for StatusNotifierItem IconPixmap.
pub fn embedded_tray_icon_argb32() -> Option<(i32, i32, Vec<u8>)> {
    let (w, h, rgba) = decode_png_rgba(EMBED_ICON_64).ok()?;
    let mut argb = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        argb.push(px[3]); // A
        argb.push(px[0]); // R
        argb.push(px[1]); // G
        argb.push(px[2]); // B
    }
    Some((w as i32, h as i32, argb))
}

