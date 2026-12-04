
use crate::pet::Visual;
use windows::core::{Interface, Result};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::HDC;

pub struct Renderer {
    factory: ID2D1Factory,
    target: Option<Target>,
    pub generation: u64,
    heart: ID2D1PathGeometry,
}

struct Target {
    rt: ID2D1DCRenderTarget,
    dc: Option<ID2D1DeviceContext>,
    brush: ID2D1SolidColorBrush,
}

pub struct FrameBitmaps {
    pub generation: u64,
    bitmaps: Vec<ID2D1Bitmap>,
    held: Vec<(usize, u64)>,
    clock: u64,
}

const HELD_FRAMES: usize = 64;

fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

fn pt(x: f64, y: f64) -> D2D_POINT_2F {
    D2D_POINT_2F { x: x as f32, y: y as f32 }
}

fn scale(sx: f32, sy: f32) -> Matrix3x2 {
    Matrix3x2 { M11: sx, M12: 0.0, M21: 0.0, M22: sy, M31: 0.0, M32: 0.0 }
}

fn translate(x: f32, y: f32) -> Matrix3x2 {
    Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: x, M32: y }
}

fn rotate(rad: f32) -> Matrix3x2 {
    let (s, c) = rad.sin_cos();
    Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: 0.0, M32: 0.0 }
}

impl Renderer {
    pub fn new() -> Result<Renderer> {
        let factory: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let heart = unsafe { make_heart(&factory)? };
        Ok(Renderer { factory, target: None, generation: 0, heart })
    }

    fn target(&mut self) -> Result<&Target> {
        if self.target.is_none() {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = unsafe { self.factory.CreateDCRenderTarget(&props)? };
            let dc = rt.cast::<ID2D1DeviceContext>().ok();
            let brush = unsafe { rt.CreateSolidColorBrush(&color(0.0, 0.0, 0.0, 1.0), None)? };
            self.generation += 1;
            self.target = Some(Target { rt, dc, brush });
        }
        Ok(self.target.as_ref().unwrap())
    }

    pub fn ensure_bitmaps(&mut self, slot: &mut Option<FrameBitmaps>, cell_w: u32, cell_h: u32) -> Result<()> {
        let generation = {
            self.target()?;
            self.generation
        };
        if slot.as_ref().is_some_and(|s| s.generation == generation) {
            return Ok(());
        }
        let _ = (cell_w, cell_h);
        *slot = Some(FrameBitmaps { generation, bitmaps: Vec::new(), held: Vec::new(), clock: 0 });
        Ok(())
    }

    pub fn draw(
        &mut self,
        hdc: HDC,
        width: i32,
        height: i32,
        v: &Visual,
        bitmaps: &mut FrameBitmaps,
        cell: (u32, u32),
        mut load: impl FnMut(usize, &mut [u8]),
        scratch: &mut Vec<u8>,
    ) -> Result<()> {
        let t = self.target()?;
        let (rt, brush) = (t.rt.clone(), t.brush.clone());
        let dc = t.dc.clone();
        let h = height as f64;

        scratch.resize((cell.0 * cell.1 * 4) as usize, 0);
        let mut slot_for = |frame: usize, avoid: Option<usize>| -> Result<usize> {
            bitmaps.clock += 1;
            let now = bitmaps.clock;
            if let Some(i) = bitmaps.held.iter().position(|h| h.0 == frame) {
                bitmaps.held[i].1 = now;
                return Ok(i);
            }
            let i = if bitmaps.bitmaps.len() < HELD_FRAMES {
                let props = D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                };
                bitmaps.bitmaps.push(unsafe { rt.CreateBitmap(D2D_SIZE_U { width: cell.0, height: cell.1 }, None, 0, &props)? });
                bitmaps.held.push((frame, now));
                bitmaps.bitmaps.len() - 1
            } else {
                let i = (0..bitmaps.held.len()).filter(|&i| Some(i) != avoid).min_by_key(|&i| bitmaps.held[i].1).unwrap();
                bitmaps.held[i] = (frame, now);
                i
            };
            load(frame, scratch);
            unsafe { bitmaps.bitmaps[i].CopyFromMemory(None, scratch.as_ptr() as *const _, cell.0 * 4)? };
            Ok(i)
        };
        let cur = slot_for(v.frame, None)?;
        let prev = match v.prev {
            Some((p, t)) => Some((slot_for(p, Some(cur))?, t)),
            None => None,
        };

        unsafe {
            rt.BindDC(hdc, &RECT { left: 0, top: 0, right: width, bottom: height })?;
            rt.BeginDraw();
            rt.SetTransform(&Matrix3x2::identity());
            rt.Clear(Some(&color(0.0, 0.0, 0.0, 0.0)));

            if let Some((cx, y, rx, ry, a)) = v.shadow {
                brush.SetColor(&color(0.0, 0.0, 0.0, a as f32));
                rt.FillEllipse(&D2D1_ELLIPSE { point: pt(cx, h - (y + ry)), radiusX: rx as f32, radiusY: ry as f32 }, &brush);
            }

            let r = v.sprite_rect;
            let (angle, pivot) = v.rotation;
            let mirror = if v.mirrored { -1.0 } else { 1.0 };
            let m = scale(v.squash_x as f32 * mirror, v.squash_y as f32)
                * translate(0.0, pivot as f32)
                * rotate(-angle as f32)
                * translate(0.0, -pivot as f32)
                * translate(r.mid_x() as f32, (h - r.min_y()) as f32);
            rt.SetTransform(&m);
            let dest = D2D_RECT_F { left: -(r.w / 2.0) as f32, top: -r.h as f32, right: (r.w / 2.0) as f32, bottom: 0.0 };
            let draw = |i: usize, opacity: f32| match &dc {
                Some(dc) => dc.DrawBitmap(&bitmaps.bitmaps[i], Some(&dest), opacity, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None),
                None => rt.DrawBitmap(&bitmaps.bitmaps[i], Some(&dest), opacity, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None),
            };
            match prev {
                Some((p, mix)) => {
                    draw(p, (1.0 - mix) as f32);
                    if let Some(dc) = &dc {
                        dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_ADD);
                        draw(cur, mix as f32);
                        dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                    } else {
                        draw(cur, mix as f32);
                    }
                }
                None => draw(cur, 1.0),
            }

            if let Some((x, y, size, a)) = v.heart {
                brush.SetColor(&color(1.0, 0.22, 0.48, a as f32));
                let s = size as f32;
                rt.SetTransform(&(scale(s, s) * translate(x as f32, (h - y) as f32)));
                rt.FillGeometry(&self.heart, &brush, None);
            }

            if !v.zzz.is_empty() {
                rt.SetTransform(&Matrix3x2::identity());
                for &(x, y, size, a) in &v.zzz {
                    brush.SetColor(&color(0.55, 0.25, 0.3, a as f32));
                    let (l, t, s) = (x, h - y - size, size * 0.7);
                    let w = (size * 0.12).max(1.0) as f32;
                    rt.DrawLine(pt(l, t), pt(l + s, t), &brush, w, None);
                    rt.DrawLine(pt(l + s, t), pt(l, t + s), &brush, w, None);
                    rt.DrawLine(pt(l, t + s), pt(l + s, t + s), &brush, w, None);
                }
            }

            if let Err(e) = rt.EndDraw(None, None) {
                if e.code() == D2DERR_RECREATE_TARGET {
                    self.target = None;
                }
                return Err(e);
            }
        }
        Ok(())
    }
}

unsafe fn make_heart(factory: &ID2D1Factory) -> Result<ID2D1PathGeometry> {
    let g = factory.CreatePathGeometry()?;
    let sink = g.Open()?;
    let p = |x: f32, y: f32| D2D_POINT_2F { x, y };
    sink.BeginFigure(p(0.0, 0.45), D2D1_FIGURE_BEGIN_FILLED);
    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(-0.15, 0.3), point2: p(-0.55, 0.05), point3: p(-0.5, -0.2) });
    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(-0.45, -0.5), point2: p(-0.05, -0.5), point3: p(0.0, -0.22) });
    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(0.05, -0.5), point2: p(0.45, -0.5), point3: p(0.5, -0.2) });
    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(0.55, 0.05), point2: p(0.15, 0.3), point3: p(0.0, 0.45) });
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    sink.Close()?;
    Ok(g)
}
