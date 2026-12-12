use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Default)]
pub struct RawSheetConfig {
    pub cols: Option<usize>,
    pub cell_width: Option<u32>,
    pub cell_height: Option<u32>,
    pub stride_x: Option<i32>,
    pub origin_x: Option<i32>,
    /// Optional `[x0, y0, x1, y1]` rect in raw sheet to force transparent (e.g. corner watermark).
    pub mask_rect: Option<[u32; 4]>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PackReport {
    pub pet: String,
    pub bands: usize,
    pub cols: usize,
    pub cell_width: u32,
    pub cell_height: u32,
    pub atlas_path: PathBuf,
}

#[derive(Clone, Copy)]
struct RgbaImg<'a> {
    w: u32,
    h: u32,
    data: &'a [u8],
}

impl<'a> RgbaImg<'a> {
    fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y * self.w + x) * 4) as usize;
        [
            self.data[idx],
            self.data[idx + 1],
            self.data[idx + 2],
            self.data[idx + 3],
        ]
    }
}

pub fn load_rgba_png(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("decode header {}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("decode frame {}: {e}", path.display()))?;
    buf.truncate(info.buffer_size());

    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in buf.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        other => return Err(format!("unsupported PNG color type: {other:?}")),
    };
    Ok((info.width, info.height, rgba))
}

pub fn save_rgba_png(path: &Path, w: u32, h: u32, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let bw = BufWriter::new(file);
    let mut encoder = png::Encoder::new(bw, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header {}: {e}", path.display()))?;
    writer
        .write_image_data(data)
        .map_err(|e| format!("png write {}: {e}", path.display()))?;
    Ok(())
}

/// Remove chroma-key green background and despill green halo on edge pixels.
fn chroma_key_and_despill(w: u32, h: u32, data: &mut [u8], mask_rect: Option<[u32; 4]>) {
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            if let Some([mx0, my0, mx1, my1]) = mask_rect {
                if x >= mx0 && x <= mx1 && y >= my0 && y <= my1 {
                    data[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
                    continue;
                }
            }
            let r = data[idx];
            let g = data[idx + 1];
            let b = data[idx + 2];
            let a = data[idx + 3];
            if a == 0 {
                continue;
            }
            let max_rb = r.max(b);
            let excess = g.saturating_sub(max_rb);

            // Key out background chroma green and green-tinted motion-blur ghosts.
            if (g > 130 && excess > 40) || (g > 90 && max_rb < 105 && excess > 28) {
                data[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
            } else if excess > 8 {
                // Despill subtle green fringe on outline pixels.
                data[idx + 1] = max_rb;
            }
        }
    }
}

/// Detect non-transparent horizontal sprite bands (`y0..=y1`).
fn detect_y_bands(w: u32, h: u32, data: &[u8]) -> Vec<(u32, u32)> {
    let mut bands = Vec::new();
    let mut in_band = false;
    let mut start = 0;

    for y in 0..h {
        let mut opaque = 0u32;
        let row_off = (y * w * 4) as usize;
        for x in 0..w {
            if data[row_off + (x as usize) * 4 + 3] > 0 {
                opaque += 1;
            }
        }
        if opaque >= 4 && !in_band {
            in_band = true;
            start = y;
        } else if opaque < 4 && in_band {
            in_band = false;
            if y - start >= 24 {
                bands.push((start, y - 1));
            }
        }
    }
    if in_band && h - start >= 24 {
        bands.push((start, h - 1));
    }
    bands
}

/// Find horizontal column bounds `[x0..=x1]` within a vertical band, merging small gaps
/// (like `Zzz` bubbles next to a sleeping cat) whose separation is under `gap_merge_px`.
fn detect_x_clusters(
    img: RgbaImg<'_>,
    y0: u32,
    y1: u32,
    gap_merge_px: u32,
) -> Vec<(u32, u32)> {
    let mut raw = Vec::new();
    let mut in_x = false;
    let mut xs = 0;
    for x in 0..img.w {
        let mut any = false;
        for y in y0..=y1 {
            if img.get(x, y)[3] > 0 {
                any = true;
                break;
            }
        }
        if any && !in_x {
            in_x = true;
            xs = x;
        } else if !any && in_x {
            in_x = false;
            raw.push((xs, x - 1));
        }
    }
    if in_x {
        raw.push((xs, img.w - 1));
    }

    let mut merged: Vec<(u32, u32)> = Vec::new();
    for (x0, x1) in raw {
        if let Some(last) = merged.last_mut() {
            if x0.saturating_sub(last.1) <= gap_merge_px {
                last.1 = x1;
                continue;
            }
        }
        merged.push((x0, x1));
    }
    merged
}

/// Downsample source rectangle `[sx0..sx0+sw, sy0..sy0+sh]` into destination buffer at `(dx0, dy0)`
/// with crisp binary alpha (`>= 40%` opaque coverage -> opaque averaged RGB, else transparent).
#[allow(clippy::too_many_arguments)]
fn downsample_crisp_into(
    src: RgbaImg<'_>,
    sx0: i32,
    sy0: i32,
    sw: u32,
    sh: u32,
    clip: [i32; 4], // [min_x, min_y, max_x, max_y] inclusive source bounds for this cell
    dst: &mut [u8],
    dst_w: u32,
    dx0: u32,
    dy0: u32,
    dw: u32,
    dh: u32,
) {
    let [clip_x0, clip_y0, clip_x1, clip_y1] = clip;
    for dy in 0..dh {
        let fy0 = sy0 as f64 + (dy as f64 * sh as f64) / dh as f64;
        let fy1 = sy0 as f64 + ((dy + 1) as f64 * sh as f64) / dh as f64;
        let y_start = fy0.floor() as i32;
        let y_end = (fy1.ceil() as i32).max(y_start + 1);

        for dx in 0..dw {
            let fx0 = sx0 as f64 + (dx as f64 * sw as f64) / dw as f64;
            let fx1 = sx0 as f64 + ((dx + 1) as f64 * sw as f64) / dw as f64;
            let x_start = fx0.floor() as i32;
            let x_end = (fx1.ceil() as i32).max(x_start + 1);

            let mut total = 0u32;
            let mut opaque_count = 0u32;
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;

            for sy in y_start..y_end {
                for sx in x_start..x_end {
                    total += 1;
                    if sx >= clip_x0
                        && sx <= clip_x1
                        && sy >= clip_y0
                        && sy <= clip_y1
                        && sx >= 0
                        && sx < src.w as i32
                        && sy >= 0
                        && sy < src.h as i32
                    {
                        let p = src.get(sx as u32, sy as u32);
                        if p[3] >= 128 {
                            opaque_count += 1;
                            sum_r += p[0] as u32;
                            sum_g += p[1] as u32;
                            sum_b += p[2] as u32;
                        }
                    }
                }
            }

            let didx = (((dy0 + dy) * dst_w + (dx0 + dx)) * 4) as usize;
            if total > 0 && opaque_count * 10 >= total * 4 {
                dst[didx] = (sum_r / opaque_count) as u8;
                dst[didx + 1] = (sum_g / opaque_count) as u8;
                dst[didx + 2] = (sum_b / opaque_count) as u8;
                dst[didx + 3] = 255;
            } else {
                dst[didx..didx + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
}

pub fn pack_pet(root: &Path, pet: &str, regen_toml: bool) -> Result<PackReport, String> {
    let raw_dir = root.join("assets/raw").join(pet);
    let raw_png = raw_dir.join("sprite.png");
    if !raw_png.exists() {
        return Err(format!("missing raw sprite sheet: {}", raw_png.display()));
    }
    let sheet_cfg: RawSheetConfig = {
        let cfg_path = raw_dir.join("sheet.toml");
        if cfg_path.exists() {
            let txt = fs::read_to_string(&cfg_path)
                .map_err(|e| format!("read {}: {e}", cfg_path.display()))?;
            toml::from_str(&txt).map_err(|e| format!("parse {}: {e}", cfg_path.display()))?
        } else {
            RawSheetConfig::default()
        }
    };

    let (w, h, mut rgba) = load_rgba_png(&raw_png)?;
    chroma_key_and_despill(w, h, &mut rgba, sheet_cfg.mask_rect);

    let y_bands = detect_y_bands(w, h, &rgba);
    if y_bands.is_empty() {
        return Err("no non-transparent sprite bands detected".into());
    }

    let img = RgbaImg {
        w,
        h,
        data: &rgba,
    };

    // Determine column count and stride across bands.
    let cols = sheet_cfg.cols.unwrap_or(4);
    let mut stride_samples = Vec::new();
    let mut row_clusters = Vec::with_capacity(y_bands.len());
    for &(y0, y1) in &y_bands {
        let clusters = detect_x_clusters(img, y0, y1, 32);
        if clusters.len() == cols {
            for pair in clusters.windows(2) {
                let c0 = (pair[0].0 + pair[0].1) as i32 / 2;
                let c1 = (pair[1].0 + pair[1].1) as i32 / 2;
                stride_samples.push(c1 - c0);
            }
        }
        row_clusters.push(clusters);
    }

    let stride_x = sheet_cfg.stride_x.unwrap_or_else(|| {
        if stride_samples.is_empty() {
            (w as i32) / (cols as i32)
        } else {
            stride_samples.sort_unstable();
            stride_samples[stride_samples.len() / 2]
        }
    });

    // Compute relative min/max X modulo stride_x across all detected clusters so body
    // registration stays locked across wagging tails, Zzz bubbles, and forward paws.
    let mut rel_min = i32::MAX;
    let mut rel_max = i32::MIN;
    for clusters in &row_clusters {
        if clusters.len() == cols {
            for (c, &(x0, x1)) in clusters.iter().enumerate() {
                rel_min = rel_min.min(x0 as i32 - (c as i32) * stride_x);
                rel_max = rel_max.max(x1 as i32 - (c as i32) * stride_x);
            }
        }
    }
    if rel_min == i32::MAX {
        rel_min = 0;
        rel_max = stride_x - 1;
    }

    let max_band_h = y_bands.iter().map(|&(y0, y1)| y1 - y0 + 1).max().unwrap_or(256);
    let cell_w = sheet_cfg.cell_width.unwrap_or(128);
    let cell_h = sheet_cfg.cell_height.unwrap_or(112);

    // Uniform scale preserving aspect ratio across all rows and fitting both max width & height.
    let raw_span_w = (rel_max - rel_min + 1).max(1) as f64;
    let scale = (cell_w as f64 / (raw_span_w + 8.0)).min(cell_h as f64 / (max_band_h as f64 + 6.0));
    let src_win_w = (cell_w as f64 / scale).round() as u32;
    let src_win_h = (cell_h as f64 / scale).round() as u32;
    let pad_left = ((src_win_w as i32 - (rel_max - rel_min + 1)) / 2).max(0);
    let origin_x = sheet_cfg.origin_x.unwrap_or(rel_min - pad_left);

    let atlas_w = cell_w * cols as u32;
    let atlas_h = cell_h * y_bands.len() as u32;
    let mut atlas = vec![0u8; (atlas_w * atlas_h * 4) as usize];

    for (row, &(y0, y1)) in y_bands.iter().enumerate() {
        // Anchor bottom of source crop window to band's bottom paw line `y1`.
        let sy0 = (y1 as i32 + 1) - src_win_h as i32;
        for col in 0..cols {
            let sx0 = origin_x + (col as i32) * stride_x;
            let clip = [sx0, y0 as i32, sx0 + stride_x - 1, y1 as i32];
            downsample_crisp_into(
                img,
                sx0,
                sy0,
                src_win_w,
                src_win_h,
                clip,
                &mut atlas,
                atlas_w,
                col as u32 * cell_w,
                row as u32 * cell_h,
                cell_w,
                cell_h,
            );
        }
    }

    let pet_dir = root.join("assets/pets").join(pet);
    let atlas_path = pet_dir.join("atlas.png");
    save_rgba_png(&atlas_path, atlas_w, atlas_h, &atlas)?;

    let toml_path = pet_dir.join("pet.toml");
    if regen_toml || !toml_path.exists() {
        fs::write(&toml_path, default_orange_tabby_toml(pet, cell_w, cell_h))
            .map_err(|e| format!("write {}: {e}", toml_path.display()))?;
    }

    // Export desktop icon sizes from Row 3 (Sit, col 0) for Linux packaging.
    if pet == "orange_tabby" && y_bands.len() >= 4 {
        export_app_icons(root, &atlas, atlas_w, cell_w, cell_h, 3, 0)?;
    }

    Ok(PackReport {
        pet: pet.to_string(),
        bands: y_bands.len(),
        cols,
        cell_width: cell_w,
        cell_height: cell_h,
        atlas_path,
    })
}

fn export_app_icons(
    root: &Path,
    atlas: &[u8],
    atlas_w: u32,
    cell_w: u32,
    cell_h: u32,
    row: u32,
    col: u32,
) -> Result<(), String> {
    let atlas_h = (atlas.len() / 4) as u32 / atlas_w;
    let src = RgbaImg {
        w: atlas_w,
        h: atlas_h,
        data: atlas,
    };
    let sx0 = (col * cell_w) as i32;
    let sy0 = (row * cell_h) as i32;

    for size in [64u32, 128, 256] {
        let mut icon = vec![0u8; (size * size * 4) as usize];
        // Fit square icon nicely around the sitting cat without touching adjacent cells.
        let side = cell_w.max(cell_h);
        let dx_pad = ((side - cell_w) / 2) as i32;
        let dy_pad = ((side - cell_h) / 2) as i32;
        let clip = [
            sx0,
            sy0,
            sx0 + cell_w as i32 - 1,
            sy0 + cell_h as i32 - 1,
        ];
        downsample_crisp_into(
            src,
            sx0 - dx_pad,
            sy0 - dy_pad,
            side,
            side,
            clip,
            &mut icon,
            size,
            0,
            0,
            size,
            size,
        );
        let icon_path = root
            .join("packaging/linux/icons")
            .join(format!("purru_{size}.png"));
        save_rgba_png(&icon_path, size, size, &icon)?;
    }
    Ok(())
}

fn default_orange_tabby_toml(pet: &str, cell_w: u32, cell_h: u32) -> String {
    format!(
        r#"[meta]
id = "{pet}"
display_name = "Mochi (Orange Tabby)"
atlas = "atlas.png"
cell_width = {cell_w}
cell_height = {cell_h}
baseline_from_bottom = 0
default_facing = "right"
start_state = "sit"

[behavior]
decision_interval_sec = [3.5, 9.0]
edge_padding_px = 16
zoomie_cooldown_sec = 45.0

[states.idle]
row = 0
frames = 4
frame_ms = 260
loop_mode = "ping_pong"
speed_px_s = 0.0
min_duration_sec = 2.5
max_duration_sec = 7.0
weight = 22
transitions = ["walk", "run", "sit", "jump", "bat", "stretch"]

[states.walk]
row = 1
frames = 4
frame_ms = 145
loop_mode = "loop"
speed_px_s = 72.0
min_duration_sec = 3.0
max_duration_sec = 10.0
weight = 14
transitions = ["idle", "run", "jump"]

[states.run]
row = 2
frames = 4
frame_ms = 90
loop_mode = "loop"
speed_px_s = 220.0
min_duration_sec = 1.5
max_duration_sec = 4.0
weight = 4
transitions = ["walk", "idle", "jump"]

[states.sit]
row = 3
frames = 4
frame_ms = 220
loop_mode = "ping_pong"
speed_px_s = 0.0
min_duration_sec = 4.0
max_duration_sec = 12.0
weight = 26
transitions = ["idle", "sleep", "bat", "stretch"]

[states.sleep]
row = 4
frames = 4
frame_ms = 520
loop_mode = "loop"
speed_px_s = 0.0
min_duration_sec = 14.0
max_duration_sec = 45.0
weight = 38
transitions = ["sit"]

[states.jump]
row = 5
frames = 4
frame_ms = 120
loop_mode = "once"
next_after_once = "idle"
speed_px_s = 95.0
weight = 4
transitions = ["idle", "walk"]

[states.bat]
row = 6
frames = 4
frame_ms = 160
loop_mode = "loop"
speed_px_s = 0.0
min_duration_sec = 2.0
max_duration_sec = 5.0
weight = 8
transitions = ["sit", "idle"]

[states.stretch]
row = 7
frames = 4
frame_ms = 240
loop_mode = "once"
next_after_once = "idle"
speed_px_s = 0.0
weight = 10
transitions = ["idle", "sit"]
"#
    )
}
