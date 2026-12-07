use crate::lang::t;


pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub frames: Vec<Vec<u8>>,
    pub durations: Vec<i64>,
    pub tags: Vec<(String, usize, usize)>,
}

const LAYER_VISIBLE: u16 = 1;
const LAYER_BACKGROUND: u16 = 8;
const LAYER_REFERENCE: u16 = 64;

struct Layer {
    flags: u16,
    kind: u16,
    level: u16,
    opacity: u8,
    shown: bool,
}

#[derive(Clone)]
struct Cel {
    layer: usize,
    x: i64,
    y: i64,
    opacity: u8,
    z: i64,
    w: usize,
    h: usize,
    px: Vec<u8>,
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.b.len()).ok_or_else(broken)?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    fn i16(&mut self) -> Result<i16, String> {
        Ok(self.u16()? as i16)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn skip(&mut self, n: usize) -> Result<(), String> {
        self.take(n).map(|_| ())
    }
    fn string(&mut self) -> Result<String, String> {
        let n = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

fn broken() -> String {
    t("Aseprite 파일이 망가졌거나 읽을 수 없는 형식이에요.").into()
}

fn mul_un8(a: i32, b: i32) -> i32 {
    let t = a * b + 0x80;
    ((t >> 8) + t) >> 8
}

fn blend_normal(dst: &mut [u8], src: [u8; 4], opacity: i32) {
    if dst[3] == 0 {
        dst[..3].copy_from_slice(&src[..3]);
        dst[3] = mul_un8(src[3] as i32, opacity) as u8;
        return;
    }
    if src[3] == 0 {
        return;
    }
    let ba = dst[3] as i32;
    let sa = mul_un8(src[3] as i32, opacity);
    let ra = sa + ba - mul_un8(ba, sa);
    if ra == 0 {
        return;
    }
    for i in 0..3 {
        let (b, s) = (dst[i] as i32, src[i] as i32);
        dst[i] = (b + (s - b) * sa / ra) as u8;
    }
    dst[3] = ra as u8;
}

pub fn read(bytes: &[u8]) -> Result<Sprite, String> {
    let mut r = Reader { b: bytes, at: 0 };
    r.skip(4)?;
    if r.u16()? != 0xA5E0 {
        return Err(t("Aseprite 파일(.aseprite)이 아니에요.").into());
    }
    let frame_count = r.u16()? as usize;
    let (w, h) = (r.u16()? as usize, r.u16()? as usize);
    let depth = r.u16()?;
    let flags = r.u32()?;
    r.skip(2 + 8)?;
    let transparent = r.u8()?;
    r.skip(128 - r.at)?;
    if !matches!(depth, 8 | 16 | 32) || w == 0 || h == 0 || frame_count == 0 {
        return Err(broken());
    }
    if w * h > 4096 * 4096 {
        return Err(t("그림이 너무 커요.").into());
    }
    let layer_opacity_valid = flags & 1 != 0;

    let mut layers: Vec<Layer> = Vec::new();
    let mut palette: Vec<[u8; 4]> = vec![[0, 0, 0, 255]; 256];
    let mut tags = Vec::new();
    let mut cels: Vec<Vec<Cel>> = Vec::new();
    let mut durations = Vec::new();

    for _ in 0..frame_count {
        let start = r.at;
        let size = r.u32()? as usize;
        if r.u16()? != 0xF1FA || size < 16 {
            return Err(broken());
        }
        let old_chunks = r.u16()? as usize;
        durations.push(r.u16()? as i64);
        r.skip(2)?;
        let new_chunks = r.u32()? as usize;
        let chunks = if new_chunks == 0 { old_chunks } else { new_chunks };
        let frame_end = start.checked_add(size).filter(|&e| e <= bytes.len()).ok_or_else(broken)?;
        let mut frame_cels: Vec<Cel> = Vec::new();

        for _ in 0..chunks {
            let chunk_start = r.at;
            let chunk_size = r.u32()? as usize;
            let kind = r.u16()?;
            let chunk_end = chunk_start.checked_add(chunk_size).filter(|&e| e <= frame_end && chunk_size >= 6).ok_or_else(broken)?;
            let mut c = Reader { b: &bytes[..chunk_end], at: r.at };
            match kind {
                0x2004 => {
                    let flags = c.u16()?;
                    let kind = c.u16()?;
                    let level = c.u16()?;
                    c.skip(4)?;
                    let _blend = c.u16()?;
                    let opacity = c.u8()?;
                    let parent_shown = layers.iter().rev().find(|l| l.level + 1 == level).map_or(true, |p| p.shown);
                    let shown = parent_shown && flags & LAYER_VISIBLE != 0 && flags & LAYER_REFERENCE == 0;
                    layers.push(Layer { flags, kind, level, opacity: if layer_opacity_valid { opacity } else { 255 }, shown });
                }
                0x2005 => {
                    let layer = c.u16()? as usize;
                    let x = c.i16()? as i64;
                    let y = c.i16()? as i64;
                    let opacity = c.u8()?;
                    let cel_type = c.u16()?;
                    let z = c.i16()? as i64;
                    c.skip(5)?;
                    match cel_type {
                        0 | 2 => {
                            let (cw, ch) = (c.u16()? as usize, c.u16()? as usize);
                            let bpp = (depth / 8) as usize;
                            let raw = if cel_type == 0 {
                                c.take(cw * ch * bpp)?.to_vec()
                            } else {
                                miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&bytes[c.at..chunk_end], cw * ch * bpp)
                                    .map_err(|_| broken())?
                            };
                            if raw.len() < cw * ch * bpp {
                                return Err(broken());
                            }
                            let background = layers.get(layer).is_some_and(|l| l.flags & LAYER_BACKGROUND != 0);
                            let mut px = vec![0u8; cw * ch * 4];
                            for i in 0..cw * ch {
                                let p: [u8; 4] = match depth {
                                    32 => [raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]],
                                    16 => [raw[i * 2], raw[i * 2], raw[i * 2], raw[i * 2 + 1]],
                                    _ => {
                                        let idx = raw[i];
                                        if idx == transparent && !background {
                                            [0, 0, 0, 0]
                                        } else {
                                            palette[idx as usize]
                                        }
                                    }
                                };
                                px[i * 4..i * 4 + 4].copy_from_slice(&p);
                            }
                            frame_cels.push(Cel { layer, x, y, opacity, z, w: cw, h: ch, px });
                        }
                        1 => {
                            let from = c.u16()? as usize;
                            if let Some(prev) = cels.get(from).and_then(|f| f.iter().find(|p| p.layer == layer)) {
                                frame_cels.push(Cel { x, y, opacity, z, ..prev.clone() });
                            }
                        }
                        _ => {}
                    }
                }
                0x2018 => {
                    let n = c.u16()?;
                    c.skip(8)?;
                    tags.clear();
                    for _ in 0..n {
                        let from = c.u16()? as usize;
                        let to = c.u16()? as usize;
                        c.skip(1 + 2 + 6 + 3 + 1)?;
                        tags.push((c.string()?, from, to));
                    }
                }
                0x2019 => {
                    let size = c.u32()? as usize;
                    let first = c.u32()? as usize;
                    let last = c.u32()? as usize;
                    c.skip(8)?;
                    if palette.len() < size {
                        palette.resize(size, [0, 0, 0, 255]);
                    }
                    for i in first..=last {
                        let entry_flags = c.u16()?;
                        let rgba = [c.u8()?, c.u8()?, c.u8()?, c.u8()?];
                        if entry_flags & 1 != 0 {
                            c.string()?;
                        }
                        if i < palette.len() {
                            palette[i] = rgba;
                        }
                    }
                }
                _ => {}
            }
            r.at = chunk_end;
        }
        cels.push(frame_cels);
        r.at = frame_end;
    }

    let mut frames = Vec::with_capacity(frame_count);
    for frame_cels in &cels {
        let mut order: Vec<&Cel> = frame_cels.iter().filter(|c| layers.get(c.layer).is_some_and(|l| l.shown && l.kind == 0)).collect();
        order.sort_by_key(|c| (c.layer as i64 + c.z, c.z));
        let mut img = vec![0u8; w * h * 4];
        for cel in order {
            let opacity = mul_un8(cel.opacity as i32, layers[cel.layer].opacity as i32);
            for cy in 0..cel.h {
                let y = cel.y + cy as i64;
                if y < 0 || y >= h as i64 {
                    continue;
                }
                for cx in 0..cel.w {
                    let x = cel.x + cx as i64;
                    if x < 0 || x >= w as i64 {
                        continue;
                    }
                    let s = (cy * cel.w + cx) * 4;
                    let d = (y as usize * w + x as usize) * 4;
                    let src = [cel.px[s], cel.px[s + 1], cel.px[s + 2], cel.px[s + 3]];
                    blend_normal(&mut img[d..d + 4], src, opacity);
                }
            }
        }
        frames.push(img);
    }

    Ok(Sprite { w, h, frames, durations, tags })
}
