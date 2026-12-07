
use crate::lang::t;
use crate::characters;

#[cfg(cat_interactions)]
#[path = "../DLC/cat_interactions.rs"]
mod cat_interactions;
#[cfg(cat_ball)]
#[path = "../DLC/cat_ball.rs"]
mod cat_ball;
use crate::geom::{Ledge, Monitor, Pt};
use crate::menu::{self, Action, MenuInfo};
use crate::pet::{Env, Pet};
use crate::pet_window::{self, PetWindow};
use crate::render::Renderer;
use crate::ring::{self, DropEvent, Overlay, Ring};
use crate::convert::Target;
use crate::settings;
use crate::sprite::Sprite;
use crate::tray::{self, Tray, WM_TRAY};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Instant, SystemTime};
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW};
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

const MAIN_CLASS: PCWSTR = w!("PetQuestMain");
const TIMER_TICK: usize = 1;
const TIMER_SYNC: usize = 2;
const TIMER_TOP: usize = 3;
const WM_IMPORT_DONE: u32 = WM_APP + 2;
const WM_CONVERT_DONE: u32 = WM_APP + 3;

static MAIN_PNG: &[u8] = include_bytes!("../assets/main.png");
static MAIN_JSON: &[u8] = include_bytes!("../assets/main.json");
const BUILTINS: [(&str, &str); 1] = [("main", "main")];

struct Host {
    id: u64,
    pet: Pet,
    win: PetWindow,
}

struct ConvertDone {
    pet: u64,
    results: Vec<Result<PathBuf, String>>,
}

struct Note {
    overlay: Overlay,
    text: String,
    until: f64,
}

struct ImportDone {
    name: String,
    error: Option<String>,
    from_folder: bool,
    modified: Option<SystemTime>,
}

#[derive(Default)]
struct Perf {
    since: f64,
    scan: f64,
    think: f64,
    draw: f64,
    ticks: u32,
    full_scans: u32,
}

impl Perf {
    fn report(&mut self, t: f64, pets: usize, watching: bool) {
        if self.since == 0.0 {
            self.since = t;
        }
        let span = t - self.since;
        if span < 60.0 {
            return;
        }
        let ms = |s: f64| s * 1000.0 / span;
        settings::log(&format!(
            "성능(1초당): 주변 확인 {:.2}ms, 행동 계산 {:.2}ms, 그리기 {:.2}ms | 틱 {:.0}번, 창 전체 조사 {:.1}번 | 캐릭터 {pets}, 창 알림 {}",
            ms(self.scan), ms(self.think), ms(self.draw), self.ticks as f64 / span, self.full_scans as f64 / span, if watching { "켜짐" } else { "꺼짐" }
        ));
        *self = Perf { since: t, ..Default::default() };
    }
}

struct App {
    main: HWND,
    tray: Tray,
    renderer: Renderer,
    pets: Vec<Host>,
    next_id: u64,
    sprites: HashMap<String, Arc<Sprite>>,
    monitors: Vec<Monitor>,
    windows: Vec<Ledge>,
    last_scan: f64,
    last_monitors: f64,
    watching: bool,
    rescan_pending: bool,
    perf: Perf,
    input: crate::window_scan::InputWatch,
    last_tick: f64,
    folder: PathBuf,
    dlc: Option<PathBuf>,
    dlc_files: crate::dlc::DlcFiles,
    titles: HashMap<String, String>,
    #[cfg(cat_interactions)]
    interactions: cat_interactions::Director,
    #[cfg(cat_ball)]
    ball: cat_ball::Toy,
    importing: bool,
    syncing: HashSet<String>,
    failed: HashMap<String, SystemTime>,
    draw_error_logged: bool,
    ring_win: Option<Overlay>,
    ring: Option<Ring>,
    ring_files: Vec<PathBuf>,
    notes: HashMap<u64, Note>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}
static DONE: Mutex<Vec<ImportDone>> = Mutex::new(Vec::new());
static CONVERTED: Mutex<Vec<ConvertDone>> = Mutex::new(Vec::new());
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn seed() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) ^ (now().to_bits())
}

pub fn run() -> Result<(), String> {
    crate::lang::set(settings::load_language());
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _mutex = CreateMutexW(None, true, w!("Local\\PetQuestDesktopPet")).map_err(|e| e.to_string())?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }

        let instance = GetModuleHandleW(None).map_err(|e| e.to_string())?;
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let icon = tray::app_icon(32);
        let classes: [(PCWSTR, WNDPROC); 2] = [(MAIN_CLASS, Some(main_proc)), (pet_window::CLASS, Some(pet_proc))];
        for (class, proc_) in classes {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: proc_,
                hInstance: instance.into(),
                lpszClassName: class,
                hCursor: cursor,
                hIcon: icon,
                ..Default::default()
            };
            RegisterClassExW(&wc);
        }
        let main = CreateWindowExW(WINDOW_EX_STYLE::default(), MAIN_CLASS, w!("PetQuest"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, instance, None)
            .map_err(|e| e.to_string())?;
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);

        let renderer = Renderer::new().map_err(|e| format!("{}: {e}", t("Direct2D를 시작하지 못했어요")))?;
        let main_sprite = Arc::new(Sprite::load(MAIN_JSON, MAIN_PNG)?);
        let folder = settings::characters_folder();
        let _ = std::fs::create_dir_all(&folder);

        let mut app = App {
            dlc: settings::dlc_folder(),
            dlc_files: crate::dlc::DlcFiles::load(settings::dlc_folder()),
            titles: HashMap::new(),
            #[cfg(cat_interactions)]
            interactions: Default::default(),
            #[cfg(cat_ball)]
            ball: Default::default(),
            main,
            tray: Tray::new(main),
            renderer,
            pets: Vec::new(),
            next_id: 1,
            sprites: HashMap::from([("main".to_string(), main_sprite)]),
            monitors: Vec::new(),
            windows: Vec::new(),
            last_scan: -1.0,
            last_monitors: -1.0,
            watching: crate::window_scan::watch_windows(),
            rescan_pending: false,
            perf: Perf::default(),
            input: Default::default(),
            last_tick: now(),
            folder,
            importing: false,
            syncing: HashSet::new(),
            failed: HashMap::new(),
            draw_error_logged: false,
            ring_win: None,
            ring: None,
            ring_files: Vec::new(),
            notes: HashMap::new(),
        };
        if let Err(e) = windows::Win32::System::Ole::OleInitialize(None) {
            settings::log(&format!("OLE를 시작하지 못함: {e}"));
        }
        ring::register_class();
        app.ring_win = Overlay::new().ok();
        if let Some(w) = &app.ring_win {
            ring::accept_drops(w.hwnd, ring::RingDrop.into());
        }
        app.titles = app.dlc_files.data("characters/names.json").and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default();
        app.refresh_env(true);
        app.remove_old_dlc_copies();
        app.spawn("main", None);
        APP.with(|a| *a.borrow_mut() = Some(app));

        SetTimer(main, TIMER_TICK, 15, None);
        SetTimer(main, TIMER_SYNC, 3000, None);
        SetTimer(main, TIMER_TOP, 2000, None);
        with_app(|a| a.sync_folder());

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|a| a.borrow_mut().take());
    }
    Ok(())
}

impl App {
    fn char_folders(&self) -> Vec<PathBuf> {
        let mut v = vec![self.folder.clone()];
        v.extend(self.dlc.as_ref().map(|d| d.join("characters")));
        v
    }

    fn location(&self, name: &str) -> PathBuf {
        self.char_folders().into_iter().find(|f| f.join(format!("{name}.json")).exists()).unwrap_or_else(|| self.folder.clone())
    }

    fn env(&self, mouse: Pt) -> Env<'_> {
        Env { monitors: &self.monitors, windows: &self.windows, mouse, typing: self.input.typing, field: self.input.field }
    }

    fn refresh_env(&mut self, force: bool) {
        let t = now();
        if force || t - self.last_monitors > 2.0 {
            let m = crate::window_scan::scan_monitors();
            if !m.is_empty() {
                self.monitors = m;
            }
            self.last_monitors = t;
        }
        if self.watching {
            let c = crate::window_scan::take_window_changes();
            self.rescan_pending |= c.rescan;
            if !c.gone.is_empty() {
                self.windows.retain(|l| !c.gone.contains(&l.id));
            }
            let mut moved = c.moved;
            moved.sort_unstable();
            moved.dedup();
            for id in moved {
                match (self.windows.iter().position(|l| l.id == id), crate::window_scan::ledge(id)) {
                    (Some(i), Some(l)) => self.windows[i] = l,
                    (Some(i), None) => {
                        self.windows.remove(i);
                    }
                    (None, Some(_)) => self.rescan_pending = true,
                    (None, None) => {}
                }
            }
        }
        let due = if self.watching { (self.rescan_pending && t - self.last_scan > 0.12) || t - self.last_scan > 2.0 } else { t - self.last_scan > 0.12 };
        if force || due {
            self.windows = crate::window_scan::scan_windows();
            self.last_scan = t;
            self.rescan_pending = false;
            self.perf.full_scans += 1;
        }
    }

    fn pet_mut(&mut self, id: u64) -> Option<&mut Host> {
        self.pets.iter_mut().find(|h| h.id == id)
    }

    fn title(&self, id: &str) -> String {
        self.titles.get(id).cloned().unwrap_or_else(|| id.to_string())
    }

    fn characters(&self) -> Vec<(String, String)> {
        let mut list: Vec<(String, String)> = BUILTINS.iter().map(|(i, t)| (i.to_string(), t.to_string())).collect();
        for n in self.char_folders().iter().flat_map(|f| characters::saved_names(f)).chain(self.packed_names()) {
            if !BUILTINS.iter().any(|(i, t)| n.eq_ignore_ascii_case(i) || n.eq_ignore_ascii_case(t)) && !list.iter().any(|(i, _)| *i == n) {
                list.push((n.clone(), self.title(&n)));
            }
        }
        list
    }

    fn packed_names(&self) -> Vec<String> {
        let names = self.dlc_files.packed_names("characters");
        names.iter().filter_map(|f| f.strip_suffix(".json")).filter(|n| names.contains(&format!("{n}.png"))).map(str::to_string).collect()
    }

    fn remove_old_dlc_copies(&self) {
        let dlc_folder = self.dlc.as_ref().map(|d| characters::saved_names(&d.join("characters"))).unwrap_or_default();
        for n in self.packed_names().into_iter().chain(dlc_folder) {
            if self.folder.join(format!("{n}.json")).exists() || characters::pending_sources(&self.folder).iter().any(|(s, _, _)| *s == n) {
                characters::remove(&self.folder, &n, true);
                settings::log(&format!("내 캐릭터 폴더의 예전 DLC 캐릭터 '{n}' 지움"));
            }
        }
    }

    fn sprite(&mut self, id: &str) -> Option<Arc<Sprite>> {
        if let Some(s) = self.sprites.get(id) {
            return Some(s.clone());
        }
        let dir = self.location(id);
        let read = |ext: &str| std::fs::read(dir.join(format!("{id}.{ext}"))).ok().or_else(|| self.dlc_files.data(&format!("characters/{id}.{ext}")));
        let (json, png) = (read("json")?, read("png")?);
        match Sprite::load(&json, &png) {
            Ok(s) => {
                let s = Arc::new(s);
                self.sprites.insert(id.to_string(), s.clone());
                Some(s)
            }
            Err(e) => {
                settings::log(&format!("'{id}' 캐릭터를 읽지 못함: {e}"));
                self.tray.notify(t("캐릭터를 읽지 못했어요"), &format!("'{id}': {e}"));
                None
            }
        }
    }

    fn spawn(&mut self, character: &str, feet_at: Option<Pt>) -> Option<usize> {
        let sprite = self.sprite(character)?;
        let id = self.next_id;
        self.next_id += 1;
        let win = match PetWindow::new(id) {
            Ok(w) => w,
            Err(e) => {
                settings::log(&format!("캐릭터 창을 만들지 못함: {e}"));
                return None;
            }
        };
        let pet = Pet::new(character, sprite, &self.env(pet_window::cursor()), feet_at, seed());
        ring::accept_drops(win.hwnd, ring::PetDrop(id).into());
        self.pets.push(Host { id, pet, win });
        Some(self.pets.len() - 1)
    }

    fn tick(&mut self) {
        let t = now();
        let dt = (t - self.last_tick).clamp(0.0, 0.1);
        self.last_tick = t;
        let clock = std::time::Instant::now();
        self.refresh_env(false);
        let mouse = pet_window::cursor();
        self.input.update(t, mouse);
        self.perf.scan += clock.elapsed().as_secs_f64();
        let env = Env { monitors: &self.monitors, windows: &self.windows, mouse, typing: self.input.typing, field: self.input.field };
        for h in self.pets.iter_mut() {
            if h.pet.paused {
                continue;
            }
            let clock = std::time::Instant::now();
            h.pet.tick(dt, &env);
            self.perf.think += clock.elapsed().as_secs_f64();
            let clock = std::time::Instant::now();
            let drawn = h.win.update(&h.pet, &mut self.renderer);
            self.perf.draw += clock.elapsed().as_secs_f64();
            if let Err(e) = drawn {
                if !self.draw_error_logged {
                    settings::log(&format!("그리기 오류: {e}"));
                    self.draw_error_logged = true;
                }
            }
            let over = h.pet.fade.is_none() && h.pet.ghost == 1.0 && h.pet.is_over_character(Pt::new(mouse.x - h.pet.pos.x, mouse.y - h.pet.pos.y));
            h.win.set_click_through(!(over || h.pet.dragging));
        }
        self.pets.retain(|h| !h.pet.faded_out());
        self.update_notes(t);
        if self.ring.is_some() && unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x01) } as u16 & 0x8000 == 0 {
            self.close_ring();
        }
        #[cfg(cat_interactions)]
        {
            let mut d = std::mem::take(&mut self.interactions);
            d.tick(self, t);
            self.interactions = d;
        }
        #[cfg(cat_ball)]
        {
            let mut d = std::mem::take(&mut self.ball);
            d.tick(self, t);
            self.ball = d;
        }
        self.perf.ticks += 1;
        self.perf.report(t, self.pets.len(), self.watching);
    }

    fn extra_items(&self, target: Option<u64>) -> Vec<Vec<&'static str>> {
        #[allow(unused_mut)]
        let mut groups = Vec::new();
        #[cfg(cat_interactions)]
        groups.push(self.interactions.menu_items(self, target));
        #[cfg(cat_ball)]
        groups.push(self.ball.menu_items(self, target));
        let _ = target;
        groups
    }

    fn keep_on_top(&self) {
        for h in &self.pets {
            h.win.keep_on_top();
        }
        if self.ring.is_some() {
            if let Some(w) = &self.ring_win {
                unsafe {
                    let _ = SetWindowPos(w.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
                }
            }
        }
    }

    fn mouse_up(&mut self, id: u64) {
        self.refresh_env(true);
        let env = Env { monitors: &self.monitors, windows: &self.windows, mouse: pet_window::cursor(), typing: self.input.typing, field: self.input.field };
        if let Some(h) = self.pets.iter_mut().find(|h| h.id == id) {
            h.pet.mouse_up(&env);
        }
    }

    fn target_indices(&self, target: Option<u64>) -> Vec<usize> {
        match target {
            Some(id) => self.pets.iter().position(|h| h.id == id).into_iter().collect(),
            None => (0..self.pets.len()).filter(|&i| self.pets[i].pet.fade.is_none()).collect(),
        }
    }

    fn menu_info(&self, target: Option<u64>) -> MenuInfo {
        let group: Vec<&Pet> = self.target_indices(target).into_iter().map(|i| &self.pets[i].pet).collect();
        let mut saved: Vec<String> = self.char_folders().iter().flat_map(|f| characters::saved_names(f)).collect();
        saved.sort_by_key(|n| n.to_lowercase());
        saved.dedup();
        let saved: Vec<(String, String)> = saved.into_iter().map(|n| (self.title(&n), n)).collect();
        MenuInfo {
            for_pet: target.is_some(),
            any_sleep: group.iter().any(|p| p.has("LieDown")),
            any_sit: group.iter().any(|p| p.has("SitDown")),
            all_seated: !group.is_empty() && group.iter().all(|p| p.is_seated()),
            any_climb: group.iter().any(|p| p.has("Hang")),
            any_hang_under: group.iter().any(|p| p.has("HangUnder")),
            specials: crate::pet::special_actions()
                .iter()
                .enumerate()
                .filter(|(_, a)| group.iter().any(|p| p.has(a.tag)))
                .map(|(n, a)| (n, a.title))
                .collect(),
            extras: self.extra_items(target).into_iter().flatten().collect(),
            pet_count: self.pets.iter().filter(|h| h.pet.fade.is_none()).count(),
            characters: self.characters(),
            current: group.iter().map(|p| p.character.clone()).collect(),
            saved,
            importing: self.importing,
            autostart: settings::autostart_enabled(),
            language: crate::lang::current(),
        }
    }

    fn act(&mut self, action: Action, target: Option<u64>) {
        self.refresh_env(true);
        let idx = self.target_indices(target);
        let mouse = pet_window::cursor();
        match action {
            Action::Jump => idx.iter().for_each(|&i| self.pets[i].pet.jump()),
            Action::Special(n) => {
                if let Some(a) = crate::pet::special_actions().get(n) {
                    idx.iter().for_each(|&i| self.pets[i].pet.start_special(a, mouse));
                }
            }
            Action::Sleep => idx.iter().for_each(|&i| self.pets[i].pet.lie_down()),
            Action::Sit => {
                let seated = idx.iter().all(|&i| self.pets[i].pet.is_seated());
                for &i in &idx {
                    let p = &mut self.pets[i].pet;
                    if seated {
                        if p.state_name() == crate::pet::State::Sitting {
                            p.stand_up();
                        }
                    } else {
                        p.sit(true);
                    }
                }
            }
            Action::Climb | Action::HangUnder => {
                let env = Env { monitors: &self.monitors, windows: &self.windows, mouse, typing: self.input.typing, field: self.input.field };
                for &i in &idx {
                    let p = &mut self.pets[i].pet;
                    let ok = if matches!(action, Action::Climb) { p.climb(&env) } else { p.hang_under_window(&env) };
                    if !ok {
                        p.squash_y = 0.9;
                    }
                }
            }
            Action::Change(id) => {
                for &i in &idx {
                    if self.pets[i].pet.character == id {
                        continue;
                    }
                    let old = &self.pets[i].pet;
                    let feet = Pt::new(old.center_x(), old.pos.y);
                    let Some(new_index) = self.spawn(&id, Some(feet)) else { break };
                    let new = self.pets.pop().unwrap();
                    debug_assert_eq!(new_index, self.pets.len());
                    let mut new = new;
                    new.pet.appear_from(&self.pets[i].pet);
                    self.pets[i] = new;
                }
            }
            Action::Add(id) => {
                self.spawn(&id, None);
            }
            Action::PutAwayThis => idx.iter().for_each(|&i| self.pets[i].pet.start_fade()),
            Action::PutAwayOthers => {
                let keep = target.or_else(|| self.pets.first().map(|h| h.id));
                self.pets.iter_mut().filter(|h| Some(h.id) != keep).for_each(|h| h.pet.start_fade());
            }
            Action::PutAwayFriends => self.pets.iter_mut().skip(1).for_each(|h| h.pet.start_fade()),
            Action::Language(lang) => {
                crate::lang::set(lang);
                settings::save_language(lang);
            }
            Action::ToggleAutostart => {
                let on = !settings::autostart_enabled();
                if !settings::set_autostart(on) {
                    self.tray.notify("PetQuest", t("자동 실행 설정을 바꾸지 못했어요."));
                }
            }
            Action::OpenFolder => unsafe {
                let _ = std::fs::create_dir_all(&self.folder);
                ShellExecuteW(None, w!("open"), &HSTRING::from(self.folder.as_os_str()), None, None, SW_SHOWNORMAL);
            },
            Action::Extra(n) => {
                let groups = self.extra_items(target);
                let mut n = n;
                let Some(which) = groups.iter().position(|g| if n < g.len() { true } else { n -= g.len(); false }) else { return };
                let mut _k = 0;
                #[cfg(cat_interactions)]
                {
                    if which == _k {
                        let mut d = std::mem::take(&mut self.interactions);
                        d.menu_selected(self, n);
                        self.interactions = d;
                    }
                    _k += 1;
                }
                #[cfg(cat_ball)]
                {
                    if which == _k {
                        let mut d = std::mem::take(&mut self.ball);
                        d.menu_selected(self, n, target);
                        self.ball = d;
                    }
                }
                let _ = (which, n);
            }
            Action::Import | Action::Remove(_) | Action::Quit => {}
        }
    }


    fn start_import(&mut self, src: PathBuf) {
        let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or(t("캐릭터")).to_string();
        let taken: Vec<String> = self.characters().into_iter().flat_map(|(i, t)| [i, t]).collect();
        let name = characters::unique_name(&stem, &taken);
        self.importing = true;
        self.tray.set_busy(true);
        self.convert_in_background(src, name, false, None);
    }

    fn sync_folder(&mut self) {
        for (name, src, modified) in self.char_folders().iter().flat_map(|f| characters::pending_sources(f)) {
            if self.syncing.contains(&name)
                || self.failed.get(&name) == Some(&modified)
                || BUILTINS.iter().any(|(i, t)| name.eq_ignore_ascii_case(i) || name.eq_ignore_ascii_case(t))
            {
                continue;
            }
            self.syncing.insert(name.clone());
            self.tray.set_busy(true);
            self.convert_in_background(src, name, true, Some(modified));
        }
    }

    fn convert_in_background(&self, src: PathBuf, name: String, from_folder: bool, modified: Option<SystemTime>) {
        let folder = match (from_folder, src.parent()) {
            (true, Some(dir)) => dir.to_path_buf(),
            _ => self.folder.clone(),
        };
        let main = self.main.0 as isize;
        std::thread::spawn(move || {
            let error = characters::import_file(&src, &folder, &name).err();
            if let Ok(mut q) = DONE.lock() {
                q.push(ImportDone { name, error, from_folder, modified });
            }
            unsafe {
                let _ = PostMessageW(HWND(main as *mut _), WM_IMPORT_DONE, WPARAM(0), LPARAM(0));
            }
        });
    }

    fn finish_import(&mut self, done: ImportDone) -> Option<(String, String)> {
        if done.from_folder {
            self.syncing.remove(&done.name);
            match (&done.error, done.modified) {
                (Some(_), Some(m)) => {
                    self.failed.insert(done.name.clone(), m);
                }
                _ => {
                    self.failed.remove(&done.name);
                }
            }
        } else {
            self.importing = false;
        }
        self.tray.set_busy(self.importing || !self.syncing.is_empty());
        if let Some(err) = done.error {
            if !done.from_folder {
                characters::remove(&self.location(&done.name), &done.name, false);
            }
            return Some((crate::lang::tf("'{}' 캐릭터를 가져오지 못했어요", &[&done.name]), err));
        }
        self.sprites.remove(&done.name);
        if self.sprite(&done.name).is_none() {
            return Some((crate::lang::tf("'{}' 캐릭터를 가져오지 못했어요", &[&done.name]), t("변환한 파일을 읽지 못했어요.").into()));
        }
        let old: Vec<usize> = (0..self.pets.len()).filter(|&i| self.pets[i].pet.character == done.name).collect();
        if old.is_empty() {
            self.spawn(&done.name, None);
        }
        for i in old {
            let feet = Pt::new(self.pets[i].pet.center_x(), self.pets[i].pet.pos.y);
            if self.spawn(&done.name, Some(feet)).is_some() {
                let mut new = self.pets.pop().unwrap();
                new.pet.facing = self.pets[i].pet.facing;
                self.pets[i] = new;
            }
        }
        None
    }

    fn dpi_scale(hwnd: HWND) -> f64 {
        (unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) } as f64 / 96.0).max(1.0)
    }

    fn show_note(&mut self, pet: u64, text: &str, seconds: f64) {
        let Some(h) = self.pets.iter().find(|h| h.id == pet) else { return };
        let k = Self::dpi_scale(h.win.hwnd);
        if !self.notes.contains_key(&pet) {
            let Ok(overlay) = Overlay::new() else { return };
            self.notes.insert(pet, Note { overlay, text: String::new(), until: 0.0 });
        }
        let note = self.notes.get_mut(&pet).unwrap();
        note.until = now() + seconds;
        if note.text != text {
            note.text = text.to_string();
            ring::draw_note(&mut note.overlay, text, k);
            note.overlay.at = (i32::MIN, i32::MIN);
        }
        self.update_notes(now());
    }

    fn update_notes(&mut self, t: f64) {
        let pets = &self.pets;
        self.notes.retain(|id, note| {
            let Some(h) = pets.iter().find(|h| h.id == *id) else { return false };
            if t > note.until {
                note.overlay.hide();
                return true;
            }
            let x = (h.pet.pos.x + h.pet.width / 2.0).round() as i32 - note.overlay.w / 2;
            let y = (-(h.pet.pos.y + h.pet.head_top())).round() as i32 - note.overlay.h - 6;
            if note.overlay.at == (i32::MIN, i32::MIN) {
                note.overlay.present(x, y);
            } else {
                note.overlay.move_to(x, y);
            }
            true
        });
    }

    fn open_ring(&mut self, pet: u64, files: Vec<PathBuf>) {
        if self.ring.is_some() {
            return;
        }
        let targets = crate::convert_win::options(&files[0]);
        if targets.is_empty() {
            self.show_note(pet, t("바꿀 수 없는 파일이에요"), 2.0);
            return;
        }
        let Some(h) = self.pets.iter_mut().find(|h| h.id == pet) else { return };
        let r = h.pet.sprite_rect();
        let center = ((h.pet.pos.x + r.x + r.w / 2.0).round() as i32, (-(h.pet.pos.y + r.y + r.h / 2.0)).round() as i32);
        let k = Self::dpi_scale(h.win.hwnd);
        h.pet.set_menu_open(true);
        let ring = Ring { pet, targets, selected: None, center, k };
        if let Some(w) = self.ring_win.as_mut() {
            ring.draw(w);
        }
        self.ring = Some(ring);
        self.ring_files = files;
    }

    fn close_ring(&mut self) {
        if let Some(r) = self.ring.take() {
            if let Some(h) = self.pets.iter_mut().find(|h| h.id == r.pet) {
                h.pet.set_menu_open(false);
            }
        }
        if let Some(w) = self.ring_win.as_mut() {
            w.hide();
        }
        self.ring_files.clear();
    }

    fn ring_hover(&mut self, x: i32, y: i32) -> bool {
        let (Some(ring), Some(w)) = (self.ring.as_mut(), self.ring_win.as_mut()) else { return false };
        let slot = ring.slot_at(x, y);
        if slot != ring.selected {
            ring.selected = slot;
            ring.draw(w);
        }
        slot.is_some()
    }

    fn ring_leave(&mut self) {
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        if self.ring.as_ref().is_some_and(|r| !r.contains(p.x, p.y)) {
            self.close_ring();
        }
    }

    fn ring_drop(&mut self, x: i32, y: i32, files: Vec<PathBuf>) -> bool {
        let chosen = self.ring.as_ref().and_then(|r| r.slot_at(x, y).map(|i| (r.pet, r.targets[i])));
        let files = if files.is_empty() { std::mem::take(&mut self.ring_files) } else { files };
        self.close_ring();
        let Some((pet, target)) = chosen else { return false };
        self.start_convert(pet, target, files);
        true
    }

    fn start_convert(&mut self, pet: u64, target: Target, files: Vec<PathBuf>) {
        let jobs: Vec<PathBuf> = files.into_iter().filter(|f| crate::convert_win::options(f).contains(&target)).collect();
        if jobs.is_empty() {
            return;
        }
        if let Some(h) = self.pet_mut(pet) {
            h.pet.set_menu_open(true);
        }
        self.show_note(pet, t("변환 중…"), f64::INFINITY);
        let main = self.main.0 as isize;
        std::thread::spawn(move || {
            crate::convert_win::init_thread();
            let results = jobs.iter().map(|f| crate::convert_win::run(f, target)).collect();
            if let Ok(mut q) = CONVERTED.lock() {
                q.push(ConvertDone { pet, results });
            }
            unsafe {
                let _ = PostMessageW(HWND(main as *mut _), WM_CONVERT_DONE, WPARAM(0), LPARAM(0));
            }
        });
    }

    fn finish_convert(&mut self, done: ConvertDone) {
        if let Some(h) = self.pet_mut(done.pet) {
            h.pet.set_menu_open(false);
        }
        let ok: Vec<&PathBuf> = done.results.iter().filter_map(|r| r.as_ref().ok()).collect();
        for e in done.results.iter().filter_map(|r| r.as_ref().err()) {
            settings::log(&format!("변환 실패: {e}"));
        }
        if let Some(first) = ok.first() {
            if let Some(n) = self.notes.get_mut(&done.pet) {
                n.until = 0.0;
            }
            if let Some(h) = self.pet_mut(done.pet) {
                h.pet.heart_timer = 1.5;
            }
            crate::convert_win::reveal(first);
        } else {
            let reason = done.results.iter().find_map(|r| r.as_ref().err().cloned()).unwrap_or_else(|| t("변환 실패").into());
            self.show_note(done.pet, &reason, 4.0);
        }
    }

    fn remove_character(&mut self, name: &str) {
        self.pets.retain(|h| h.pet.character != name);
        self.sprites.remove(name);
        characters::remove(&self.location(name), name, true);
        if self.pets.is_empty() {
            self.spawn("main", None);
        }
    }
}

fn open_menu(target: Option<u64>) {
    let Some((info, owner)) = with_app(|a| {
        if let Some(h) = target.and_then(|id| a.pet_mut(id)) {
            h.pet.set_menu_open(true);
        }
        (a.menu_info(target), a.main)
    }) else {
        return;
    };
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let picked = menu::show(owner, &info, p.x, p.y);
    with_app(|a| {
        if let Some(h) = target.and_then(|id| a.pet_mut(id)) {
            h.pet.set_menu_open(false);
        }
    });
    if let Some(action) = picked {
        perform(action, target, owner);
    }
}

fn perform(action: Action, target: Option<u64>, owner: HWND) {
    match action {
        Action::Import => {
            if let Some(path) = open_file_dialog(owner) {
                with_app(|a| a.start_import(path));
            }
        }
        Action::Remove(name) => {
            let text = t("캐릭터 폴더에 넣어 둔 원본(.aseprite)도 같이 지워져요. 다른 곳에 있던 원본은 그대로 남아요.");
            let title = with_app(|a| a.title(&name)).unwrap_or_else(|| name.clone());
            if settings::confirm(&crate::lang::tf("'{}' 캐릭터를 지울까요?", &[&title]), text) {
                with_app(|a| a.remove_character(&name));
            }
        }
        Action::Quit => unsafe {
            let _ = DestroyWindow(owner);
        },
        other => {
            with_app(|a| a.act(other, target));
        }
    }
}

fn open_file_dialog(owner: HWND) -> Option<PathBuf> {
    let filter: Vec<u16> = format!("{} (*.aseprite, *.ase, *.json)\0*.aseprite;*.ase;*.json\0{}\0*.*\0\0", t("캐릭터 파일"), t("모든 파일")).encode_utf16().collect();
    let title: Vec<u16> = format!("{} - {}: Walk_Left, Walk_Right, Front_Idle, Fall_Down\0", t("캐릭터 가져오기"), t("필요한 태그")).encode_utf16().collect();
    let mut file = vec![0u16; 2048];
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    unsafe {
        if !GetOpenFileNameW(&mut ofn).as_bool() {
            return None;
        }
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    let path = PathBuf::from(String::from_utf16_lossy(&file[..len]));
    Path::new(&path).is_file().then_some(path)
}

pub fn drop_event(e: DropEvent) -> bool {
    with_app(|a| match e {
        DropEvent::EnterPet(pet, files) => {
            a.open_ring(pet, files);
            false
        }
        DropEvent::Hover(x, y) => a.ring_hover(x, y),
        DropEvent::Leave => {
            a.ring_leave();
            false
        }
        DropEvent::Drop(x, y, files) => a.ring_drop(x, y, files),
    })
    .unwrap_or(false)
}

fn handle_convert_done() {
    let items: Vec<ConvertDone> = CONVERTED.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
    for item in items {
        with_app(|a| a.finish_convert(item));
    }
}

fn handle_import_done() {
    let items: Vec<ImportDone> = DONE.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
    for item in items {
        if let Some(Some((title, text))) = with_app(|a| a.finish_import(item)) {
            settings::message_box(&title, &text);
        }
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            match wparam.0 {
                TIMER_TICK => {
                    with_app(|a| a.tick());
                }
                TIMER_SYNC => {
                    with_app(|a| a.sync_folder());
                }
                TIMER_TOP => {
                    with_app(|a| a.keep_on_top());
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_TRAY => {
            let event = (lparam.0 & 0xFFFF) as u32;
            if event == WM_RBUTTONUP || event == WM_LBUTTONUP || event == WM_CONTEXTMENU {
                open_menu(None);
            }
            LRESULT(0)
        }
        WM_IMPORT_DONE => {
            handle_import_done();
            LRESULT(0)
        }
        WM_CONVERT_DONE => {
            handle_convert_done();
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            with_app(|a| a.refresh_env(true));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        m if m != 0 && m == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            with_app(|a| a.tray.add());
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn pet_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let id = PetWindow::pet_id(hwnd);
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            let m = pet_window::cursor();
            with_app(|a| {
                if let Some(h) = a.pet_mut(id) {
                    h.pet.mouse_down(m, now());
                }
            });
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if GetCapture() == hwnd {
                let m = pet_window::cursor();
                with_app(|a| {
                    if let Some(h) = a.pet_mut(id) {
                        h.pet.mouse_dragged(m, now());
                    }
                });
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
            with_app(|a| a.mouse_up(id));
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            with_app(|a| a.mouse_up(id));
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            open_menu(Some(id));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
