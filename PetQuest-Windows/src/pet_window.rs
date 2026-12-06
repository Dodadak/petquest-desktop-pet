
use crate::geom::Pt;
use crate::pet::{Pet, Visual};
use crate::sprite::Sprite;
use std::sync::Arc;
use crate::render::{FrameBitmaps, Renderer};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, ShowWindow, UpdateLayeredWindow, GWLP_USERDATA, GWL_EXSTYLE,
    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_SHOWNOACTIVATE, ULW_ALPHA, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

pub const CLASS: PCWSTR = w!("PetQuestPet");

pub struct PetWindow {
    pub hwnd: HWND,
    mem_dc: HDC,
    dib: HBITMAP,
    old_obj: HGDIOBJ,
    size: (i32, i32),
    shown_at: (i32, i32),
    bitmaps: Option<FrameBitmaps>,
    last: Option<(Visual, f64)>,
    transparent: bool,
    scratch: Vec<u8>,
}

impl PetWindow {
    pub fn new(pet_id: u64) -> Result<PetWindow> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
            let hwnd = CreateWindowExW(ex, CLASS, w!("PetQuest"), WS_POPUP, 0, 0, 1, 1, None, None, instance, None)?;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, pet_id as isize);
            let mem_dc = CreateCompatibleDC(HDC::default());
            Ok(PetWindow {
                hwnd,
                mem_dc,
                dib: HBITMAP::default(),
                old_obj: HGDIOBJ::default(),
                size: (0, 0),
                shown_at: (i32::MIN, i32::MIN),
                bitmaps: None,
                last: None,
                transparent: true,
                scratch: Vec::new(),
            })
        }
    }

    pub fn pet_id(hwnd: HWND) -> u64 {
        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as u64 }
    }

    fn ensure_dib(&mut self, w: i32, h: i32) -> Result<()> {
        if self.size == (w, h) && !self.dib.is_invalid() {
            return Ok(());
        }
        unsafe {
            if !self.dib.is_invalid() {
                SelectObject(self.mem_dc, self.old_obj);
                let _ = DeleteObject(self.dib);
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            self.dib = CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            self.old_obj = SelectObject(self.mem_dc, self.dib);
        }
        self.size = (w, h);
        self.last = None;
        Ok(())
    }

    pub fn update(&mut self, pet: &Pet, renderer: &mut Renderer) -> Result<()> {
        self.show(pet.visual(), &pet.sprite, pet.width, pet.height, pet.pos, renderer)
    }

    pub fn show(&mut self, v: Visual, sprite: &Arc<Sprite>, width: f64, height: f64, pos: Pt, renderer: &mut Renderer) -> Result<()> {
        let (w, h) = (width as i32, height as i32);
        self.ensure_dib(w, h)?;
        let (x, y) = crate::geom::Rect::new(pos.x, pos.y, width, height).screen_top_left();
        let changed = match &self.last {
            Some((old, gen)) => *gen != renderer.generation as f64 || visual_changed(old, &v),
            None => true,
        };
        let cell = (sprite.info.cell_width as u32, sprite.info.cell_height as u32);
        if changed {
            renderer.ensure_bitmaps(&mut self.bitmaps, cell.0, cell.1)?;
            let sprite = sprite.clone();
            let bitmaps = self.bitmaps.as_mut().unwrap();
            renderer.draw(self.mem_dc, w, h, &v, bitmaps, cell, |f, buf| sprite.decode_frame(f, buf), &mut self.scratch)?;
            self.present(Some((x, y)), v.opacity)?;
            self.last = Some((v, renderer.generation as f64));
        } else if self.shown_at != (x, y) {
            unsafe { SetWindowPos(self.hwnd, HWND::default(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)? };
        }
        self.shown_at = (x, y);
        Ok(())
    }

    #[allow(dead_code)]
    pub fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
        }
        self.shown_at = (i32::MIN, i32::MIN);
        self.last = None;
    }

    fn present(&mut self, at: Option<(i32, i32)>, opacity: f64) -> Result<()> {
        let first = self.shown_at.0 == i32::MIN;
        unsafe {
            let screen = GetDC(HWND::default());
            let dst = at.map(|(x, y)| POINT { x, y });
            let size = SIZE { cx: self.size.0, cy: self.size.1 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: (opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let r = UpdateLayeredWindow(self.hwnd, screen, dst.as_ref().map(|p| p as *const _), Some(&size), self.mem_dc, Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
            ReleaseDC(HWND::default(), screen);
            r?;
            if first {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | SWP_NOACTIVATE);
            }
        }
        Ok(())
    }

    pub fn set_click_through(&mut self, through: bool) {
        if self.transparent == through {
            return;
        }
        self.transparent = through;
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let flag = WS_EX_TRANSPARENT.0 as isize;
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, if through { ex | flag } else { ex & !flag });
        }
    }

    pub fn keep_on_top(&self) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | SWP_NOACTIVATE);
        }
    }
}

impl Drop for PetWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.dib.is_invalid() {
                SelectObject(self.mem_dc, self.old_obj);
                let _ = DeleteObject(self.dib);
            }
            let _ = DeleteDC(self.mem_dc);
            let _ = windows::Win32::System::Ole::RevokeDragDrop(self.hwnd);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn visual_changed(a: &Visual, b: &Visual) -> bool {
    let near = |x: f64, y: f64, eps: f64| (x - y).abs() <= eps;
    let opt4 = |x: Option<(f64, f64, f64, f64)>, y: Option<(f64, f64, f64, f64)>| match (x, y) {
        (None, None) => true,
        (Some(p), Some(q)) => near(p.0, q.0, 0.5) && near(p.1, q.1, 0.5) && near(p.2, q.2, 0.2) && near(p.3, q.3, 0.01),
        _ => false,
    };
    let shadow_same = match (a.shadow, b.shadow) {
        (None, None) => true,
        (Some(p), Some(q)) => near(p.0, q.0, 0.5) && near(p.1, q.1, 0.5) && near(p.2, q.2, 0.3) && near(p.3, q.3, 0.2) && near(p.4, q.4, 0.005),
        _ => false,
    };
    !(a.frame == b.frame
        && a.prev.map(|p| p.0) == b.prev.map(|p| p.0)
        && near(a.prev.map_or(1.0, |p| p.1), b.prev.map_or(1.0, |p| p.1), 0.01)
        && a.sprite_rect == b.sprite_rect
        && near(a.squash_x, b.squash_x, 0.002)
        && near(a.squash_y, b.squash_y, 0.002)
        && a.mirrored == b.mirrored
        && near(a.rotation.0, b.rotation.0, 0.002)
        && shadow_same
        && opt4(a.heart, b.heart)
        && a.zzz.len() == b.zzz.len()
        && a.zzz.iter().zip(&b.zzz).all(|(p, q)| opt4(Some(*p), Some(*q)))
        && near(a.opacity, b.opacity, 0.01))
}

pub fn cursor() -> Pt {
    let mut p = POINT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p);
    }
    Pt::from_screen(p.x, p.y)
}
