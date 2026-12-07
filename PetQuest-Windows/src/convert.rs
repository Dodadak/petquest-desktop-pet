#![cfg_attr(not(windows), allow(dead_code))]

use crate::lang::t;
use std::path::{Path, PathBuf};

pub const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp", "heic", "heif"];
pub const VIDEO_EXTS: &[&str] = &["mp4", "mov", "m4v", "wmv", "avi"];
pub const DOC_EXTS: &[&str] = &["txt", "md"];
pub const SCORE_EXTS: &[&str] = &["mscz", "mscx"];
// LibreOffice handles these; old HWP 97 only.
pub const OFFICE_OUTPUTS: &[(&[&str], &[&str])] = &[
    (&["doc", "docx", "odt", "rtf", "hwp"], &["pdf", "docx", "txt"]),
    (&["xls", "xlsx", "ods", "csv"], &["pdf", "xlsx", "csv"]),
    (&["ppt", "pptx", "odp"], &["pdf", "pptx"]),
];
pub const GIF_SECONDS: f64 = 10.0;
pub const GIF_FPS: f64 = 10.0;
pub const GIF_MAX_SIDE: usize = 480;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Png,
    Jpg,
    Gif,
    Tiff,
    Bmp,
    Pdf,
    VideoGif,
    DocPdf,
    ScorePdf,
    Office(&'static str),
    PdfScore,
}

impl Target {
    pub fn title(self) -> &'static str {
        match self {
            Target::Png => "PNG",
            Target::Jpg => "JPG",
            Target::Gif | Target::VideoGif => "GIF",
            Target::Tiff => "TIFF",
            Target::Bmp => "BMP",
            Target::Pdf | Target::DocPdf | Target::ScorePdf => "PDF",
            Target::Office(ext) => match ext {
                "pdf" => "PDF",
                "docx" => "DOCX",
                "txt" => "TXT",
                "xlsx" => "XLSX",
                "csv" => "CSV",
                _ => "PPTX",
            },
            Target::PdfScore => "MSCZ",
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Target::Png => "png",
            Target::Jpg => "jpg",
            Target::Gif | Target::VideoGif => "gif",
            Target::Tiff => "tiff",
            Target::Bmp => "bmp",
            Target::Pdf | Target::DocPdf | Target::ScorePdf => "pdf",
            Target::Office(ext) => ext,
            Target::PdfScore => "mscz",
        }
    }
}

pub fn ext_of(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

pub struct Tools {
    pub musescore: bool,
    pub office: bool,
    pub omr: bool,
}

pub fn options(path: &Path, tools: &Tools) -> Vec<Target> {
    let e = ext_of(path);
    if IMAGE_EXTS.contains(&e.as_str()) {
        let own = match e.as_str() {
            "jpeg" => "jpg",
            "tif" => "tiff",
            x => x,
        };
        let mut list: Vec<Target> = [Target::Png, Target::Jpg, Target::Gif, Target::Tiff, Target::Bmp].into_iter().filter(|t| t.ext() != own).collect();
        list.push(Target::Pdf);
        return list;
    }
    if VIDEO_EXTS.contains(&e.as_str()) {
        return vec![Target::VideoGif];
    }
    if e == "pdf" {
        let mut list = Vec::new();
        if tools.office {
            list.push(Target::Office("docx"));
        }
        if tools.omr && tools.musescore {
            list.push(Target::PdfScore);
        }
        return list;
    }
    if tools.office {
        if let Some((_, outs)) = OFFICE_OUTPUTS.iter().find(|(ins, _)| ins.contains(&e.as_str())) {
            return outs.iter().filter(|o| **o != e).map(|o| Target::Office(o)).collect();
        }
    }
    if DOC_EXTS.contains(&e.as_str()) {
        return vec![Target::DocPdf];
    }
    if SCORE_EXTS.contains(&e.as_str()) && tools.musescore {
        return vec![Target::ScorePdf];
    }
    Vec::new()
}

pub fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut p = dir.join(format!("{stem}.{ext}"));
    let mut n = 1;
    while p.exists() {
        p = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    p
}

pub fn write_beside(src: &Path, ext: &str, fallback: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("변환");
    let first = unique_path(src.parent().unwrap_or(fallback), stem, ext);
    if std::fs::write(&first, bytes).is_ok() {
        return Ok(first);
    }
    let second = unique_path(fallback, stem, ext);
    std::fs::write(&second, bytes).map_err(|e| format!("{}: {e}", t("파일을 저장하지 못했어요")))?;
    Ok(second)
}

/// `file:///` URL for LibreOffice's -env:UserInstallation (spaces, Korean names escaped).
pub fn file_url(p: &Path) -> String {
    let raw = p.to_string_lossy().replace('\\', "/");
    let mut url = String::from(if raw.starts_with('/') { "file://" } else { "file:///" });
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || b"/:._-".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

/// First file with `ext` anywhere under `dir`, by sorted path.
pub fn find_ext(dir: &Path, ext: &str) -> Option<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if ext_of(&p) == ext {
                found.push(p);
            }
        }
    }
    found.sort();
    found.into_iter().next()
}

#[derive(Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Image {
    pub fn flatten_white(&mut self) {
        for p in self.px.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for c in &mut p[..3] {
                *c = ((*c as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
            }
            p[3] = 255;
        }
    }

    pub fn has_alpha(&self) -> bool {
        self.px.chunks_exact(4).any(|p| p[3] < 255)
    }

    pub fn fit(&self, max_side: usize) -> Image {
        let big = self.w.max(self.h);
        if big <= max_side || big == 0 {
            return self.clone();
        }
        let s = max_side as f64 / big as f64;
        let (nw, nh) = (((self.w as f64 * s).round() as usize).max(1), ((self.h as f64 * s).round() as usize).max(1));
        let mut out = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            let (y0, y1) = (y * self.h / nh, ((y + 1) * self.h / nh).max(y * self.h / nh + 1));
            for x in 0..nw {
                let (x0, x1) = (x * self.w / nw, ((x + 1) * self.w / nw).max(x * self.w / nw + 1));
                let mut acc = [0u32; 4];
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let o = (sy * self.w + sx) * 4;
                        for c in 0..4 {
                            acc[c] += self.px[o + c] as u32;
                        }
                    }
                }
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                let o = (y * nw + x) * 4;
                for c in 0..4 {
                    out[o + c] = (acc[c] / n) as u8;
                }
            }
        }
        Image { w: nw, h: nh, px: out }
    }
}

const TRANSPARENT: u8 = 255;
const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

fn palette() -> Vec<u8> {
    let mut p = vec![0u8; 256 * 3];
    for i in 0..252 {
        let (r, g, b) = (i / 42, (i / 6) % 7, i % 6);
        p[i * 3] = (r * 51) as u8;
        p[i * 3 + 1] = (g * 255 / 6) as u8;
        p[i * 3 + 2] = (b * 51) as u8;
    }
    p
}

fn quantize(img: &Image) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.w * img.h);
    for y in 0..img.h {
        for x in 0..img.w {
            let o = (y * img.w + x) * 4;
            if img.px[o + 3] < 128 {
                out.push(TRANSPARENT);
                continue;
            }
            let d = BAYER[y % 4][x % 4] / 16.0 - 0.5;
            let level = |v: u8, steps: f32| ((v as f32 / 255.0 * steps + d).round().clamp(0.0, steps)) as usize;
            let (r, g, b) = (level(img.px[o], 5.0), level(img.px[o + 1], 6.0), level(img.px[o + 2], 5.0));
            out.push((r * 42 + g * 6 + b) as u8);
        }
    }
    out
}

fn lzw(indices: &[u8]) -> Vec<u8> {
    const MIN: u32 = 8;
    let clear = 1u32 << MIN;
    let eoi = clear + 1;
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    let mut emit = |code: u32, size: u32, out: &mut Vec<u8>| {
        acc |= code << bits;
        bits += size;
        while bits >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            bits -= 8;
        }
    };
    let mut dict = vec![0u16; 4096 * 256];
    let mut size = MIN + 1;
    let mut next = eoi + 1;
    emit(clear, size, &mut out);
    let Some((&first, rest)) = indices.split_first() else {
        emit(eoi, size, &mut out);
        if bits > 0 {
            out.push(acc as u8);
        }
        return out;
    };
    let mut cur = first as u32;
    for &k in rest {
        let slot = cur as usize * 256 + k as usize;
        if dict[slot] != 0 {
            cur = dict[slot] as u32;
            continue;
        }
        emit(cur, size, &mut out);
        if next < 4096 {
            dict[slot] = next as u16;
            if next == 1 << size {
                size += 1;
            }
            next += 1;
        } else {
            emit(clear, size, &mut out);
            dict.iter_mut().for_each(|v| *v = 0);
            size = MIN + 1;
            next = eoi + 1;
        }
        cur = k as u32;
    }
    emit(cur, size, &mut out);
    emit(eoi, size, &mut out);
    if bits > 0 {
        out.push(acc as u8);
    }
    out
}

pub fn encode_gif(frames: &[Image], delay_cs: u16) -> Result<Vec<u8>, String> {
    let first = frames.first().ok_or(t("GIF로 만들 그림이 없어요."))?;
    let (w, h) = (first.w, first.h);
    if w > 65535 || h > 65535 {
        return Err(t("이 이미지는 너무 커서 GIF로 바꿀 수 없어요.").into());
    }
    let mut g = Vec::new();
    g.extend_from_slice(b"GIF89a");
    g.extend_from_slice(&(w as u16).to_le_bytes());
    g.extend_from_slice(&(h as u16).to_le_bytes());
    g.extend_from_slice(&[0xF7, 0, 0]);
    g.extend_from_slice(&palette());
    if frames.len() > 1 {
        g.extend_from_slice(&[0x21, 0xFF, 0x0B]);
        g.extend_from_slice(b"NETSCAPE2.0");
        g.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
    }
    for f in frames {
        if f.w != w || f.h != h {
            return Err(t("프레임 크기가 서로 달라요.").into());
        }
        let alpha = f.has_alpha();
        g.extend_from_slice(&[0x21, 0xF9, 0x04, if alpha { (2 << 2) | 1 } else { 1 << 2 }]);
        g.extend_from_slice(&delay_cs.to_le_bytes());
        g.extend_from_slice(&[TRANSPARENT, 0x00]);
        g.extend_from_slice(&[0x2C, 0, 0, 0, 0]);
        g.extend_from_slice(&(w as u16).to_le_bytes());
        g.extend_from_slice(&(h as u16).to_le_bytes());
        g.push(0);
        g.push(8);
        for chunk in lzw(&quantize(f)).chunks(255) {
            g.push(chunk.len() as u8);
            g.extend_from_slice(chunk);
        }
        g.push(0);
    }
    g.push(0x3B);
    Ok(g)
}

pub fn pdf_from_image(img: &Image) -> Vec<u8> {
    let mut flat = img.clone();
    flat.flatten_white();
    let rgb: Vec<u8> = flat.px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let data = miniz_oxide::deflate::compress_to_vec_zlib(&rgb, 6);
    let (pw, ph) = (img.w as f64 * 0.75, img.h as f64 * 0.75);
    let content = format!("q {pw:.2} 0 0 {ph:.2} 0 0 cm /Im0 Do Q");

    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    let mut obj = |pdf: &mut Vec<u8>, head: String, stream: Option<&[u8]>| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{head}\n", offsets.len()).as_bytes());
        if let Some(s) = stream {
            pdf.extend_from_slice(b"stream\n");
            pdf.extend_from_slice(s);
            pdf.extend_from_slice(b"\nendstream\n");
        }
        pdf.extend_from_slice(b"endobj\n");
    };
    obj(&mut pdf, "<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    obj(&mut pdf, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(), None);
    obj(
        &mut pdf,
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>"),
        None,
    );
    obj(
        &mut pdf,
        format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>", img.w, img.h, data.len()),
        Some(&data),
    );
    obj(&mut pdf, format!("<< /Length {} >>", content.len()), Some(content.as_bytes()));
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for o in &offsets {
        pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lzw_decode(data: &[u8], count: usize) -> Vec<u8> {
        let (clear, eoi) = (256u32, 257u32);
        let mut table: Vec<Vec<u8>> = Vec::new();
        let reset = |t: &mut Vec<Vec<u8>>| {
            *t = (0..=255u8).map(|i| vec![i]).collect();
            t.push(vec![]);
            t.push(vec![]);
        };
        reset(&mut table);
        let (mut size, mut pos, mut out, mut prev): (u32, usize, Vec<u8>, Option<Vec<u8>>) = (9, 0, Vec::new(), None);
        loop {
            let mut code = 0u32;
            for i in 0..size as usize {
                let bit = pos + i;
                code |= ((data[bit / 8] >> (bit % 8)) as u32 & 1) << i;
            }
            pos += size as usize;
            if code == clear {
                reset(&mut table);
                size = 9;
                prev = None;
                continue;
            }
            if code == eoi {
                break;
            }
            let entry = if (code as usize) < table.len() {
                table[code as usize].clone()
            } else {
                let p = prev.clone().unwrap();
                let mut e = p.clone();
                e.push(p[0]);
                e
            };
            if let Some(p) = prev {
                if table.len() < 4096 {
                    let mut n = p;
                    n.push(entry[0]);
                    table.push(n);
                    if table.len() == 1 << size && size < 12 {
                        size += 1;
                    }
                }
            }
            out.extend_from_slice(&entry);
            prev = Some(entry);
        }
        assert_eq!(out.len(), count);
        out
    }

    #[test]
    fn lzw_round_trip() {
        let mut seed = 7u32;
        let mut noisy = Vec::new();
        for _ in 0..60000 {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            noisy.push((seed >> 16) as u8 % 9 * 25);
        }
        for data in [vec![], vec![5], vec![1u8; 70000], noisy] {
            let enc = lzw(&data);
            assert_eq!(lzw_decode(&enc, data.len()), data);
        }
    }

    #[test]
    fn options_by_extension() {
        let none = Tools { musescore: false, office: false, omr: false };
        let all = Tools { musescore: true, office: true, omr: true };
        let t = |p: &str| options(Path::new(p), &none).iter().map(|t| t.title()).collect::<Vec<_>>().join(",");
        let a = |p: &str| options(Path::new(p), &all).iter().map(|t| t.title()).collect::<Vec<_>>().join(",");
        assert_eq!(t("a.png"), "JPG,GIF,TIFF,BMP,PDF");
        assert_eq!(t("a.JPEG"), "PNG,GIF,TIFF,BMP,PDF");
        assert_eq!(t("a.mp4"), "GIF");
        assert_eq!(t("a.txt"), "PDF");
        assert_eq!(t("a.mscz"), "");
        assert_eq!(options(Path::new("a.mscz"), &all), vec![Target::ScorePdf]);
        assert_eq!(t("a.zip"), "");
        assert_eq!(t("a.docx"), "");
        assert_eq!(t("a.pdf"), "");
        assert_eq!(a("a.pdf"), "DOCX,MSCZ");
        assert_eq!(a("a.DOCX"), "PDF,TXT");
        assert_eq!(a("a.hwp"), "PDF,DOCX,TXT");
        assert_eq!(a("a.csv"), "PDF,XLSX");
        assert_eq!(a("a.ppt"), "PDF,PPTX");
        assert_eq!(a("a.txt"), "PDF");
        assert_eq!(options(Path::new("a.xls"), &all)[2].ext(), "csv");
    }

    #[test]
    fn file_urls_and_search() {
        assert_eq!(file_url(Path::new(r"C:\Users\김 a\lo")), "file:///C:/Users/%EA%B9%80%20a/lo");
        assert_eq!(file_url(Path::new("/tmp/x y")), "file:///tmp/x%20y");
        let dir = std::env::temp_dir().join(format!("pq-find-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("b")).unwrap();
        std::fs::write(dir.join("b/z.mxl"), b"").unwrap();
        std::fs::write(dir.join("a.txt"), b"").unwrap();
        assert_eq!(find_ext(&dir, "mxl"), Some(dir.join("b/z.mxl")));
        assert_eq!(find_ext(&dir, "pdf"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn writes_gif_and_pdf() {
        let img = Image { w: 40, h: 30, px: (0..40 * 30).flat_map(|i| [(i % 40 * 6) as u8, (i / 40 * 8) as u8, 128, if i % 7 == 0 { 0 } else { 255 }]).collect() };
        assert!(encode_gif(&[img.clone(), img.fit(20)], 10).is_err());
        let one = encode_gif(&[img.clone()], 0).unwrap();
        assert!(one.starts_with(b"GIF89a") && one.ends_with(&[0x3B]));
        let pdf = pdf_from_image(&img);
        assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
        if let Ok(dir) = std::env::var("PETQUEST_CONVERT_OUT") {
            let frames: Vec<Image> = (0..12).map(|f| Image { w: 64, h: 48, px: (0..64 * 48).flat_map(|i| [((i % 64 + f * 5) * 4) as u8, (i / 64 * 5) as u8, 200, 255]).collect() }).collect();
            std::fs::write(Path::new(&dir).join("anim.gif"), encode_gif(&frames, 10).unwrap()).unwrap();
            std::fs::write(Path::new(&dir).join("still.gif"), one).unwrap();
            std::fs::write(Path::new(&dir).join("image.pdf"), pdf).unwrap();
        }
    }

    #[test]
    fn fit_shrinks_keeping_ratio() {
        let img = Image { w: 960, h: 540, px: vec![200; 960 * 540 * 4] };
        let s = img.fit(480);
        assert_eq!((s.w, s.h), (480, 270));
        assert!(s.px.iter().all(|&v| v == 200));
    }
}
