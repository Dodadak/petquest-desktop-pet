#![cfg_attr(windows, windows_subsystem = "windows")]

mod aseprite;
mod characters;
mod convert;
mod dlc;
mod geom;
mod importer;
mod lang;
mod pet;
mod sprite;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod convert_win;
#[cfg(windows)]
mod menu;
#[cfg(windows)]
mod ring;
#[cfg(windows)]
mod pet_window;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod window_scan;

#[cfg(windows)]
fn main() {
    settings::install_panic_log();
    if let Err(e) = app::run() {
        settings::log(&format!("시작하지 못함: {e}"));
        settings::message_box("PetQuest", &format!("{}\n\n{e}", lang::t("PetQuest를 시작하지 못했어요.")));
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("PetQuest 윈도우 버전은 윈도우에서만 실행돼요. (맥에서는 cargo test로 행동·변환 테스트만 돌릴 수 있어요)");
}
