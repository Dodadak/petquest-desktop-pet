use crate::convert::Target;
use std::path::PathBuf;
use windows::core::{implement, w, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, POINTL, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, ReleaseStgMedium, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = w!("PetQuestOverlay");

pub fn register_class() {
    unsafe {
        let Ok(instance) = GetModuleHandleW(None) else { return };
        let wc = WNDCLASSW { lpfnWndProc: Some(overlay_proc), hInstance: instance.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&wc);
    }
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return windows::Win32::Foundation::LRESULT(MA_NOACTIVATE as isize);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct Overlay {
    pub hwnd: HWND,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
    pub at: (i32, i32),
    shown: bool,
}

impl Overlay {
    pub fn new() -> Result<Overlay> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let hwnd = CreateWindowExW(ex, CLASS, w!("PetQuest"), WS_POPUP, 0, 0, 1, 1, None, None, instance, None)?;
            Ok(Overlay { hwnd, dc: CreateCompatibleDC(HDC::default()), dib: HBITMAP::default(), old: HGDIOBJ::default(), bits: std::ptr::null_mut(), w: 0, h: 0, at: (0, 0), shown: false })
        }
    }

    pub fn canvas(&mut self, w: i32, h: i32) -> &mut [u8] {
        if (w, h) != (self.w, self.h) || self.dib.is_invalid() {
            unsafe {
                if !self.dib.is_invalid() {
                    SelectObject(self.dc, self.old);
                    let _ = DeleteObject(self.dib);
                }
                let mut bits = std::ptr::null_mut();
                self.dib = CreateDIBSection(self.dc, &bitmap_info(w, h), DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
                self.bits = bits as *mut u8;
                self.old = SelectObject(self.dc, self.dib);
            }
            (self.w, self.h) = (w, h);
        }
        if self.bits.is_null() {
            return &mut [];
        }
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, (w * h * 4) as usize) };
        buf.fill(0);
        buf
    }

    pub fn present(&mut self, x: i32, y: i32) {
        self.at = (x, y);
        unsafe {
            let screen = GetDC(HWND::default());
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let _ = UpdateLayeredWindow(
                self.hwnd, screen, Some(&POINT { x, y }), Some(&SIZE { cx: self.w, cy: self.h }), self.dc, Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA,
            );
            ReleaseDC(HWND::default(), screen);
            if !self.shown {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
                self.shown = true;
            }
        }
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        if self.at != (x, y) && self.shown {
            self.at = (x, y);
            unsafe {
                let _ = SetWindowPos(self.hwnd, HWND::default(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.shown = false;
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::System::Ole::RevokeDragDrop(self.hwnd);
            if !self.dib.is_invalid() {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.dib);
            }
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
        ..Default::default()
    }
}

fn blend(buf: &mut [u8], w: i32, x: i32, y: i32, rgb: (u8, u8, u8), a: f64) {
    if a <= 0.0 || x < 0 || y < 0 || x >= w || (y * w + x) as usize * 4 >= buf.len() {
        return;
    }
    let o = (y * w + x) as usize * 4;
    let a = a.min(1.0);
    let keep = 1.0 - a;
    for (i, c) in [rgb.2, rgb.1, rgb.0].into_iter().enumerate() {
        buf[o + i] = (c as f64 * a + buf[o + i] as f64 * keep).round() as u8;
    }
    buf[o + 3] = (255.0 * a + buf[o + 3] as f64 * keep).round() as u8;
}

fn disc(buf: &mut [u8], w: i32, h: i32, cx: f64, cy: f64, r: f64, hole: f64, rgb: (u8, u8, u8), alpha: f64) {
    for y in ((cy - r - 1.0).floor() as i32).max(0)..((cy + r + 1.0).ceil() as i32).min(h) {
        for x in ((cx - r - 1.0).floor() as i32).max(0)..((cx + r + 1.0).ceil() as i32).min(w) {
            let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
            let cover = (r - d + 0.5).clamp(0.0, 1.0) * if hole > 0.0 { (d - hole + 0.5).clamp(0.0, 1.0) } else { 1.0 };
            blend(buf, w, x, y, rgb, cover * alpha);
        }
    }
}

fn text_size(text: &str, px: i32) -> (i32, i32) {
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        let font = make_font(px);
        let old = SelectObject(dc, font);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, &wide, &mut size);
        SelectObject(dc, old);
        let _ = DeleteObject(font);
        let _ = DeleteDC(dc);
        (size.cx, size.cy)
    }
}

unsafe fn make_font(px: i32) -> HFONT {
    CreateFontW(
        -px, 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32, ANTIALIASED_QUALITY.0 as u32,
        DEFAULT_PITCH.0 as u32, w!("Malgun Gothic"),
    )
}

fn text(buf: &mut [u8], w: i32, h: i32, s: &str, cx: f64, cy: f64, px: i32, rgb: (u8, u8, u8)) {
    let (tw, th) = text_size(s, px);
    let (tw, th) = (tw + 4, th + 2);
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        let mut bits = std::ptr::null_mut();
        let Ok(dib) = CreateDIBSection(dc, &bitmap_info(tw, th), DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(dc);
            return;
        };
        let old_bmp = SelectObject(dc, dib);
        let font = make_font(px);
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, COLORREF(0x00FF_FFFF));
        let mut wide: Vec<u16> = s.encode_utf16().collect();
        let mut rect = RECT { left: 0, top: 0, right: tw, bottom: th };
        DrawTextW(dc, &mut wide, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        let _ = GdiFlush();
        let mask = std::slice::from_raw_parts(bits as *const u8, (tw * th * 4) as usize);
        let (x0, y0) = ((cx - tw as f64 / 2.0).round() as i32, (cy - th as f64 / 2.0).round() as i32);
        for y in 0..th {
            for x in 0..tw {
                let o = ((y * tw + x) * 4) as usize;
                let cover = mask[o].max(mask[o + 1]).max(mask[o + 2]) as f64 / 255.0;
                if y0 + y < h {
                    blend(buf, w, x0 + x, y0 + y, rgb, cover);
                }
            }
        }
        SelectObject(dc, old_font);
        SelectObject(dc, old_bmp);
        let _ = DeleteObject(font);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(dc);
    }
}

pub struct Ring {
    pub pet: u64,
    pub targets: Vec<Target>,
    pub selected: Option<usize>,
    pub center: (i32, i32),
    pub k: f64,
}

impl Ring {
    fn inner(&self) -> f64 {
        52.0 * self.k
    }
    fn outer(&self) -> f64 {
        148.0 * self.k
    }
    fn size(&self) -> i32 {
        (300.0 * self.k).ceil() as i32
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        (((x - self.center.0) as f64).powi(2) + ((y - self.center.1) as f64).powi(2)).sqrt() <= self.outer()
    }

    pub fn slot_at(&self, x: i32, y: i32) -> Option<usize> {
        let (dx, dy) = ((x - self.center.0) as f64, (y - self.center.1) as f64);
        let d = (dx * dx + dy * dy).sqrt();
        if d < self.inner() || d > self.outer() + 4.0 || self.targets.is_empty() {
            return None;
        }
        let n = self.targets.len() as f64;
        let step = std::f64::consts::TAU / n;
        let a = (dy.atan2(dx) + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::TAU);
        Some(((a / step).round() as usize) % self.targets.len())
    }

    pub fn draw(&self, overlay: &mut Overlay) {
        let size = self.size();
        let buf = overlay.canvas(size, size);
        if buf.is_empty() {
            return;
        }
        let c = size as f64 / 2.0;
        disc(buf, size, size, c, c, self.outer(), self.inner(), (20, 20, 24), 0.55);
        disc(buf, size, size, c, c, self.inner(), 0.0, (255, 255, 255), 0.02);
        let n = self.targets.len().max(1) as f64;
        let mid = (self.inner() + self.outer()) / 2.0;
        let r = if self.targets.len() > 6 { 30.0 } else { 34.0 } * self.k;
        for (i, t) in self.targets.iter().enumerate() {
            let a = -std::f64::consts::FRAC_PI_2 + i as f64 / n * std::f64::consts::TAU;
            let (x, y) = (c + a.cos() * mid, c + a.sin() * mid);
            let on = self.selected == Some(i);
            let rr = if on { r + 5.0 * self.k } else { r };
            disc(buf, size, size, x, y, rr, 0.0, if on { (255, 55, 95) } else { (255, 255, 255) }, if on { 1.0 } else { 0.92 });
            let title = t.title();
            let px = ((if title.len() > 3 { 12.0 } else { 14.0 }) * self.k).round() as i32;
            text(buf, size, size, title, x, y, px, if on { (255, 255, 255) } else { (38, 38, 38) });
        }
        overlay.present(self.center.0 - size / 2, self.center.1 - size / 2);
    }
}

pub fn draw_note(overlay: &mut Overlay, s: &str, k: f64) {
    let px = (11.0 * k).round() as i32;
    let (tw, th) = text_size(s, px);
    let (w, h) = (tw + (16.0 * k) as i32, th + (6.0 * k) as i32);
    let buf = overlay.canvas(w, h);
    if buf.is_empty() {
        return;
    }
    let r = h as f64 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let (px_, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let cx = px_.clamp(r, w as f64 - r);
            let d = ((px_ - cx).powi(2) + (py - r).powi(2)).sqrt();
            blend(buf, w, x, y, (26, 26, 26), (r - d + 0.5).clamp(0.0, 1.0) * 0.78);
        }
    }
    text(buf, w, h, s, w as f64 / 2.0, h as f64 / 2.0, px, (255, 255, 255));
}

pub enum DropEvent {
    EnterPet(u64, Vec<PathBuf>),
    Hover(i32, i32),
    Leave,
    Drop(i32, i32, Vec<PathBuf>),
}

unsafe fn files(data: Option<&IDataObject>) -> Vec<PathBuf> {
    let Some(data) = data else { return Vec::new() };
    let fmt = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    let Ok(mut medium) = data.GetData(&fmt) else { return Vec::new() };
    let hdrop = HDROP(medium.u.hGlobal.0);
    let mut out = Vec::new();
    for i in 0..DragQueryFileW(hdrop, u32::MAX, None) {
        let len = DragQueryFileW(hdrop, i, None) as usize;
        let mut buf = vec![0u16; len + 1];
        DragQueryFileW(hdrop, i, Some(&mut buf));
        out.push(PathBuf::from(String::from_utf16_lossy(&buf[..len])));
    }
    ReleaseStgMedium(&mut medium);
    out
}

fn set(effect: *mut DROPEFFECT, value: DROPEFFECT) {
    if !effect.is_null() {
        unsafe { *effect = value };
    }
}

#[implement(IDropTarget)]
pub struct PetDrop(pub u64);

impl IDropTarget_Impl for PetDrop_Impl {
    fn DragEnter(&self, data: Option<&IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let list = unsafe { files(data) };
        if !list.is_empty() {
            crate::app::drop_event(DropEvent::EnterPet(self.0, list));
        }
        set(effect, DROPEFFECT_NONE);
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        set(effect, DROPEFFECT_NONE);
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        Ok(())
    }
    fn Drop(&self, _: Option<&IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        set(effect, DROPEFFECT_NONE);
        Ok(())
    }
}

#[implement(IDropTarget)]
pub struct RingDrop;

impl IDropTarget_Impl for RingDrop_Impl {
    fn DragEnter(&self, _: Option<&IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let on = crate::app::drop_event(DropEvent::Hover(pt.x, pt.y));
        set(effect, if on { DROPEFFECT_COPY } else { DROPEFFECT_NONE });
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let on = crate::app::drop_event(DropEvent::Hover(pt.x, pt.y));
        set(effect, if on { DROPEFFECT_COPY } else { DROPEFFECT_NONE });
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        crate::app::drop_event(DropEvent::Leave);
        Ok(())
    }
    fn Drop(&self, data: Option<&IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let list = unsafe { files(data) };
        let on = crate::app::drop_event(DropEvent::Drop(pt.x, pt.y, list));
        set(effect, if on { DROPEFFECT_COPY } else { DROPEFFECT_NONE });
        Ok(())
    }
}

pub fn accept_drops(hwnd: HWND, target: IDropTarget) {
    unsafe {
        if let Err(e) = windows::Win32::System::Ole::RegisterDragDrop(hwnd, &target) {
            crate::settings::log(&format!("파일 끌어다 놓기를 켜지 못함: {e}"));
        }
    }
}
