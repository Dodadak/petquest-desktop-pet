
use crate::lang::t;
use windows::core::HSTRING;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, PostMessageW, SetForegroundWindow, TrackPopupMenu, HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
};

#[derive(Clone, Debug)]
pub enum Action {
    Jump,
    Sit,
    Sleep,
    Climb,
    HangUnder,
    Special(usize),
    #[allow(dead_code)]
    Extra(usize),
    Change(String),
    Add(String),
    PutAwayThis,
    PutAwayOthers,
    PutAwayFriends,
    Import,
    Remove(String),
    OpenFolder,
    ToggleAutostart,
    Language(usize),
    Quit,
}

pub struct MenuInfo {
    pub for_pet: bool,
    pub any_sleep: bool,
    pub any_sit: bool,
    pub all_seated: bool,
    pub any_climb: bool,
    pub any_hang_under: bool,
    pub specials: Vec<(usize, &'static str)>,
    pub extras: Vec<&'static str>,
    pub pet_count: usize,
    pub characters: Vec<(String, String)>,
    pub current: Vec<String>,
    pub saved: Vec<(String, String)>,
    pub importing: bool,
    pub autostart: bool,
    pub language: usize,
}

struct Builder {
    actions: Vec<Action>,
}

impl Builder {
    unsafe fn item(&mut self, menu: HMENU, title: &str, action: Action, checked: bool) {
        self.actions.push(action);
        let flags = MF_STRING | if checked { MF_CHECKED } else { Default::default() };
        let _ = AppendMenuW(menu, flags, self.actions.len(), &HSTRING::from(title));
    }

    unsafe fn disabled(&mut self, menu: HMENU, title: &str) {
        let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, &HSTRING::from(title));
    }

    unsafe fn sub(&mut self, menu: HMENU, title: &str, sub: HMENU) {
        let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, &HSTRING::from(title));
    }
}

pub fn show(owner: HWND, info: &MenuInfo, x: i32, y: i32) -> Option<Action> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let mut b = Builder { actions: Vec::new() };
        b.item(menu, t("점프!"), Action::Jump, false);
        if info.any_sleep {
            b.item(menu, t("재우기"), Action::Sleep, false);
        }
        if info.any_sit {
            b.item(menu, if info.all_seated { t("일어나기") } else { t("앉기") }, Action::Sit, false);
        }
        if info.any_climb {
            b.item(menu, t("창 올라가기"), Action::Climb, false);
        }
        if info.any_hang_under {
            b.item(menu, t("창에 매달리기"), Action::HangUnder, false);
        }
        for &(n, title) in &info.specials {
            b.item(menu, t(title), Action::Special(n), false);
        }
        for (n, title) in info.extras.iter().enumerate() {
            b.item(menu, t(title), Action::Extra(n), false);
        }
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        let change = CreatePopupMenu().ok()?;
        for (id, title) in &info.characters {
            b.item(change, title, Action::Change(id.clone()), info.current.contains(id));
        }
        b.sub(menu, if info.for_pet { t("캐릭터 변경") } else { t("모두 캐릭터 변경") }, change);

        let add = CreatePopupMenu().ok()?;
        for (id, title) in &info.characters {
            b.item(add, title, Action::Add(id.clone()), false);
        }
        b.sub(menu, t("친구 추가"), add);

        if info.for_pet {
            let away = CreatePopupMenu().ok()?;
            b.item(away, t("이 캐릭터만 들어가기"), Action::PutAwayThis, false);
            if info.pet_count > 1 {
                b.item(away, t("이 캐릭터 빼고 다 들어가기"), Action::PutAwayOthers, false);
            }
            b.sub(menu, t("들어가기"), away);
        } else if info.pet_count > 1 {
            b.item(menu, t("친구들 들어가기"), Action::PutAwayFriends, false);
        }

        let mine = CreatePopupMenu().ok()?;
        if info.importing {
            b.disabled(mine, t("가져오는 중…"));
        } else {
            b.item(mine, t("가져오기…"), Action::Import, false);
        }
        if !info.saved.is_empty() {
            let remove = CreatePopupMenu().ok()?;
            for (title, name) in &info.saved {
                b.item(remove, title, Action::Remove(name.clone()), false);
            }
            b.sub(mine, t("지우기"), remove);
        }
        b.item(mine, t("캐릭터 폴더 열기"), Action::OpenFolder, false);
        b.sub(menu, t("내 캐릭터"), mine);

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let languages = CreatePopupMenu().ok()?;
        for (n, name) in crate::lang::NAMES.iter().enumerate() {
            b.item(languages, name, Action::Language(n), n == info.language);
        }
        b.sub(menu, &format!("🌐 {}", t("언어")), languages);
        b.item(menu, t("윈도우 시작할 때 자동 실행"), Action::ToggleAutostart, info.autostart);
        b.item(menu, t("종료"), Action::Quit, false);

        let _ = SetForegroundWindow(owner);
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, 0, owner, None).0 as usize;
        let _ = PostMessageW(owner, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        picked.checked_sub(1).and_then(|i| b.actions.get(i).cloned())
    }
}
