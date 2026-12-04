
use crate::geom::{Ledge, Monitor, Pt, Rect};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetClassNameW, CHILDID_SELF, EVENT_OBJECT_CREATE, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_REORDER, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, GA_ROOT, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS, GetForegroundWindow, GetGUIThreadInfo, GetLayeredWindowAttributes, GUITHREADINFO, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    GWL_EXSTYLE, LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

#[derive(Default)]
pub struct WindowChanges {
    pub rescan: bool,
    pub moved: Vec<isize>,
    pub gone: Vec<isize>,
}

thread_local! {
    static CHANGES: std::cell::RefCell<WindowChanges> = Default::default();
}

pub fn watch_windows() -> bool {
    let hook = |from: u32, to: u32| unsafe { !SetWinEventHook(from, to, None, Some(on_window_event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS).is_invalid() };
    hook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND)
        && hook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND)
        && hook(EVENT_OBJECT_CREATE, EVENT_OBJECT_REORDER)
        && hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE)
}

unsafe extern "system" fn on_window_event(_: HWINEVENTHOOK, event: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    if hwnd.is_invalid() || object != OBJID_WINDOW.0 || child != CHILDID_SELF as i32 {
        return;
    }
    let id = hwnd.0 as isize;
    CHANGES.with(|c| {
        let mut c = c.borrow_mut();
        match event {
            EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE | EVENT_SYSTEM_MINIMIZESTART => c.gone.push(id),
            _ if GetAncestor(hwnd, GA_ROOT) != hwnd => {}
            EVENT_OBJECT_LOCATIONCHANGE => c.moved.push(id),
            _ => c.rescan = true,
        }
    });
}

pub fn take_window_changes() -> WindowChanges {
    CHANGES.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

pub fn ledge(id: isize) -> Option<Ledge> {
    ledge_of(HWND(id as *mut _), unsafe { GetCurrentProcessId() })
}

const SHELL_CLASSES: [&str; 5] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "NotifyIconOverflowWindow"];

pub fn scan_windows() -> Vec<Ledge> {
    let mut handles: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut handles as *mut Vec<HWND> as isize));
    }
    let me = unsafe { GetCurrentProcessId() };
    handles.into_iter().filter_map(|h| ledge_of(h, me)).collect()
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<HWND>);
    list.push(hwnd);
    TRUE
}

fn ledge_of(hwnd: HWND, me: u32) -> Option<Ledge> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == me {
            return None;
        }
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TOOLWINDOW.0 != 0 && ex & WS_EX_APPWINDOW.0 == 0 {
            return None;
        }
        if ex & WS_EX_TRANSPARENT.0 != 0 {
            return None;
        }
        if ex & WS_EX_LAYERED.0 != 0 {
            let mut alpha = 255u8;
            let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            if GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), Some(&mut flags)).is_ok() && flags.0 & LWA_ALPHA.0 != 0 && alpha < 26 {
                return None;
            }
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok() && cloaked != 0 {
            return None;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if SHELL_CLASSES.contains(&class.as_str()) {
            return None;
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32).is_err() {
            GetWindowRect(hwnd, &mut r).ok()?;
        }
        if r.right - r.left < 160 || r.bottom - r.top < 80 {
            return None;
        }
        Some(Ledge { id: hwnd.0 as isize, rect: Rect::from_screen(r.left, r.top, r.right, r.bottom) })
    }
}

pub fn scan_monitors() -> Vec<Monitor> {
    let mut list: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(collect_monitor), LPARAM(&mut list as *mut Vec<Monitor> as isize));
    }
    list
}

unsafe extern "system" fn collect_monitor(hmon: HMONITOR, _: HDC, _: *mut RECT, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<Monitor>);
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(hmon, &mut info).as_bool() {
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let m = info.rcMonitor;
        let w = info.rcWork;
        list.push(Monitor {
            frame: Rect::from_screen(m.left, m.top, m.right, m.bottom),
            work: Rect::from_screen(w.left, w.top, w.right, w.bottom),
            scale: dx as f64 / 96.0,
        });
    }
    TRUE
}

#[derive(Default)]
pub struct InputWatch {
    pub typing: bool,
    pub field: Option<Rect>,
    last_input: u32,
    last_mouse: Pt,
    last_key: f64,
    last_query: f64,
}

impl InputWatch {
    pub fn update(&mut self, now: f64, mouse: Pt) {
        let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if unsafe { GetLastInputInfo(&mut info) }.as_bool() && info.dwTime != self.last_input {
            let clicking = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
            let ime = |vk: i32| (0x15..=0x19).contains(&vk) || vk == 0xE5;
            let key = (0x08..=0xFE).filter(|&vk| !ime(vk)).any(|vk| unsafe { GetAsyncKeyState(vk) } as u16 & 1 != 0);
            if self.last_input != 0 && mouse == self.last_mouse && !clicking && key {
                self.last_key = now;
            }
            self.last_input = info.dwTime;
        }
        self.last_mouse = mouse;
        let since = if self.last_key > 0.0 { now - self.last_key } else { f64::MAX };
        self.typing = since < 1.5;
        if since < 0.3 && now - self.last_query > 0.5 {
            self.last_query = now;
            self.field = input_field();
        }
        if since > 10.0 {
            self.field = None;
        }
    }
}

fn input_field() -> Option<Rect> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return None;
        }
        let mut pid = 0u32;
        let thread = GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return None;
        }
        let mut gui = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        GetGUIThreadInfo(thread, &mut gui).ok()?;
        if gui.hwndCaret.is_invalid() {
            return None;
        }
        let (mut tl, mut br) = (POINT { x: gui.rcCaret.left, y: gui.rcCaret.top }, POINT { x: gui.rcCaret.right, y: gui.rcCaret.bottom });
        let _ = ClientToScreen(gui.hwndCaret, &mut tl);
        let _ = ClientToScreen(gui.hwndCaret, &mut br);
        let mut f = RECT::default();
        GetWindowRect(if gui.hwndFocus.is_invalid() { gui.hwndCaret } else { gui.hwndFocus }, &mut f).ok()?;
        if f.bottom - f.top <= 200 {
            Some(Rect::from_screen(f.left, f.top, f.right, f.bottom))
        } else {
            let line = (br.y - tl.y).max(16);
            Some(Rect::from_screen(f.left, tl.y - line, f.right, br.y + line))
        }
    }
}
