
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    pub const fn new(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    pub fn from_screen(x: i32, y: i32) -> Pt {
        Pt::new(x as f64, -(y as f64))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn from_screen(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect::new(left as f64, -(bottom as f64), (right - left) as f64, (bottom - top) as f64)
    }

    pub fn min_x(&self) -> f64 {
        self.x
    }
    pub fn max_x(&self) -> f64 {
        self.x + self.w
    }
    pub fn min_y(&self) -> f64 {
        self.y
    }
    pub fn max_y(&self) -> f64 {
        self.y + self.h
    }
    pub fn mid_x(&self) -> f64 {
        self.x + self.w / 2.0
    }

    pub fn intersects(&self, o: &Rect) -> bool {
        self.min_x() < o.max_x() && o.min_x() < self.max_x() && self.min_y() < o.max_y() && o.min_y() < self.max_y()
    }

    pub fn grow(&self, d: f64) -> Rect {
        Rect::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }

    pub fn contains(&self, p: Pt) -> bool {
        p.x >= self.min_x() && p.x < self.max_x() && p.y >= self.min_y() && p.y < self.max_y()
    }

    pub fn screen_top_left(&self) -> (i32, i32) {
        (self.x.round() as i32, (-(self.max_y())).round() as i32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub frame: Rect,
    pub work: Rect,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub id: isize,
    pub rect: Rect,
}

impl Ledge {
    pub fn top(&self) -> f64 {
        self.rect.max_y()
    }
}

pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }

    pub fn next(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }

    pub fn coin(&mut self) -> bool {
        self.next() < 0.5
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            let i = ((self.next() * items.len() as f64) as usize).min(items.len() - 1);
            Some(&items[i])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_rect_round_trip() {
        let r = Rect::from_screen(100, 200, 400, 500);
        assert_eq!(r, Rect::new(100.0, -500.0, 300.0, 300.0));
        assert_eq!(r.max_y(), -200.0);
        assert_eq!(r.screen_top_left(), (100, 200));
    }

    #[test]
    fn point_flip() {
        assert_eq!(Pt::from_screen(5, 30), Pt::new(5.0, -30.0));
        let r = Rect::from_screen(0, 0, 10, 10);
        assert!(r.contains(Pt::from_screen(5, 5)));
        assert!(!r.contains(Pt::from_screen(5, 15)));
    }

    #[test]
    fn rng_in_range() {
        let mut r = Rng::new(42);
        for _ in 0..1000 {
            let v = r.next();
            assert!((0.0..1.0).contains(&v));
        }
    }
}
