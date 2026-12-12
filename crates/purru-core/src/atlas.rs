use std::io::Cursor;

#[derive(Debug, Clone)]
pub struct SpriteAtlas {
    pub width: u32,
    pub height: u32,
    pub cell_width: u32,
    pub cell_height: u32,
    /// Straight RGBA8 pixels row-major.
    pub rgba: Vec<u8>,
}

pub fn decode_png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("decode png header: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("decode png frame: {e}"))?;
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

impl SpriteAtlas {
    pub fn from_png_bytes(bytes: &[u8], cell_width: u32, cell_height: u32) -> Result<Self, String> {
        let (width, height, rgba) = decode_png_rgba(bytes)?;
        Ok(Self {
            width,
            height,
            cell_width,
            cell_height,
            rgba,
        })
    }

    pub fn from_raw_rgba(
        width: u32,
        height: u32,
        cell_width: u32,
        cell_height: u32,
        rgba: Vec<u8>,
    ) -> Result<Self, String> {
        if rgba.len() != (width * height * 4) as usize {
            return Err("raw RGBA length mismatch".into());
        }
        Ok(Self {
            width,
            height,
            cell_width,
            cell_height,
            rgba,
        })
    }

    /// Render a single `(row, col)` frame into a premultiplied little-endian ARGB8888
    /// (`[B, G, R, A]`) buffer of size `dst_w x dst_h` using crisp nearest-neighbor scaling.
    pub fn render_frame_bgra_premul(
        &self,
        row: u32,
        col: u32,
        flip_x: bool,
        dst_w: u32,
        dst_h: u32,
        dst: &mut [u8],
    ) {
        debug_assert_eq!(dst.len(), (dst_w * dst_h * 4) as usize);
        let src_x0 = col * self.cell_width;
        let src_y0 = row * self.cell_height;

        for dy in 0..dst_h {
            let sy = src_y0 + ((dy * self.cell_height) / dst_h).min(self.cell_height - 1);
            let src_row_off = (sy * self.width) as usize;
            let dst_row_off = (dy * dst_w * 4) as usize;

            for dx in 0..dst_w {
                let sx_rel = ((dx * self.cell_width) / dst_w).min(self.cell_width - 1);
                let sx = if flip_x {
                    src_x0 + (self.cell_width - 1 - sx_rel)
                } else {
                    src_x0 + sx_rel
                };
                let sidx = (src_row_off + sx as usize) * 4;
                let r = self.rgba[sidx] as u16;
                let g = self.rgba[sidx + 1] as u16;
                let b = self.rgba[sidx + 2] as u16;
                let a = self.rgba[sidx + 3] as u16;

                let didx = dst_row_off + (dx as usize) * 4;
                if a == 0 {
                    dst[didx..didx + 4].copy_from_slice(&[0, 0, 0, 0]);
                } else if a == 255 {
                    dst[didx] = b as u8;
                    dst[didx + 1] = g as u8;
                    dst[didx + 2] = r as u8;
                    dst[didx + 3] = 255;
                } else {
                    dst[didx] = ((b * a) / 255) as u8;
                    dst[didx + 1] = ((g * a) / 255) as u8;
                    dst[didx + 2] = ((r * a) / 255) as u8;
                    dst[didx + 3] = a as u8;
                }
            }
        }
    }
}
