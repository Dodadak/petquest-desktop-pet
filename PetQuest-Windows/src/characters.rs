
use crate::lang::t;
use crate::importer;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const SOURCE_EXTENSIONS: [&str; 2] = ["aseprite", "ase"];

pub fn saved_names(folder: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            let is_json = p.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("json"));
            let stem = p.file_stem()?.to_str()?.to_string();
            (is_json && folder.join(format!("{stem}.png")).exists()).then_some(stem)
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

pub fn remove(folder: &Path, name: &str, with_source: bool) {
    let mut exts = vec!["png", "json"];
    if with_source {
        exts.extend(SOURCE_EXTENSIONS);
    }
    for ext in exts {
        let _ = std::fs::remove_file(folder.join(format!("{name}.{ext}")));
    }
}

fn modified(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn converted_version(json: &Path) -> u32 {
    std::fs::read(json)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v["importVersion"].as_u64())
        .unwrap_or(1) as u32
}

pub fn pending_sources(folder: &Path) -> Vec<(String, PathBuf, SystemTime)> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_str()?.to_lowercase();
            if !SOURCE_EXTENSIONS.contains(&ext.as_str()) {
                return None;
            }
            let m = modified(&p)?;
            let name = p.file_stem()?.to_str()?.to_string();
            let json = folder.join(format!("{name}.json"));
            let png = folder.join(format!("{name}.png"));
            let up_to_date = modified(&json).is_some_and(|done| done >= m) && converted_version(&json) >= importer::VERSION && png.exists();
            (!up_to_date).then_some((name, p, m))
        })
        .collect()
}

pub fn unique_name(base: &str, taken: &[String]) -> String {
    let mut base: String = base.chars().filter(|c| !"/\\:*?\"<>|".contains(*c)).collect::<String>().trim().to_string();
    while base.starts_with('.') {
        base.remove(0);
    }
    if base.is_empty() {
        base = t("캐릭터").into();
    }
    let mut name = base.clone();
    let mut n = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
        name = format!("{base} {n}");
        n += 1;
    }
    name
}

pub fn import_file(src: &Path, folder: &Path, name: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", t("캐릭터 폴더를 만들지 못했어요")))?;
    let ext = src.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    let (png_out, json_out) = (folder.join(format!("{name}.png")), folder.join(format!("{name}.json")));

    let converted = if ext == "json" || ext == "png" {
        let json_path = src.with_extension("json");
        let json = std::fs::read(&json_path).map_err(|_| t("JSON 파일을 읽지 못했어요.").to_string())?;
        if importer::is_app_format(&json) {
            let png = std::fs::read(src.with_extension("png")).map_err(|_| t("같은 이름의 PNG 파일이 없어요.").to_string())?;
            crate::sprite::Sprite::load(&json, &png)?;
            importer::Converted { png, json }
        } else {
            let image = importer::sheet_image_path(&json_path)?;
            let png = std::fs::read(&image).map_err(|_| t("시트 그림(PNG)을 찾지 못했어요. JSON과 같은 폴더에 두어 주세요.").to_string())?;
            importer::convert(&png, &json)?
        }
    } else if SOURCE_EXTENSIONS.contains(&ext.as_str()) {
        let bytes = std::fs::read(src).map_err(|_| t("Aseprite 파일을 읽지 못했어요.").to_string())?;
        importer::convert_aseprite(&bytes)?
    } else {
        return Err(t("Aseprite 파일(.aseprite)이나 시트 JSON(.json)을 골라 주세요.").into());
    };

    std::fs::write(&png_out, &converted.png).map_err(|_| t("그림을 저장하지 못했어요.").to_string())?;
    std::fs::write(&json_out, &converted.json).map_err(|_| t("그림을 저장하지 못했어요.").to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_names() {
        let taken = vec!["main".to_string(), "fox".to_string(), "fox 2".to_string()];
        assert_eq!(unique_name("dog", &taken), "dog");
        assert_eq!(unique_name("Fox", &taken), "Fox 3");
        assert_eq!(unique_name("..a/b", &taken), "ab");
        assert_eq!(unique_name("  ", &taken), "캐릭터");
    }

    #[test]
    fn copies_app_format_character() {
        let dir = std::env::temp_dir().join(format!("petquest-chars-{}", std::process::id()));
        let src_dir = dir.join("src");
        let folder = dir.join("characters");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::copy("assets/main.json", src_dir.join("hero.json")).unwrap();
        std::fs::copy("assets/main.png", src_dir.join("hero.png")).unwrap();
        import_file(&src_dir.join("hero.json"), &folder, "hero").unwrap();
        assert_eq!(saved_names(&folder), vec!["hero".to_string()]);
        remove(&folder, "hero", true);
        assert!(saved_names(&folder).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn imports_aseprite_without_app() {
        let dir = std::env::temp_dir().join(format!("petquest-ase-{}", std::process::id()));
        import_file(Path::new("tests/fixtures/main.aseprite"), &dir, "main").unwrap();
        assert_eq!(saved_names(&dir), vec!["main".to_string()]);
        std::fs::remove_dir_all(&dir).ok();
        assert!(import_file(Path::new("tests/fixtures/none.aseprite"), &dir, "x").is_err());
    }
}
