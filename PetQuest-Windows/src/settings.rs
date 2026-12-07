
use std::io::Write;
use std::path::PathBuf;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};
use windows::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_SETFOREGROUND, MB_YESNO};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("PetQuest");
const OLD_RUN_VALUE: PCWSTR = w!("Pimu");

fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("PetQuest")
}

pub fn characters_folder() -> PathBuf {
    let docs = documents_folder();
    let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) else {
        return docs;
    };
    let beside = exe_dir.join("characters");
    if beside.is_dir() {
        return beside;
    }
    if exe_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("dist")) {
        if let Some(up) = exe_dir.parent().map(|p| p.join("characters")).filter(|p| p.is_dir()) {
            return up;
        }
    }
    if std::fs::create_dir_all(&beside).is_err() {
        return docs;
    }
    let old_pimu = docs.parent().and_then(|p| p.parent()).map(|d| d.join("Pimu").join("characters"));
    for dir in [Some(docs), old_pimu].into_iter().flatten() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let to = beside.join(e.file_name());
            if e.path().is_file() && !to.exists() {
                let _ = std::fs::copy(e.path(), to);
            }
        }
    }
    beside
}

pub fn dlc_folder() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let up = exe_dir.file_name().filter(|n| n.eq_ignore_ascii_case("dist")).and_then(|_| exe_dir.parent()).map(|p| p.join("DLC"));
    [Some(exe_dir.join("DLC")), up].into_iter().flatten().find(|d| d.is_dir())
}

fn documents_folder() -> PathBuf {
    let docs = unsafe {
        match SHGetKnownFolderPath(&FOLDERID_Documents, KNOWN_FOLDER_FLAG(0), None) {
            Ok(p) => {
                let s = p.to_string().ok();
                CoTaskMemFree(Some(p.0 as *const _));
                s.map(PathBuf::from)
            }
            Err(_) => None,
        }
    };
    let docs = docs.or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Documents"))).unwrap_or_else(data_dir);
    docs.join("PetQuest").join("characters")
}

/// Saved menu language; English until the user picks one.
pub fn load_language() -> usize {
    std::fs::read_to_string(data_dir().join("language.txt")).map_or(1, |code| crate::lang::from_code(code.trim()))
}

pub fn save_language(lang: usize) {
    let _ = std::fs::create_dir_all(data_dir());
    let _ = std::fs::write(data_dir().join("language.txt"), crate::lang::code(lang));
}

pub fn log(msg: &str) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("log.txt")) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

pub fn install_panic_log() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log(&format!("오류: {info}"));
        default(info);
    }));
}

pub fn message_box(title: &str, text: &str) {
    unsafe {
        MessageBoxW(HWND::default(), &HSTRING::from(text), &HSTRING::from(title), MB_ICONINFORMATION | MB_SETFOREGROUND);
    }
}

pub fn confirm(title: &str, text: &str) -> bool {
    unsafe { MessageBoxW(HWND::default(), &HSTRING::from(text), &HSTRING::from(title), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES }
}

fn open_run_key(access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Option<HKEY> {
    let mut key = HKEY::default();
    let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, 0, access, &mut key) };
    (r == ERROR_SUCCESS).then_some(key)
}

pub fn autostart_enabled() -> bool {
    let Some(key) = open_run_key(KEY_QUERY_VALUE) else { return false };
    let r = unsafe { RegQueryValueExW(key, RUN_VALUE, None, None, None, None) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    r == ERROR_SUCCESS
}

pub fn set_autostart(on: bool) -> bool {
    let Some(key) = open_run_key(KEY_SET_VALUE) else { return false };
    let ok = unsafe {
        let _ = RegDeleteValueW(key, OLD_RUN_VALUE);
        if on {
            let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
            let value: Vec<u16> = format!("\"{exe}\"").encode_utf16().chain(Some(0)).collect();
            let bytes = std::slice::from_raw_parts(value.as_ptr() as *const u8, value.len() * 2);
            RegSetValueExW(key, RUN_VALUE, 0, REG_SZ, Some(bytes)) == ERROR_SUCCESS
        } else {
            let r = RegDeleteValueW(key, RUN_VALUE);
            r == ERROR_SUCCESS || !autostart_enabled()
        }
    };
    unsafe {
        let _ = RegCloseKey(key);
    }
    ok
}
