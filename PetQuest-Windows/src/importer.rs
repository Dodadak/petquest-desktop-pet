
use crate::lang::t;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const REQUIRED_TAGS: [&str; 4] = ["Walk_Left", "Walk_Right", "Front_Idle", "Fall_Down"];
pub const VERSION: u32 = 9;
const PAD: i64 = 4;
const MARGIN: i64 = 6;

#[derive(Clone, PartialEq)]
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![0; w * h * 4] }
    }
    fn alpha(&self, x: usize, y: usize) -> u8 {
        self.px[(y * self.w + x) * 4 + 3]
    }
}

pub struct Converted {
    pub png: Vec<u8>,
    pub json: Vec<u8>,
}

pub fn sheet_image_path(json_path: &Path) -> Result<PathBuf, String> {
    let root: Value = serde_json::from_slice(&std::fs::read(json_path).map_err(|e| format!("{} ({e})", t("JSON 파일을 읽지 못했어요.")))?)
        .map_err(|_| t("JSON 파일을 읽지 못했어요.").to_string())?;
    let stem = json_path.file_stem().and_then(|s| s.to_str()).unwrap_or("sheet");
    let image = root["meta"]["image"].as_str().map(str::to_string).unwrap_or_else(|| format!("{stem}.png"));
    let name = Path::new(&image).file_name().ok_or(t("JSON의 그림 파일 이름이 이상해요."))?;
    Ok(json_path.with_file_name(name))
}

pub fn is_app_format(json: &[u8]) -> bool {
    serde_json::from_slice::<Value>(json).is_ok_and(|v| v.get("cellWidth").is_some())
}

pub fn convert(sheet_png: &[u8], sheet_json: &[u8]) -> Result<Converted, String> {
    let root: Value = serde_json::from_slice(sheet_json).map_err(|_| t("JSON 파일을 읽지 못했어요.").to_string())?;

    let frame_list: Vec<Value> = match &root["frames"] {
        Value::Array(a) => a.clone(),
        Value::Object(o) => {
            let number = |k: &str| -> i64 {
                k.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).last().and_then(|s| s.parse().ok()).unwrap_or(0)
            };
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by_key(|k| number(k));
            keys.into_iter().map(|k| o[k].clone()).collect()
        }
        _ => Vec::new(),
    };
    if frame_list.is_empty() {
        return Err(t("JSON에 프레임이 없어요.").into());
    }

    let tags: Vec<(String, usize, usize)> = root["meta"]["frameTags"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|t| Some((t["name"].as_str()?.to_string(), t["from"].as_u64()? as usize, t["to"].as_u64()? as usize)))
        .collect();
    let src_tags = tag_frames(&tags)?;

    let sheet = decode_png(sheet_png).map_err(|_| t("시트 그림(PNG)을 읽지 못했어요.").to_string())?;
    let int = |v: &Value, k: &str| v[k].as_i64().unwrap_or(0);
    let mut frames: Vec<Canvas> = Vec::new();
    let mut durations: Vec<i64> = Vec::new();
    for f in &frame_list {
        if f["rotated"].as_bool() == Some(true) {
            return Err(t("회전된 시트는 못 읽어요. 내보낼 때 회전을 꺼 주세요.").into());
        }
        let (r, s, size) = (&f["frame"], &f["spriteSourceSize"], &f["sourceSize"]);
        let (fw, fh) = (int(r, "w").max(0) as usize, int(r, "h").max(0) as usize);
        let mut c = Canvas::new((int(size, "w").max(0) as usize).max(fw), (int(size, "h").max(0) as usize).max(fh));
        let (ox, oy, sx, sy) = (int(s, "x").max(0) as usize, int(s, "y").max(0) as usize, int(r, "x").max(0) as usize, int(r, "y").max(0) as usize);
        for y in 0..fh {
            if sy + y >= sheet.h || oy + y >= c.h {
                continue;
            }
            for x in 0..fw {
                if sx + x >= sheet.w || ox + x >= c.w {
                    continue;
                }
                let a = ((sy + y) * sheet.w + sx + x) * 4;
                let b = ((oy + y) * c.w + ox + x) * 4;
                c.px[b..b + 4].copy_from_slice(&sheet.px[a..a + 4]);
            }
        }
        frames.push(c);
        durations.push(f["duration"].as_i64().unwrap_or(100));
    }
    convert_frames(frames, durations, src_tags)
}

pub fn convert_aseprite(bytes: &[u8]) -> Result<Converted, String> {
    let sprite = crate::aseprite::read(bytes)?;
    let src_tags = tag_frames(&sprite.tags)?;
    let frames = sprite.frames.into_iter().map(|px| Canvas { w: sprite.w, h: sprite.h, px }).collect();
    convert_frames(frames, sprite.durations, src_tags)
}

fn tag_frames(tags: &[(String, usize, usize)]) -> Result<BTreeMap<String, Vec<usize>>, String> {
    let mut src_tags: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (name, a, b) in tags {
        if a <= b {
            src_tags.insert(name.clone(), (*a..=*b).collect());
        }
    }
    let missing: Vec<&str> = REQUIRED_TAGS.iter().copied().filter(|t| !src_tags.contains_key(*t)).collect();
    if !missing.is_empty() {
        return Err(crate::lang::tf(
            "필요한 태그가 없어요: {}\n\nAseprite 태그 이름을 Walk_Left, Walk_Right, Front_Idle, Fall_Down으로 맞춰 주세요.",
            &[&missing.join(", ")],
        ));
    }
    Ok(src_tags)
}

fn convert_frames(mut frames: Vec<Canvas>, durations: Vec<i64>, src_tags: BTreeMap<String, Vec<usize>>) -> Result<Converted, String> {
    let (w, h) = (frames[0].w, frames[0].h);
    if frames.iter().any(|c| c.w != w || c.h != h) {
        return Err(t("프레임 크기가 서로 달라요.").into());
    }

    for &i in src_tags.get("Jump").map(Vec::as_slice).unwrap_or(&[]) {
        if i >= frames.len() {
            continue;
        }
        let strong: Vec<bool> = (0..w * h).map(|p| frames[i].px[p * 4 + 3] >= 160).collect();
        for y in 0..h {
            for x in 0..w {
                let a = frames[i].alpha(x, y);
                if a == 0 || a >= 96 {
                    continue;
                }
                let mut near = false;
                'search: for dy in -2i64..=2 {
                    for dx in -2i64..=2 {
                        if dx.abs() + dy.abs() > 2 {
                            continue;
                        }
                        let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                        if nx >= 0 && nx < w as i64 && ny >= 0 && ny < h as i64 && strong[ny as usize * w + nx as usize] {
                            near = true;
                            break 'search;
                        }
                    }
                }
                if !near {
                    let o = (y * w + x) * 4;
                    frames[i].px[o..o + 4].copy_from_slice(&[0, 0, 0, 0]);
                }
            }
        }
    }

    let (mut min_x, mut max_x, mut min_y, mut max_y) = (w as i64, -1i64, h as i64, -1i64);
    for c in &frames {
        for y in 0..h {
            for x in 0..w {
                if c.alpha(x, y) > 0 {
                    min_x = min_x.min(x as i64);
                    max_x = max_x.max(x as i64);
                    min_y = min_y.min(y as i64);
                    max_y = max_y.max(y as i64);
                }
            }
        }
    }
    if max_x < 0 {
        return Err(t("그림이 비어 있어요.").into());
    }
    let mut walk_bottom = 0i64;
    for &i in src_tags["Walk_Left"].iter().chain(src_tags["Walk_Right"].iter()) {
        if i >= frames.len() {
            continue;
        }
        if let Some(y) = (0..h).rev().find(|&y| (0..w).any(|x| frames[i].alpha(x, y) > 0)) {
            walk_bottom = walk_bottom.max(y as i64);
        }
    }
    let cx = (min_x + max_x + 1) as f64 / 2.0;
    let half = (cx - (min_x - MARGIN) as f64).max((max_x + 1 + MARGIN) as f64 - cx);
    let x0 = round_half_away(cx - half);
    let x1 = round_half_away(cx + half);
    let y0 = min_y - MARGIN;
    let y1 = (max_y + 1).max(walk_bottom + 1 + PAD);
    let foot_pad = y1 - walk_bottom - 1;
    let (cw, ch) = ((x1 - x0) as usize, (y1 - y0) as usize);

    let fall = src_tags["Fall_Down"].clone();
    let at = |list: &[usize], k: usize, total: usize| list[(k * list.len() / total).min(list.len() - 1)];
    let mut dizzy_hold: Option<f64> = None;
    let mut plan: Vec<(&str, Vec<usize>, Option<i64>)> = vec![
        ("IdleFront", src_tags["Front_Idle"].clone(), None),
        ("MoveLeft", src_tags["Walk_Left"].clone(), None),
        ("MoveRight", src_tags["Walk_Right"].clone(), None),
    ];
    let same = |a: usize, b: usize| a < frames.len() && b < frames.len() && frames[a].px == frames[b].px;
    if fall.len() >= 48 {
        let k = |n: usize| at(&fall, n, 48);
        let start = k(10) - fall[0];
        let last = *fall.last().unwrap();
        let mut still = fall.len();
        while still > start + 1 && same(fall[still - 2], last) {
            still -= 1;
        }
        let crash: Vec<usize> = fall[start..still]
            .iter()
            .enumerate()
            .filter(|(o, &e)| *o == 0 || !same(e, fall[start + o - 1]))
            .map(|(_, &e)| e)
            .collect();
        plan.push(("Flail", vec![k(0), k(3)], Some(90)));
        plan.push(("Brace", vec![k(8)], Some(100)));
        plan.push(("Crash", crash, Some(45)));
        plan.push(("Dizzy", vec![last], Some(1000)));
        plan.push(("Recover", fall[start..still].iter().rev().copied().collect(), Some(30)));
    } else if let Some(hold) = (0..fall.len()).max_by_key(|&i| durations[fall[i]]).filter(|&i| durations[fall[i]] >= 500) {
        let bottoms: Vec<usize> = fall
            .iter()
            .map(|&f| (0..frames[f].h).rev().find(|&y| (0..frames[f].w).any(|x| frames[f].alpha(x, y) > 50)).unwrap_or(0))
            .collect();
        let ground = bottoms.iter().copied().max().unwrap_or(0);
        let land = (0..hold).find(|&i| bottoms[i] + 2 >= ground).unwrap_or(hold.saturating_sub(1));
        let air = &fall[..land.max(1)];
        let n = air.len();
        plan.push(("Flail", vec![air[0], air[n / 3], air[2 * n / 3], air[n / 3]], Some(90)));
        plan.push(("Brace", vec![fall[land.saturating_sub(1)]], Some(100)));
        plan.push(("Crash", if land < hold { fall[land..hold].to_vec() } else { vec![fall[hold]] }, Some(45)));
        plan.push(("Dizzy", vec![fall[hold]], Some(durations[fall[hold]])));
        dizzy_hold = Some(durations[fall[hold]] as f64 / 1000.0);
        plan.push(("Recover", if hold + 1 < fall.len() { fall[hold + 1..].to_vec() } else { vec![fall[hold]] }, None));
    } else {
        let landed_from = (8 * fall.len() / 24).min(fall.len() - 1);
        plan.push(("Flail", vec![at(&fall, 0, 24), at(&fall, 1, 24), at(&fall, 2, 24), at(&fall, 1, 24)], Some(90)));
        plan.push(("Brace", vec![at(&fall, 4, 24)], Some(100)));
        plan.push(("Crash", fall[(6 * fall.len() / 24).min(fall.len() - 1)..].to_vec(), Some(24)));
        plan.push(("Dizzy", vec![*fall.last().unwrap()], Some(1000)));
        plan.push(("Recover", fall[landed_from..].iter().rev().copied().collect(), Some(30)));
    }
    if let Some(p) = src_tags.get("Head_Pat") {
        plan.push(("Pat", p.clone(), Some(25)));
    }
    for side in ["Left", "Right"] {
        if let Some(b) = src_tags.get(&format!("Wall_Bump_{side}")) {
            plan.push((if side == "Left" { "WallBumpLeft" } else { "WallBumpRight" }, b.clone(), None));
        }
    }
    for side in ["Left", "Right"] {
        if let Some(t) = src_tags.get(&format!("Thrown_Wall_{side}")) {
            let n = (t.len() * 3 / 4).max(1);
            plan.push((if side == "Left" { "WallHitLeft" } else { "WallHitRight" }, t[..n].to_vec(), Some(22)));
        }
    }
    for side in ["Left", "Right"] {
        if let Some(t) = src_tags.get(&format!("Thrown_Wall_{side}")) {
            plan.push((if side == "Left" { "WallDropLeft" } else { "WallDropRight" }, vec![*t.last().unwrap()], Some(1000)));
        }
    }
    for (tag, src) in [
        ("ScruffLift", "Scruff_Lift"),
        ("ScruffHold", "Scruff_Hold"),
        ("SitDown", "Sit_Down"),
        ("SitIdle", "Sit_Idle"),
        ("SitUp", "Sit_Up"),
        ("HangGrab", "Window_Grab"),
        ("HangUnder", "Window_Hang"),
    ]
    .into_iter()
    .chain(crate::pet::special_actions().iter().flat_map(|a| a.import_tags.iter().copied()))
    {
        if let Some(f) = src_tags.get(src) {
            plan.push((tag, f.clone(), None));
        }
    }
    if let Some(j) = src_tags.get("Jump").filter(|j| j.len() >= 4) {
        let (a, b, c) = ((7 * j.len() / 24).max(1), (12 * j.len() / 24).max(2), (18 * j.len() / 24).max(3));
        plan.push(("JumpPrep", j[..a].to_vec(), None));
        plan.push(("JumpUp", j[a..b].to_vec(), None));
        plan.push(("JumpAir", j[b..c].to_vec(), None));
        plan.push(("JumpLand", j[c..].to_vec(), None));
    }

    let mut order: Vec<usize> = Vec::new();
    let mut tags = Map::new();
    for (tag, ids, ms) in plan {
        let ids: Vec<usize> = ids.into_iter().filter(|&i| i < frames.len()).collect();
        if ids.is_empty() {
            continue;
        }
        let avg = (ids.iter().map(|&i| durations[i]).sum::<i64>() as f64 / ids.len() as f64).round() as i64;
        tags.insert(
            tag.to_string(),
            json!({"from": order.len(), "to": order.len() + ids.len() - 1, "duration": ms.unwrap_or(avg.max(1))}),
        );
        order.extend(ids);
    }

    let mut strip = Canvas::new(cw * order.len(), ch);
    for (n, &i) in order.iter().enumerate() {
        for y in 0..ch {
            let sy = y0 + y as i64;
            if sy < 0 || sy >= h as i64 {
                continue;
            }
            for x in 0..cw {
                let sx = x0 + x as i64;
                if sx < 0 || sx >= w as i64 {
                    continue;
                }
                let a = (sy as usize * w + sx as usize) * 4;
                let b = (y * strip.w + n * cw + x) * 4;
                strip.px[b..b + 4].copy_from_slice(&frames[i].px[a..a + 4]);
            }
        }
    }
    let cell_alpha = |n: usize, x: usize, y: usize| strip.alpha(n * cw + x, y);

    let tag_range = |t: &str| -> Option<(usize, usize, i64)> {
        tags.get(t).map(|v| (v["from"].as_u64().unwrap() as usize, v["to"].as_u64().unwrap() as usize, v["duration"].as_i64().unwrap()))
    };
    let mut gaps: Vec<f64> = Vec::new();
    for t in ["MoveLeft", "MoveRight"] {
        let Some((from, to, _)) = tag_range(t) else { continue };
        for n in from..=to {
            let top = (ch as i64 - foot_pad - 6).max(0) as usize;
            let bottom = (ch as i64 - foot_pad).max(0) as usize;
            let mut seen = vec![false; cw * ch];
            let mut centers: Vec<f64> = Vec::new();
            for y in top..bottom {
                for x in 0..cw {
                    if cell_alpha(n, x, y) <= 100 || seen[y * cw + x] {
                        continue;
                    }
                    let mut stack = vec![(x, y)];
                    let mut xs: Vec<usize> = Vec::new();
                    seen[y * cw + x] = true;
                    while let Some((px, py)) = stack.pop() {
                        xs.push(px);
                        let neighbors = [(px as i64 - 1, py as i64), (px as i64 + 1, py as i64), (px as i64, py as i64 - 1), (px as i64, py as i64 + 1)];
                        for (nx, ny) in neighbors {
                            if nx < 0 || nx >= cw as i64 || ny < top as i64 || ny >= bottom as i64 {
                                continue;
                            }
                            let (nx, ny) = (nx as usize, ny as usize);
                            if cell_alpha(n, nx, ny) > 100 && !seen[ny * cw + nx] {
                                seen[ny * cw + nx] = true;
                                stack.push((nx, ny));
                            }
                        }
                    }
                    if xs.len() > 15 {
                        centers.push(xs.iter().sum::<usize>() as f64 / xs.len() as f64);
                    }
                }
            }
            if centers.len() >= 2 {
                let hi = centers.iter().copied().fold(f64::MIN, f64::max);
                let lo = centers.iter().copied().fold(f64::MAX, f64::min);
                gaps.push(hi - lo);
            }
        }
    }
    let mut walk_speed = 80.0;
    if let (false, Some((from, to, dur))) = (gaps.is_empty(), tag_range("MoveRight")) {
        gaps.sort_by(f64::total_cmp);
        let median = (gaps[(gaps.len() - 1) / 2] + gaps[gaps.len() / 2]) / 2.0;
        walk_speed = median / ((to - from + 1) as f64 / 2.0 * dur as f64 / 1000.0);
    }

    let idle = tag_range("IdleFront").unwrap().0;
    let rows: Vec<usize> = (0..ch).filter(|&y| (0..cw).any(|x| cell_alpha(idle, x, y) > 100)).collect();
    let stand_height = (rows.last().copied().unwrap_or(ch - 1) as i64 - rows.first().copied().unwrap_or(0) as i64 + 1).max(1);

    let mut info = json!({
        "cellWidth": cw, "cellHeight": ch, "frameCount": order.len(), "standHeight": stand_height,
        "footPad": foot_pad, "walkSpeed": walk_speed, "tags": tags, "importVersion": VERSION,
    });
    if let Some(h) = dizzy_hold {
        info["dizzyHold"] = json!(h);
    }
    Ok(Converted {
        png: encode_png(&strip)?,
        json: serde_json::to_vec_pretty(&info).map_err(|e| e.to_string())?,
    })
}

fn round_half_away(v: f64) -> i64 {
    v.round() as i64
}

fn decode_png(bytes: &[u8]) -> Result<Canvas, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (w, h) = (reader.info().width as usize, reader.info().height as usize);
    drop(reader);
    let mut c = Canvas::new(w, h);
    crate::sprite::for_each_row(bytes, |y, row| {
        if y < h {
            c.px[y * w * 4..(y + 1) * w * 4].copy_from_slice(&row[..w * 4]);
        }
        Ok(())
    })?;
    Ok(c)
}

fn encode_png(c: &Canvas) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, c.w as u32, c.h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Default);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&c.px).map_err(|_| t("그림을 저장하지 못했어요.").to_string())?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_same_as_mac(src: &Path, mac_json: &Path) {
        let out = convert_aseprite(&std::fs::read(src).unwrap()).unwrap();
        let ours: Value = serde_json::from_slice(&out.json).unwrap();
        let theirs: Value = serde_json::from_slice(&std::fs::read(mac_json).unwrap()).unwrap();
        let name = src.display();
        for key in ["cellWidth", "cellHeight", "frameCount", "standHeight", "footPad", "importVersion", "dizzyHold"] {
            assert_eq!(ours[key], theirs[key], "{name} {key}");
        }
        assert!((ours["walkSpeed"].as_f64().unwrap() - theirs["walkSpeed"].as_f64().unwrap()).abs() < 1e-6, "{name}");
        assert_eq!(ours["tags"], theirs["tags"], "{name}");

        let aseprite = "/Applications/Aseprite.app/Contents/MacOS/aseprite";
        if !Path::new(aseprite).exists() {
            return;
        }
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("petquest-test-{}-{n}-{}", std::process::id(), src.file_stem().unwrap().to_string_lossy()));
        std::fs::create_dir_all(&dir).unwrap();
        let (png_path, json_path) = (dir.join("sheet.png"), dir.join("sheet.json"));
        let ok = std::process::Command::new(aseprite)
            .args(["-b", src.to_str().unwrap(), "--list-tags", "--sheet", png_path.to_str().unwrap(), "--data", json_path.to_str().unwrap(), "--format", "json-array", "--sheet-type", "rows"])
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok);
        let cli = convert(&std::fs::read(&png_path).unwrap(), &std::fs::read(&json_path).unwrap()).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(cli.json, out.json, "{name}");
        let (a, b) = (decode_png(&out.png).unwrap(), decode_png(&cli.png).unwrap());
        assert_eq!((a.w, a.h), (b.w, b.h), "{name}");
        let differ = a.px.chunks(4).zip(b.px.chunks(4)).filter(|(p, q)| !(p[3] == 0 && q[3] == 0) && p != q).count();
        assert_eq!(differ, 0, "{name}: 다른 픽셀 {differ}개");
    }

    #[test]
    fn reads_aseprite_like_mac() {
        let dir = Path::new("tests/fixtures");
        check_same_as_mac(&dir.join("main.aseprite"), &dir.join("main.json"));
    }

    #[test]
    fn reads_all_mac_characters() {
        let dirs = ["../PetQuest-Mak/characters", "../PetQuest-Mak/DLC/characters"];
        for e in dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten() {
            let src = e.path();
            if src.extension().and_then(|x| x.to_str()) == Some("aseprite") && src.with_extension("json").exists() {
                let mac = std::fs::read_to_string(src.with_extension("json")).unwrap_or_default();
                if !cfg!(cat_actions) && (mac.contains("\"RollLeft\"") || mac.contains("\"HissLeft\"")) {
                    continue;
                }
                check_same_as_mac(&src, &src.with_extension("json"));
            }
        }
    }

    #[test]
    fn reports_missing_tags() {
        let sheet = json!({"frames": [{"frame": {"x":0,"y":0,"w":1,"h":1}, "sourceSize": {"w":1,"h":1}, "duration": 100}], "meta": {"frameTags": []}});
        let err = convert(&[], &serde_json::to_vec(&sheet).unwrap()).err().unwrap();
        assert!(err.contains("Walk_Left"));
    }
}
