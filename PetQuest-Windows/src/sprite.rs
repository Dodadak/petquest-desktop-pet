
use crate::lang::t;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
pub struct Tag {
    pub from: usize,
    pub to: usize,
    pub duration: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteInfo {
    pub cell_width: usize,
    pub cell_height: usize,
    pub frame_count: usize,
    pub stand_height: usize,
    pub foot_pad: Option<usize>,
    pub walk_speed: f64,
    pub tags: HashMap<String, Tag>,
    #[serde(default)]
    pub dizzy_hold: Option<f64>,
}

impl SpriteInfo {
    pub fn foot_pad(&self) -> usize {
        self.foot_pad.unwrap_or(4)
    }
}

const BAND: usize = 16;
const OPAQUE: u8 = 50;

pub struct Sprite {
    pub info: SpriteInfo,
    pub frame_top: Vec<usize>,
    pub frame_left: Vec<usize>,
    pub frame_right: Vec<usize>,
    pub seat_depth: f64,
    opaque: Vec<u64>,
    bands: Vec<Vec<Vec<u8>>>,
}

impl Sprite {
    pub fn load(json: &[u8], png_bytes: &[u8]) -> Result<Sprite, String> {
        let info: SpriteInfo = serde_json::from_slice(json).map_err(|e| format!("{}: {e}", t("JSON을 읽지 못했어요")))?;
        let (cw, ch, n) = (info.cell_width, info.cell_height, info.frame_count);
        if cw == 0 || ch == 0 || n == 0 {
            return Err(t("JSON의 칸 크기나 프레임 수가 0이에요.").into());
        }
        for (name, t) in &info.tags {
            if t.from > t.to || t.to >= n || t.duration == 0 {
                return Err(crate::lang::tf("'{}' 태그 범위가 이상해요.", &[name]));
            }
        }

        let cell_bits = cw * ch;
        let mut opaque = vec![0u64; (n * cell_bits + 63) / 64];
        let mut frame_top = vec![usize::MAX; n];
        let mut frame_left = vec![usize::MAX; n];
        let mut frame_right = vec![0usize; n];
        let mut bands: Vec<Vec<Vec<u8>>> = vec![Vec::with_capacity((ch + BAND - 1) / BAND); n];
        let mut band_buf = vec![0u8; n * cw * BAND * 4];
        let mut rows_in_band = 0;

        let flush = |band_buf: &mut [u8], rows: usize, bands: &mut Vec<Vec<Vec<u8>>>| {
            for (f, frame_bands) in bands.iter_mut().enumerate() {
                let start = f * cw * BAND * 4;
                let slice = &band_buf[start..start + rows * cw * 4];
                frame_bands.push(lz4_flex::block::compress_prepend_size(slice));
            }
        };

        for_each_row(png_bytes, |y, row| {
            if y >= ch {
                return Ok(());
            }
            if row.len() < n * cw * 4 {
                return Err(t("PNG 너비가 JSON과 맞지 않아요.").to_string());
            }
            let ry = y % BAND;
            for f in 0..n {
                let dst_base = f * cw * BAND * 4 + ry * cw * 4;
                for x in 0..cw {
                    let s = (f * cw + x) * 4;
                    let (r, g, b, a) = (row[s] as u32, row[s + 1] as u32, row[s + 2] as u32, row[s + 3]);
                    let d = dst_base + x * 4;
                    let a32 = a as u32;
                    band_buf[d] = ((b * a32 + 127) / 255) as u8;
                    band_buf[d + 1] = ((g * a32 + 127) / 255) as u8;
                    band_buf[d + 2] = ((r * a32 + 127) / 255) as u8;
                    band_buf[d + 3] = a;
                    if a > OPAQUE {
                        let bit = f * cell_bits + y * cw + x;
                        opaque[bit / 64] |= 1 << (bit % 64);
                        if frame_top[f] == usize::MAX {
                            frame_top[f] = y;
                        }
                        frame_left[f] = frame_left[f].min(x);
                        frame_right[f] = frame_right[f].max(x);
                    }
                }
            }
            rows_in_band += 1;
            if rows_in_band == BAND || y == ch - 1 {
                flush(&mut band_buf, rows_in_band, &mut bands);
                band_buf.iter_mut().for_each(|v| *v = 0);
                rows_in_band = 0;
            }
            Ok(())
        })?;
        if bands[0].len() != (ch + BAND - 1) / BAND {
            return Err(t("PNG 높이가 JSON보다 작아요.").into());
        }
        for f in 0..n {
            if frame_top[f] == usize::MAX {
                frame_top[f] = 0;
            }
            if frame_left[f] == usize::MAX {
                frame_left[f] = 0;
                frame_right[f] = cw - 1;
            }
        }

        let mut sprite = Sprite { info, frame_top, frame_left, frame_right, seat_depth: 0.0, opaque, bands };
        sprite.seat_depth = sprite.compute_seat_depth();
        Ok(sprite)
    }

    pub fn has(&self, tag: &str) -> bool {
        self.info.tags.contains_key(tag)
    }

    pub fn tag(&self, tag: &str) -> Option<&Tag> {
        self.info.tags.get(tag)
    }

    pub fn length(&self, tag: &str) -> f64 {
        self.tag(tag).map_or(0.0, |t| ((t.to - t.from + 1) as f64) * t.duration as f64 / 1000.0)
    }

    pub fn is_opaque(&self, frame: usize, x: i64, y: i64) -> bool {
        let (cw, ch) = (self.info.cell_width as i64, self.info.cell_height as i64);
        if x < 0 || y < 0 || x >= cw || y >= ch || frame >= self.info.frame_count {
            return false;
        }
        let bit = frame * (cw * ch) as usize + (y * cw + x) as usize;
        self.opaque[bit / 64] & (1 << (bit % 64)) != 0
    }

    pub fn decode_frame(&self, frame: usize, out: &mut [u8]) {
        let row_bytes = self.info.cell_width * 4;
        let mut off = 0;
        for band in &self.bands[frame.min(self.info.frame_count - 1)] {
            let Ok((size, data)) = lz4_flex::block::uncompressed_size(band) else { continue };
            let Some(dst) = out.get_mut(off..off + size) else { break };
            if lz4_flex::block::decompress_into(data, dst).is_ok() {
                off += size;
            }
        }
        debug_assert_eq!(off % row_bytes, 0);
    }

    fn compute_seat_depth(&self) -> f64 {
        let Some(t) = self.tag("SitIdle") else { return 0.0 };
        let (cw, ch) = (self.info.cell_width, self.info.cell_height);
        let ground_row = ch as i64 - self.info.foot_pad() as i64 - 1;
        let width: Vec<usize> = (0..ch)
            .map(|y| (0..cw).filter(|&x| self.is_opaque(t.from, x as i64, y as i64)).count())
            .collect();
        let rows: Vec<usize> = (0..ch).filter(|&y| width[y] > 0).collect();
        let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return 0.0 };
        let mid = (top + bottom) / 2;
        let widest = width[mid..=bottom].iter().copied().max().unwrap_or(0);
        match (mid..=bottom).rev().find(|&y| width[y] >= widest * 3 / 4) {
            Some(seat) => (ground_row - seat as i64).max(0) as f64,
            None => 0.0,
        }
    }
}

pub fn for_each_row(
    png_bytes: &[u8],
    mut f: impl FnMut(usize, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("{}: {e}", t("PNG를 읽지 못했어요")))?;
    let (color, _) = reader.output_color_type();
    let width = reader.info().width as usize;
    let height = reader.info().height as usize;
    let interlaced = reader.info().interlaced;
    let mut rgba = vec![0u8; width * 4];

    let convert = |src: &[u8], rgba: &mut [u8]| {
        for x in 0..width {
            let (r, g, b, a) = match color {
                png::ColorType::Rgba => (src[x * 4], src[x * 4 + 1], src[x * 4 + 2], src[x * 4 + 3]),
                png::ColorType::Rgb => (src[x * 3], src[x * 3 + 1], src[x * 3 + 2], 255),
                png::ColorType::GrayscaleAlpha => (src[x * 2], src[x * 2], src[x * 2], src[x * 2 + 1]),
                _ => (src[x], src[x], src[x], 255),
            };
            rgba[x * 4..x * 4 + 4].copy_from_slice(&[r, g, b, a]);
        }
    };

    if interlaced {
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut buf).map_err(|e| format!("{}: {e}", t("PNG를 읽지 못했어요")))?;
        for y in 0..height {
            let line = &buf[y * frame.line_size..(y + 1) * frame.line_size];
            convert(line, &mut rgba);
            f(y, &rgba)?;
        }
    } else {
        let mut y = 0;
        while let Some(row) = reader.next_row().map_err(|e| format!("{}: {e}", t("PNG를 읽지 못했어요")))? {
            convert(row.data(), &mut rgba);
            f(y, &rgba)?;
            y += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_main() -> Sprite {
        let json = std::fs::read("assets/main.json").unwrap();
        let png = std::fs::read("assets/main.png").unwrap();
        Sprite::load(&json, &png).unwrap()
    }

    #[test]
    fn loads_main_character() {
        let s = load_main();
        assert_eq!(s.info.frame_count, 539);
        assert!(s.has("IdleFront") && s.has("MoveLeft") && s.has("Crash"));
        assert!(s.length("IdleFront") > 1.0);
        let idle = s.tag("IdleFront").unwrap().from;
        assert!(!s.is_opaque(idle, 0, 0));
        let ground = (s.info.cell_height - s.info.foot_pad() - 1) as i64;
        assert!((0..s.info.cell_width as i64).any(|x| s.is_opaque(idle, x, ground)));
        assert!(s.frame_top[idle] < s.info.cell_height / 2);
    }

    #[test]
    fn seat_depth_matches_mac() {
        assert_eq!(load_main().seat_depth, 38.0);
    }

    #[test]
    fn decode_frame_round_trip() {
        let s = load_main();
        let mut out = vec![0u8; s.info.cell_width * s.info.cell_height * 4];
        let idle = s.tag("IdleFront").unwrap().from;
        s.decode_frame(idle, &mut out);
        for y in (0..s.info.cell_height).step_by(7) {
            for x in (0..s.info.cell_width).step_by(5) {
                let a = out[(y * s.info.cell_width + x) * 4 + 3];
                assert_eq!(a > OPAQUE, s.is_opaque(idle, x as i64, y as i64), "({x},{y})");
            }
        }
    }

    #[test]
    fn rejects_bad_json() {
        assert!(Sprite::load(b"{}", &[]).is_err());
    }

    #[test]
    fn dlc_interactions_load() {
        let Ok(entries) = std::fs::read_dir("DLC/interactions") else { return };
        for e in entries.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            let json = std::fs::read(e.path()).unwrap();
            let s = Sprite::load(&json, &std::fs::read(e.path().with_extension("png")).unwrap()).unwrap();
            let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
            for cat in ["cat", "blackcat"] {
                assert_eq!(v["pair"][cat]["track"].as_array().map(Vec::len), Some(s.info.frame_count), "{:?} {cat}", e.path());
            }
        }
    }
}