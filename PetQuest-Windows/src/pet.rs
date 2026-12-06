
use crate::geom::{ease, Ledge, Monitor, Pt, Rect, Rng};
use crate::sprite::Sprite;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Chase,
    Petted,
    Dragged,
    JumpPrep,
    Falling,
    Landing,
    Crash,
    Dizzy,
    Recover,
    LyingDown,
    Sleep,
    WakeUp,
    GoClimb,
    Hang,
    PullUp,
    WallBump,
    WallHit,
    GoUnder,
    GrabUnder,
    HangUnder,
    SitDown,
    Sitting,
    SitUp,
    Special,
}
use State::*;

#[cfg(cat_actions)]
#[path = "../DLC/cat_actions.rs"]
pub mod cat_actions;

pub struct SpecialAction {
    pub title: &'static str,
    pub tag: &'static str,
    pub import_tags: &'static [(&'static str, &'static str)],
    pub moves: bool,
    pub start: fn(&mut Pet, Pt),
    pub tick: fn(&mut Pet, f64, f64, f64),
    pub play: fn(&mut Pet),
}

pub fn special_actions() -> &'static [SpecialAction] {
    #[cfg(cat_actions)]
    return cat_actions::ACTIONS;
    #[cfg(not(cat_actions))]
    &[]
}

pub struct Env<'a> {
    pub monitors: &'a [Monitor],
    pub windows: &'a [Ledge],
    pub mouse: Pt,
    pub typing: bool,
    pub field: Option<Rect>,
}

impl Env<'_> {
    fn ledge(&self, id: isize) -> Option<Ledge> {
        self.windows.iter().copied().find(|l| l.id == id)
    }

    fn monitor_containing(&self, p: Pt) -> Option<&Monitor> {
        self.monitors.iter().find(|m| m.frame.contains(p))
    }

    fn top_visible(&self, l: &Ledge, x: f64) -> bool {
        let p = Pt::new(x, l.top() - 4.0);
        for w in self.windows {
            if w.id == l.id {
                return true;
            }
            if w.rect.contains(p) {
                return false;
            }
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Visual {
    pub frame: usize,
    pub prev: Option<(usize, f64)>,
    pub sprite_rect: Rect,
    pub squash_x: f64,
    pub squash_y: f64,
    pub mirrored: bool,
    pub rotation: (f64, f64),
    pub shadow: Option<(f64, f64, f64, f64, f64)>,
    pub heart: Option<(f64, f64, f64, f64)>,
    pub zzz: Vec<(f64, f64, f64, f64)>,
    pub opacity: f64,
}

pub struct Pet {
    pub character: String,
    pub sprite: Arc<Sprite>,
    pub k: f64,
    pub width: f64,
    pub height: f64,
    pub pos: Pt,
    pub vx: f64,
    pub vy: f64,
    pub facing: f64,
    pub state: State,
    pub state_timer: f64,
    pub thrown: bool,
    menu_open: bool,

    ledge_id: Option<isize>,
    ledge_rect: Option<Rect>,
    climb_target: Option<(isize, f64)>,
    launch_vy: f64,
    pull_from: f64,
    pull_to: f64,
    pull_t: f64,

    drag_offset: Pt,
    drag_moved: bool,
    drag_history: Vec<(Pt, f64)>,
    drag_time: f64,
    pub dragging: bool,

    under_id: Option<isize>,
    under_rect: Option<Rect>,
    under_x: f64,
    grab_from: f64,
    soft_drop: bool,

    sit_drop: f64,
    sit_forced: bool,
    crash_play: f64,
    fall_top: f64,
    wall_side: f64,

    animation: String,
    anim_speed: f64,
    anim_loops: bool,
    anim_time: f64,
    time: f64,
    pub squash_x: f64,
    pub squash_y: f64,
    pub heart_timer: f64,
    height_above_ground: f64,
    mirrored: bool,
    shown_frame: Option<usize>,
    shown_tag: String,
    prev_frame: Option<usize>,
    blend: f64,
    blend_speed: f64,

    pub fade: Option<f64>,
    pub ghost: f64,
    special: Option<&'static SpecialAction>,
    pub paused: bool,
    rng: Rng,
}

const GRAVITY: f64 = 1800.0;
const GHOST_ALPHA: f64 = 0.25;
const CRASH_SPEED: f64 = 1100.0;
const CRASH_HEIGHT: f64 = 300.0;
const CHASE_BOOST: f64 = 1.4;
const SINK: f64 = 3.0;
const BASE_Y: f64 = 8.0;
const SMOOTH_TAGS: [&str; 6] = ["LieDown", "SleepLie", "WakeUp", "Recover", "Crash", "Dizzy"];

impl Pet {
    pub fn new(character: &str, sprite: Arc<Sprite>, env: &Env, feet_at: Option<Pt>, seed: u64) -> Pet {
        let mut rng = Rng::new(seed);
        let first = env.monitors.first().copied().unwrap_or(Monitor {
            frame: Rect::new(0.0, -1080.0, 1920.0, 1080.0),
            work: Rect::new(0.0, -1040.0, 1920.0, 1040.0),
            scale: 1.0,
        });
        let start_monitor = feet_at.and_then(|p| env.monitor_containing(p).copied()).unwrap_or(first);
        let mut pet = Pet {
            character: character.to_string(),
            sprite,
            k: start_monitor.scale,
            width: 0.0,
            height: 0.0,
            pos: Pt::default(),
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            state: Falling,
            state_timer: 2.0,
            thrown: false,
            menu_open: false,
            ledge_id: None,
            ledge_rect: None,
            climb_target: None,
            launch_vy: 560.0 * start_monitor.scale,
            pull_from: 0.0,
            pull_to: 0.0,
            pull_t: 0.0,
            drag_offset: Pt::default(),
            drag_moved: false,
            drag_history: Vec::new(),
            drag_time: 0.0,
            dragging: false,
            under_id: None,
            under_rect: None,
            under_x: 0.0,
            grab_from: 0.0,
            soft_drop: false,
            sit_drop: 0.0,
            sit_forced: false,
            crash_play: 1.0,
            fall_top: 0.0,
            wall_side: 0.0,
            animation: String::new(),
            anim_speed: 1.0,
            anim_loops: true,
            anim_time: 0.0,
            time: 0.0,
            squash_x: 1.0,
            squash_y: 1.0,
            heart_timer: 0.0,
            height_above_ground: 0.0,
            mirrored: false,
            shown_frame: None,
            shown_tag: String::new(),
            prev_frame: None,
            blend: 1.0,
            blend_speed: 1.0,
            fade: None,
            ghost: 1.0,
            special: None,
            paused: false,
            rng: Rng::new(0),
        };
        pet.animation = pet.idle_tag().to_string();
        pet.update_size();
        let work = start_monitor.work;
        pet.pos = match feet_at {
            Some(f) => Pt::new(f.x - pet.width / 2.0, f.y),
            None => Pt::new(rng.range(work.min_x(), (work.max_x() - pet.width).max(work.min_x())), work.max_y() - pet.height),
        };
        pet.fall_top = pet.pos.y;
        pet.rng = rng;
        pet
    }


    pub fn character_height(&self) -> f64 {
        140.0 * self.k * (self.sprite.info.stand_height as f64 / 172.0).min(1.0)
    }
    pub fn sprite_scale(&self) -> f64 {
        self.character_height() / self.sprite.info.stand_height as f64
    }
    fn base_y(&self) -> f64 {
        BASE_Y * self.k
    }
    pub fn foot_y(&self) -> f64 {
        self.base_y() + self.sprite.info.foot_pad() as f64 * self.sprite_scale()
    }
    pub fn sprite_rect(&self) -> Rect {
        let s = self.sprite_scale();
        let w = self.sprite.info.cell_width as f64 * s;
        let h = self.sprite.info.cell_height as f64 * s;
        Rect::new((self.width - w) / 2.0, self.base_y(), w, h)
    }
    fn update_size(&mut self) {
        let s = self.sprite_scale();
        self.width = (self.sprite.info.cell_width as f64 * s + 40.0 * self.k).ceil();
        self.height = (self.sprite.info.cell_height as f64 * s + self.base_y() + 40.0 * self.k).ceil();
    }
    fn top_offset_frame(&self, f: usize) -> f64 {
        self.sprite_rect().max_y() - self.sprite.frame_top[f] as f64 * self.sprite_scale()
    }
    fn top_offset(&self, tag: &str) -> f64 {
        self.top_offset_frame(self.sprite.tag(tag).map_or(0, |t| t.from))
    }
    pub fn head_top(&self) -> f64 {
        self.top_offset_frame(self.current_frame())
    }

    pub fn current_frame(&self) -> usize {
        let Some(tag) = self.sprite.tag(&self.animation) else { return 0 };
        let count = tag.to - tag.from + 1;
        let step = (self.anim_time * 1000.0 / tag.duration as f64).max(0.0) as usize;
        tag.from + if self.anim_loops { step % count } else { step.min(count - 1) }
    }

    fn play(&mut self, name: &str, speed: f64, looping: bool) {
        self.anim_speed = speed;
        self.anim_loops = looping;
        if self.animation != name {
            self.animation = name.to_string();
            self.anim_time = 0.0;
        }
    }

    fn advance(&mut self, dt: f64) {
        let f = self.current_frame();
        if self.shown_frame != Some(f) {
            let smooth = SMOOTH_TAGS.contains(&self.animation.as_str()) || SMOOTH_TAGS.contains(&self.shown_tag.as_str());
            if let (Some(shown), true) = (self.shown_frame, smooth) {
                self.prev_frame = Some(shown);
                self.blend = 0.0;
                let ms = self.sprite.tag(&self.animation).map_or(200, |t| t.duration) as f64 / 1000.0 / self.anim_speed.max(0.1);
                self.blend_speed = 1.0 / if self.animation == "SleepLie" { 0.5 } else { (ms * 0.8).min(0.16) };
                if ["LieDown", "SleepLie", "WakeUp"].contains(&self.animation.as_str()) {
                    self.squash_y = self.squash_y.min(0.96);
                    self.squash_x = self.squash_x.max(1.03);
                }
            } else {
                self.blend = 1.0;
            }
            self.shown_frame = Some(f);
            self.shown_tag = self.animation.clone();
        }
        if self.blend < 1.0 {
            self.blend = (self.blend + dt * self.blend_speed).min(1.0);
        }
    }

    pub fn is_over_character(&self, local: Pt) -> bool {
        let r = self.sprite_rect();
        let s = self.sprite_scale();
        let mut x = ((local.x - r.min_x()) / s).floor() as i64;
        if self.mirrored {
            x = self.sprite.info.cell_width as i64 - 1 - x;
        }
        let y = ((r.max_y() - local.y) / s).floor() as i64;
        self.sprite.is_opaque(self.current_frame(), x, y)
    }


    pub fn has(&self, tag: &str) -> bool {
        self.sprite.has(tag)
    }
    fn idle_tag(&self) -> &'static str {
        if self.has("IdleFront") {
            "IdleFront"
        } else if self.facing > 0.0 {
            "IdleRight"
        } else {
            "IdleLeft"
        }
    }
    fn pick(&self, tags: &[&'static str]) -> &'static str {
        tags.iter().copied().find(|t| self.has(t)).unwrap_or_else(|| self.idle_tag())
    }

    pub fn center_x(&self) -> f64 {
        self.pos.x + self.width / 2.0
    }

    fn screen(&self, env: &Env) -> Monitor {
        let c = Pt::new(self.pos.x + self.width / 2.0, self.pos.y + self.height / 2.0);
        if let Some(m) = env.monitor_containing(c) {
            return *m;
        }
        env.monitors
            .iter()
            .copied()
            .min_by(|a, b| dist(a.frame, c).total_cmp(&dist(b.frame, c)))
            .unwrap_or(Monitor { frame: Rect::new(0.0, -1080.0, 1920.0, 1080.0), work: Rect::new(0.0, -1040.0, 1920.0, 1040.0), scale: 1.0 })
    }

    fn screen_ground(&self, env: &Env) -> f64 {
        self.screen(env).work.min_y() - self.foot_y() - SINK * self.k
    }
    fn stand_y(&self, top: f64) -> f64 {
        top - self.foot_y() - SINK * self.k
    }
    fn ground(&self, env: &Env) -> f64 {
        match self.ledge_rect {
            Some(r) if self.state != Hang && self.state != PullUp => self.stand_y(r.max_y()),
            _ => self.screen_ground(env),
        }
    }

    fn walk_range(&self, env: &Env) -> (f64, f64) {
        let k = self.k;
        if let Some(r) = self.ledge_rect {
            let lo = r.min_x() + 30.0 * k - self.width / 2.0;
            return (lo, lo.max(r.max_x() - 30.0 * k - self.width / 2.0));
        }
        let b = self.screen(env).work;
        (b.min_x() - 10.0 * k, b.max_x() - self.width + 10.0 * k)
    }

    fn walk_speed(&self) -> f64 {
        self.sprite.info.walk_speed * self.sprite_scale()
    }

    fn x_touching_wall(&self, env: &Env, side: f64, tag: &str, frame: usize) -> f64 {
        let b = self.screen(env).work;
        let f = self.sprite.tag(tag).map_or(0, |t| (t.from + frame).min(t.to));
        let r = self.sprite_rect();
        let s = self.sprite_scale();
        if side < 0.0 {
            b.min_x() - (r.min_x() + self.sprite.frame_left[f] as f64 * s)
        } else {
            b.max_x() - (r.min_x() + (self.sprite.frame_right[f] + 1) as f64 * s)
        }
    }

    fn can_hang(&self, env: &Env, l: &Ledge, x: f64) -> bool {
        let k = self.k;
        if !(x > l.rect.min_x() + 30.0 * k && x < l.rect.max_x() - 30.0 * k) {
            return false;
        }
        let p = Pt::new(x, l.top() - 4.0);
        match env.monitor_containing(p) {
            Some(s) if l.top() - s.work.min_y() > self.character_height() * 1.2 => env.top_visible(l, x),
            _ => false,
        }
    }

    fn can_stand(&self, env: &Env, l: &Ledge, x: f64) -> bool {
        if !self.can_hang(env, l, x) {
            return false;
        }
        match env.monitor_containing(Pt::new(x, l.top() - 4.0)) {
            Some(s) => l.top() + self.character_height() + 10.0 * self.k < s.work.max_y(),
            None => false,
        }
    }

    fn can_hang_under(&self, env: &Env, l: &Ledge, x: f64, from_feet: Option<f64>) -> bool {
        let k = self.k;
        if !(x > l.rect.min_x() + 40.0 * k && x < l.rect.max_x() - 40.0 * k) {
            return false;
        }
        let p = Pt::new(x, l.rect.min_y() + 4.0);
        for w in env.windows {
            if w.id == l.id {
                break;
            }
            if w.rect.contains(p) {
                return false;
            }
        }
        let Some(feet) = from_feet else { return true };
        let gap = l.rect.min_y() - feet;
        gap > self.character_height() + 15.0 * k && gap < self.character_height() + 400.0 * k
    }

    fn enter(&mut self, s: State, tag: &str, extra: f64) {
        self.state = s;
        self.state_timer = self.sprite.length(tag) + extra;
    }

    fn become_idle(&mut self, lo: f64, hi: f64) {
        self.state = Idle;
        self.state_timer = self.rng.range(lo, hi);
    }

    fn leave_ledge(&mut self) {
        self.ledge_id = None;
        self.ledge_rect = None;
    }

    fn drop_off(&mut self) {
        self.leave_ledge();
        self.thrown = false;
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = Falling;
    }

    fn choose_next_action(&mut self, env: &Env) {
        let r = self.rng.next();
        if r < 0.40 {
            self.state = Walk;
            self.facing = if self.rng.coin() { 1.0 } else { -1.0 };
            self.state_timer = self.rng.range(3.0, 7.0);
        } else if r < 0.55 {
            if !self.start_climb(env) && !self.start_hang_under(env) {
                self.state = Chase;
                self.state_timer = self.rng.range(4.0, 8.0);
            }
        } else if r < 0.67 {
            self.state = Chase;
            self.state_timer = self.rng.range(4.0, 8.0);
        } else if r < 0.86 {
            self.become_idle(2.0, 5.0);
        } else if self.has("SitDown") {
            self.sit(false);
        } else if self.has("LieDown") {
            self.lie_down();
        } else {
            self.become_idle(2.0, 5.0);
        }
    }

    fn start_climb(&mut self, env: &Env) -> bool {
        if !self.has("Hang") {
            return false;
        }
        let k = self.k;
        let feet = self.pos.y + self.foot_y();
        let (lo, hi) = self.walk_range(env);
        let (lo, hi) = (lo + self.width / 2.0, hi + self.width / 2.0);
        let mut options = Vec::new();
        for l in env.windows {
            if Some(l.id) == self.ledge_id || l.top() - feet <= 80.0 * k {
                continue;
            }
            let a = (l.rect.min_x() + 50.0 * k).max(lo);
            let b = (l.rect.max_x() - 50.0 * k).min(hi);
            if a >= b {
                continue;
            }
            let x = self.center_x().clamp(a, b);
            if self.can_hang(env, l, x) {
                options.push((l.id, x));
            }
        }
        let Some(&pick) = self.rng.pick(&options) else { return false };
        self.climb_target = Some(pick);
        self.state = GoClimb;
        self.state_timer = 12.0;
        true
    }

    fn start_hang_under(&mut self, env: &Env) -> bool {
        if !self.has("HangGrab") || !self.has("HangUnder") {
            return false;
        }
        let k = self.k;
        let feet = self.pos.y + self.foot_y();
        let (lo, hi) = self.walk_range(env);
        let (lo, hi) = (lo + self.width / 2.0, hi + self.width / 2.0);
        let mut options = Vec::new();
        for l in env.windows {
            if Some(l.id) == self.ledge_id {
                continue;
            }
            let a = (l.rect.min_x() + 60.0 * k).max(lo);
            let b = (l.rect.max_x() - 60.0 * k).min(hi);
            if a >= b {
                continue;
            }
            let x = self.center_x().clamp(a, b);
            if self.can_hang_under(env, l, x, Some(feet)) {
                options.push((*l, x));
            }
        }
        let Some(&(l, x)) = self.rng.pick(&options) else { return false };
        self.under_id = Some(l.id);
        self.under_rect = Some(l.rect);
        self.under_x = x;
        self.climb_target = None;
        self.state = GoUnder;
        self.state_timer = 12.0;
        true
    }

    pub fn let_go(&mut self) {
        self.under_id = None;
        self.under_rect = None;
        self.thrown = false;
        self.soft_drop = true;
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = Falling;
    }

    fn hang_under_y(&self, edge: f64) -> f64 {
        match self.sprite.tag("HangUnder") {
            Some(t) => edge + 4.0 * self.k - self.top_offset_frame(t.from),
            None => self.pos.y,
        }
    }

    fn hang(&mut self, l: &Ledge) {
        self.state = Hang;
        self.ledge_id = Some(l.id);
        self.ledge_rect = Some(l.rect);
        self.vx = 0.0;
        self.vy = 0.0;
        self.thrown = false;
        self.play("Hang", 1.0, true);
        self.pos.y = l.top() + 5.0 * self.k - self.top_offset("Hang");
        self.state_timer = self.rng.range(1.5, 3.5);
        self.squash_y = 0.95;
    }

    pub fn set_menu_open(&mut self, open: bool) {
        self.menu_open = open;
        if open && matches!(self.state, Walk | Chase | GoClimb) {
            self.become_idle(1.0, 2.0);
        }
    }

    fn update_scale(&mut self, env: &Env) {
        let k = self.screen(env).scale;
        if (k - self.k).abs() < 0.001 {
            return;
        }
        let (cx, feet) = (self.center_x(), self.pos.y + self.foot_y());
        let ratio = k / self.k;
        self.k = k;
        self.launch_vy *= ratio;
        self.update_size();
        self.pos = Pt::new(cx - self.width / 2.0, feet - self.foot_y());
    }


    pub fn tick(&mut self, dt: f64, env: &Env) {
        let dt = dt.min(1.0 / 20.0);
        self.time += dt;
        if let Some(f) = self.fade.as_mut() {
            *f -= dt;
        }
        if self.state != Dragged {
            self.update_scale(env);
        }
        let k = self.k;
        let (min_x, max_x) = self.walk_range(env);

        if self.heart_timer > 0.0 {
            self.heart_timer -= dt;
        }
        self.fall_top = if self.state == Falling { self.fall_top.max(self.pos.y) } else { self.pos.y };
        if self.menu_open && self.state == Idle {
            self.state_timer = self.state_timer.max(0.5);
        }

        if let (Some(id), true) = (self.ledge_id, self.state != Falling && self.state != Dragged) {
            let hanging = matches!(self.state, Hang | PullUp);
            match env.ledge(id) {
                Some(l) if if hanging { self.can_hang(env, &l, self.center_x()) } else { self.can_stand(env, &l, self.center_x()) } => {
                    if let Some(old) = self.ledge_rect {
                        let (dx, dy) = (l.rect.min_x() - old.min_x(), l.top() - old.max_y());
                        self.pos.x += dx;
                        self.pos.y += dy;
                        self.pull_from += dy;
                        self.pull_to += dy;
                    }
                    self.ledge_rect = Some(l.rect);
                }
                _ => self.drop_off(),
            }
        }

        if matches!(self.state, GoUnder | GrabUnder | HangUnder) {
            let at = if self.state == GoUnder { self.under_x } else { self.center_x() };
            match self.under_id.and_then(|id| env.ledge(id)) {
                Some(l) if self.can_hang_under(env, &l, at, None) => {
                    if let Some(old) = self.under_rect {
                        let (dx, dy) = (l.rect.min_x() - old.min_x(), l.rect.min_y() - old.min_y());
                        self.under_x += dx;
                        if self.state != GoUnder {
                            self.pos.x += dx;
                            self.pos.y += dy;
                        }
                    }
                    self.under_rect = Some(l.rect);
                }
                _ => {
                    if self.state == HangUnder || (self.state == GrabUnder && self.ledge_id.is_none() && self.pos.y > self.ground(env) + 1.0) {
                        self.let_go();
                    } else {
                        self.under_id = None;
                        self.under_rect = None;
                        self.become_idle(1.0, 2.0);
                    }
                }
            }
        } else if self.under_id.is_some() {
            self.under_id = None;
            self.under_rect = None;
        }

        let start_x = self.pos.x;
        match self.state {
            Idle => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.choose_next_action(env);
                }
            }

            GoUnder => match self.under_rect {
                None => self.become_idle(1.0, 2.0),
                Some(r) => {
                    let dx = self.under_x - self.center_x();
                    if dx.abs() > 6.0 * k {
                        self.facing = dx.signum();
                        self.pos.x += self.facing * self.walk_speed() * dt;
                        self.state_timer -= dt;
                        if self.state_timer <= 0.0 {
                            self.under_id = None;
                            self.under_rect = None;
                            self.become_idle(1.0, 2.0);
                        }
                    } else {
                        let l = Ledge { id: self.under_id.unwrap_or(0), rect: r };
                        if self.can_hang_under(env, &l, self.center_x(), Some(self.pos.y + self.foot_y())) {
                            self.grab_from = self.pos.y;
                            self.enter(GrabUnder, "HangGrab", 0.0);
                        } else {
                            self.under_id = None;
                            self.under_rect = None;
                            self.become_idle(1.0, 2.0);
                        }
                    }
                }
            },

            GrabUnder => {
                match (self.under_rect, self.sprite.tag("HangGrab").cloned()) {
                    (Some(r), Some(t)) => {
                        let frame_time = t.duration as f64 / 1000.0;
                        let elapsed = if self.animation == "HangGrab" { self.anim_time } else { 0.0 };
                        let target = self.hang_under_y(r.min_y());
                        let rise_frames = 3.0 + ((target - self.grab_from - 150.0 * k) / (80.0 * k)).clamp(0.0, 3.0);
                        let rise = ((elapsed - 11.0 * frame_time) / (rise_frames * frame_time)).clamp(0.0, 1.0);
                        if rise > 0.0 && self.ledge_id.is_some() {
                            self.leave_ledge();
                        }
                        self.pos.y = self.grab_from + (target - self.grab_from) * ease(rise);
                        self.state_timer -= dt;
                        if self.state_timer <= 0.0 {
                            self.state = HangUnder;
                            self.state_timer = self.rng.range(3.0, 7.0);
                        }
                    }
                    _ => self.let_go(),
                }
            }

            HangUnder => {
                if let Some(r) = self.under_rect {
                    self.pos.y = self.hang_under_y(r.min_y());
                }
                self.state_timer -= dt;
                if self.menu_open {
                    self.state_timer = self.state_timer.max(0.5);
                }
                if self.state_timer <= 0.0 {
                    self.let_go();
                }
            }

            Walk => {
                self.pos.x += self.facing * self.walk_speed() * dt;
                let bump_tag = if self.facing < 0.0 { "WallBumpLeft" } else { "WallBumpRight" };
                let mut bumped = false;
                if self.ledge_id.is_none() && self.has(bump_tag) {
                    let limit = self.x_touching_wall(env, self.facing, bump_tag, 0);
                    if (self.facing < 0.0 && self.pos.x <= limit) || (self.facing > 0.0 && self.pos.x >= limit) {
                        self.pos.x = limit;
                        self.enter(WallBump, bump_tag, 0.0);
                        bumped = true;
                    }
                } else if self.pos.x < min_x || self.pos.x > max_x {
                    if self.ledge_id.is_some() && self.rng.coin() {
                        self.leave_ledge();
                        self.vx = self.facing * self.walk_speed() * 1.5;
                        self.vy = 300.0 * k;
                        self.state = Falling;
                    } else {
                        self.pos.x = self.pos.x.clamp(min_x, max_x);
                        self.facing = -self.facing;
                    }
                }
                if !bumped {
                    self.state_timer -= dt;
                    if self.state_timer <= 0.0 && self.state == Walk {
                        self.choose_next_action(env);
                    }
                }
            }

            Chase => {
                let mouse_x = env.mouse.x - self.width / 2.0;
                let dx = mouse_x.clamp(min_x, max_x) - self.pos.x;
                if dx.abs() > 8.0 * k {
                    self.facing = dx.signum();
                    self.pos.x += self.facing * self.walk_speed() * CHASE_BOOST * dt;
                    self.pos.x = self.pos.x.clamp(min_x, max_x);
                    self.state_timer -= dt;
                    if self.state_timer <= 0.0 {
                        self.choose_next_action(env);
                    }
                } else if (mouse_x - self.pos.x).abs() <= 8.0 * k {
                    self.heart_timer = 1.5;
                    self.become_idle(2.0, 3.0);
                } else {
                    self.become_idle(1.0, 2.0);
                }
            }

            GoClimb => {
                let target = self.climb_target.and_then(|(id, x)| env.ledge(id).map(|l| (l, x)));
                match target {
                    Some((l, x)) if self.can_hang(env, &l, x) => {
                        let dx = x - self.center_x();
                        if dx.abs() > 6.0 * k {
                            self.facing = dx.signum();
                            self.pos.x += self.facing * self.walk_speed() * dt;
                            self.state_timer -= dt;
                            if self.state_timer <= 0.0 {
                                self.climb_target = None;
                                self.become_idle(1.0, 2.0);
                            }
                        } else {
                            let reach = l.top() + 14.0 * k - (self.pos.y + self.top_offset("JumpUp"));
                            self.launch_vy = (2.0 * GRAVITY * k * reach.max(40.0 * k)).sqrt();
                            self.climb_target = None;
                            self.state = JumpPrep;
                            self.state_timer = if self.has("JumpPrep") { self.sprite.length("JumpPrep") } else { 0.3 };
                        }
                    }
                    _ => {
                        self.climb_target = None;
                        self.become_idle(1.0, 2.0);
                    }
                }
            }

            Petted | Landing => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.become_idle(1.0, 3.0);
                }
            }

            Dragged => self.drag_time += dt,

            JumpPrep => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.vy = self.launch_vy;
                    self.launch_vy = 560.0 * k;
                    self.leave_ledge();
                    self.state = Falling;
                }
            }

            Hang => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    if let Some(l) = self.ledge_id.and_then(|id| env.ledge(id)) {
                        if self.can_stand(env, &l, self.center_x()) {
                            self.pull_from = self.pos.y;
                            self.pull_to = self.stand_y(l.top());
                            self.pull_t = 0.0;
                            self.state = PullUp;
                        } else {
                            self.leave_ledge();
                            self.vx = 0.0;
                            self.vy = 0.0;
                            self.state = Falling;
                        }
                    }
                }
            }

            PullUp => {
                self.pull_t = (self.pull_t + dt / 0.45).min(1.0);
                self.pos.y = self.pull_from + (self.pull_to - self.pull_from) * ease(self.pull_t);
                if self.pull_t >= 1.0 {
                    self.squash_y = 0.92;
                    self.squash_x = 1.05;
                    let tag = self.pick(&["JumpLand"]);
                    self.enter(Landing, tag, 0.0);
                }
            }

            WallBump => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.facing = -self.facing;
                    self.become_idle(1.0, 2.0);
                }
            }

            WallHit => {
                self.pos.y = (self.pos.y - 80.0 * k * dt).max(self.screen_ground(env));
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.vx = -self.wall_side * 60.0 * k;
                    self.vy = 0.0;
                    self.thrown = false;
                    self.state = Falling;
                }
            }

            Crash => {
                self.crash_play = (self.crash_play - dt * 1.6).max(0.8);
                if self.animation == "Crash" && self.anim_time >= self.sprite.length("Crash") + 0.12 {
                    self.state = Dizzy;
                    self.state_timer = self.sprite.info.dizzy_hold.unwrap_or(1.8);
                }
            }

            Dizzy => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.enter(Recover, "Recover", 0.1);
                }
            }

            Recover | WakeUp => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.become_idle(1.0, 2.0);
                }
            }

            SitDown => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.state = Sitting;
                    self.state_timer = self.rng.range(6.0, 15.0);
                }
            }

            Sitting => {
                self.state_timer -= dt;
                if self.menu_open || self.sit_forced {
                    self.state_timer = self.state_timer.max(0.5);
                }
                if self.state_timer <= 0.0 {
                    self.stand_up();
                }
            }

            SitUp => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.become_idle(1.0, 3.0);
                }
            }

            LyingDown => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.state = Sleep;
                    self.state_timer = self.rng.range(10.0, 20.0);
                }
            }

            Sleep => {
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.wake_up();
                }
            }

            Special => match self.special {
                Some(a) => (a.tick)(self, dt, min_x, max_x),
                None => self.become_idle(1.0, 3.0),
            },

            Falling => self.tick_falling(dt, env),
        }
        self.avoid_field(env, start_x);

        self.update_animation(dt);

        if matches!(self.state, SitDown | Sitting | SitUp) {
            let mut target = 0.0;
            if self.ledge_id.is_some() {
                let depth = self.sprite.seat_depth * self.sprite_scale();
                let progress = |pet: &Pet, tag: &str| -> Option<f64> {
                    (pet.animation == tag).then(|| (pet.anim_time / pet.sprite.length(tag).max(0.01)).min(1.0))
                };
                target = match self.state {
                    SitDown => progress(self, "SitDown").map_or(self.sit_drop, |p| depth * p),
                    SitUp => progress(self, "SitUp").map_or(self.sit_drop, |p| depth * (1.0 - p)),
                    _ => depth,
                };
            }
            self.pos.y -= target - self.sit_drop;
            self.sit_drop = target;
        } else if self.sit_drop != 0.0 {
            if self.state != Dragged && self.state != Falling {
                self.pos.y += self.sit_drop;
            }
            self.sit_drop = 0.0;
        }

        self.height_above_ground = self.pos.y - self.ground(env);

        let over = env.field.map_or(true, |f| f.grow(10.0 * self.k).intersects(&self.body_at(self.pos.x)));
        let target = if env.typing && over { GHOST_ALPHA } else { 1.0 };
        self.ghost += (target - self.ghost) * (dt * 8.0).min(1.0);
        if (self.ghost - target).abs() < 0.01 {
            self.ghost = target;
        }
    }

    fn body_at(&self, x: f64) -> Rect {
        let r = self.sprite_rect();
        Rect::new(x + r.x, self.pos.y + r.y, r.w, r.h)
    }

    fn avoid_field(&mut self, env: &Env, start_x: f64) {
        let Some(f) = env.field else { return };
        let moving_special = self.state == Special && self.special.is_some_and(|a| a.moves);
        if !matches!(self.state, Idle | Walk | Chase) && !moving_special {
            return;
        }
        let zone = f.grow(10.0 * self.k);
        let now = self.body_at(self.pos.x);
        if !zone.intersects(&now) {
            return;
        }
        let away = if now.mid_x() < zone.mid_x() { -1.0 } else { 1.0 };
        if !zone.intersects(&self.body_at(start_x)) {
            self.pos.x = start_x;
            if self.state == Walk {
                self.facing = away;
            } else {
                self.become_idle(1.0, 2.0);
            }
        } else if self.state != Walk || self.facing != away {
            self.state = Walk;
            self.facing = away;
            self.state_timer = 4.0;
        }
    }

    fn tick_falling(&mut self, dt: f64, env: &Env) {
        let k = self.k;
        let prev_y = self.pos.y;
        self.vy -= GRAVITY * k * dt;
        self.pos.x += self.vx * dt;
        self.pos.y += self.vy * dt;
        self.vx *= 1.0 - 0.5 * dt;
        let b = self.screen(env).work;

        for side in [-1.0, 1.0] {
            let tag = if side < 0.0 { "WallHitLeft" } else { "WallHitRight" };
            if !self.thrown || !self.has(tag) || self.vx * side <= 500.0 * k {
                continue;
            }
            let limit = self.x_touching_wall(env, side, tag, 6);
            let threshold = if side < 0.0 { limit.max(b.min_x() - 10.0 * k) } else { limit.min(b.max_x() - self.width + 10.0 * k) };
            if (side < 0.0 && self.pos.x <= threshold) || (side > 0.0 && self.pos.x >= threshold) {
                self.pos.x = limit;
                self.vx = 0.0;
                self.vy = 0.0;
                self.wall_side = side;
                self.squash_x = 0.85;
                self.squash_y = 1.08;
                self.enter(WallHit, tag, 0.0);
                return;
            }
        }
        if self.pos.x < b.min_x() - 10.0 * k {
            self.pos.x = b.min_x() - 10.0 * k;
            self.vx = self.vx.abs() * 0.6;
        }
        if self.pos.x > b.max_x() - self.width + 10.0 * k {
            self.pos.x = b.max_x() - self.width + 10.0 * k;
            self.vx = -self.vx.abs() * 0.6;
        }
        if self.pos.y > b.max_y() - self.height {
            self.pos.y = b.max_y() - self.height;
            self.vy = -self.vy.abs() * 0.5;
        }

        if self.vy > 0.0 && self.has("Hang") {
            let top = self.top_offset(&self.animation.clone());
            let cx = self.center_x();
            let hit = env.windows.iter().copied().find(|l| {
                self.can_hang(env, l, cx) && prev_y + top < l.top() && self.pos.y + top >= l.top()
            });
            if let Some(l) = hit {
                self.hang(&l);
                return;
            }
        }

        let mut floor = self.screen_ground(env);
        let mut floor_ledge: Option<Ledge> = None;
        if self.vy <= 0.0 {
            for l in env.windows {
                if !self.can_stand(env, l, self.center_x()) {
                    continue;
                }
                let y = self.stand_y(l.top());
                if prev_y >= y - 0.5 && self.pos.y <= y && y > floor {
                    floor = y;
                    floor_ledge = Some(*l);
                }
            }
        }
        if self.pos.y <= floor {
            self.pos.y = floor;
            let limit = CRASH_HEIGHT * k * if self.soft_drop { 2.0 } else { 1.0 };
            if self.has("Crash") && ((self.thrown && self.vy < -CRASH_SPEED * k) || self.fall_top - floor > limit) {
                self.soft_drop = false;
                self.crash_play = (-self.vy / (1200.0 * k)).clamp(1.0, 1.4);
                self.thrown = false;
                self.vx = 0.0;
                self.vy = 0.0;
                self.squash_y = 0.85;
                self.squash_x = 1.1;
                self.ledge_id = floor_ledge.map(|l| l.id);
                self.ledge_rect = floor_ledge.map(|l| l.rect);
                self.enter(Crash, "Crash", 0.0);
            } else if self.vy < -350.0 * k {
                self.squash_y = 0.8;
                self.squash_x = 1.15;
                self.vy = -self.vy * 0.4;
                self.vx *= 0.7;
            } else {
                self.thrown = false;
                self.vy = 0.0;
                self.vx = 0.0;
                self.squash_y = 0.92;
                self.squash_x = 1.05;
                self.ledge_id = floor_ledge.map(|l| l.id);
                self.ledge_rect = floor_ledge.map(|l| l.rect);
                self.wall_side = 0.0;
                self.soft_drop = false;
                let tag = self.pick(&["JumpLand"]);
                self.enter(Landing, tag, 0.0);
            }
        }
    }

    fn update_animation(&mut self, dt: f64) {
        let walk = if self.facing > 0.0 { "MoveRight" } else { "MoveLeft" };
        match self.state {
            Walk | GoClimb => self.play(walk, 1.0, true),
            Chase => self.play(walk, CHASE_BOOST, true),
            Idle => self.play(self.idle_tag(), 1.0, true),
            Special => {
                if let Some(a) = self.special {
                    (a.play)(self);
                }
            }
            Petted => self.play(self.pick(&["Pat"]), 1.0, true),
            Dragged => {
                if self.has("ScruffLift") {
                    let lifting = self.drag_time < self.sprite.length("ScruffLift");
                    self.play(if lifting { "ScruffLift" } else { "ScruffHold" }, 1.0, !lifting);
                } else {
                    self.play(self.pick(&["Flail"]), 1.0, true);
                }
            }
            WallBump => self.play(if self.facing < 0.0 { "WallBumpLeft" } else { "WallBumpRight" }, 1.0, false),
            WallHit => self.play(if self.wall_side < 0.0 { "WallHitLeft" } else { "WallHitRight" }, 1.0, false),
            JumpPrep => self.play(self.pick(&["JumpPrep"]), 1.0, false),
            Falling => {
                if self.wall_side != 0.0 {
                    self.play(if self.wall_side < 0.0 { "WallDropLeft" } else { "WallDropRight" }, 1.0, true);
                } else if self.thrown {
                    let tag = if self.vy < -900.0 * self.k { self.pick(&["Brace", "Flail"]) } else { self.pick(&["Flail"]) };
                    self.play(tag, 1.0, true);
                } else if self.fall_top - self.pos.y > CRASH_HEIGHT * self.k * 0.5 && self.has("Brace") {
                    self.play("Brace", 1.0, true);
                } else {
                    let tag = if self.vy > 0.0 { self.pick(&["JumpUp"]) } else { self.pick(&["JumpAir"]) };
                    self.play(tag, 1.0, false);
                }
            }
            Hang => self.play("Hang", 1.0, true),
            GoUnder => self.play(walk, 1.0, true),
            GrabUnder => self.play("HangGrab", 1.0, false),
            HangUnder => self.play("HangUnder", 1.0, true),
            PullUp => self.play(self.pick(&["JumpUp"]), 1.0, true),
            Landing => self.play(self.pick(&["JumpLand"]), 1.0, false),
            Crash => self.play("Crash", self.crash_play, false),
            Dizzy => self.play("Dizzy", 1.0, true),
            Recover => self.play("Recover", 1.0, false),
            SitDown => self.play("SitDown", 1.0, false),
            Sitting => self.play("SitIdle", 1.0, true),
            SitUp => self.play("SitUp", 1.0, false),
            LyingDown => self.play("LieDown", 1.0, false),
            Sleep => self.play("SleepLie", 1.0, true),
            WakeUp => self.play("WakeUp", 1.0, false),
        }
        self.anim_time += dt * self.anim_speed;
        self.advance(dt);
        self.mirrored = matches!(self.state, LyingDown | Sleep | WakeUp) && self.facing < 0.0;

        let r = (dt * 10.0).min(1.0);
        self.squash_x += (1.0 - self.squash_x) * r;
        self.squash_y += (1.0 - self.squash_y) * r;
        if self.state == Sleep {
            let breath = (self.time * 1.6).sin();
            self.squash_y = 1.0 + 0.018 * breath;
            self.squash_x = 1.0 - 0.006 * breath;
        }
    }


    pub fn mouse_down(&mut self, m: Pt, now: f64) {
        self.drag_offset = Pt::new(m.x - self.pos.x, m.y - self.pos.y);
        self.drag_moved = false;
        self.dragging = true;
        self.drag_history = vec![(m, now)];
    }

    pub fn mouse_dragged(&mut self, m: Pt, now: f64) {
        if !self.dragging {
            return;
        }
        if !self.drag_moved {
            let first = self.drag_history.first().map_or(m, |h| h.0);
            if (m.x - first.x).abs() < 3.0 && (m.y - first.y).abs() < 3.0 {
                return;
            }
            self.drag_moved = true;
            self.leave_ledge();
            self.climb_target = None;
            self.state = Dragged;
            self.drag_time = 0.0;
            self.wall_side = 0.0;
        }
        self.pos = Pt::new(m.x - self.drag_offset.x, m.y - self.drag_offset.y);
        self.drag_history.push((m, now));
        if self.drag_history.len() > 6 {
            self.drag_history.remove(0);
        }
    }

    pub fn mouse_up(&mut self, env: &Env) {
        if !self.dragging {
            return;
        }
        let was_drag = self.drag_moved;
        self.dragging = false;
        let k = self.k;
        if was_drag {
            let hands = self.pos.y + self.head_top();
            let cx = self.center_x();
            if self.has("Hang") {
                if let Some(l) = env.windows.iter().copied().find(|l| self.can_hang(env, l, cx) && (hands - l.top()).abs() < 30.0 * k) {
                    self.hang(&l);
                    return;
                }
            }
            if self.has("HangUnder") {
                if let Some(l) = env.windows.iter().copied().find(|l| self.can_hang_under(env, l, cx, None) && (hands - l.rect.min_y()).abs() < 30.0 * k) {
                    self.under_id = Some(l.id);
                    self.under_rect = Some(l.rect);
                    self.under_x = cx;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.thrown = false;
                    self.pos.y = self.hang_under_y(l.rect.min_y());
                    self.state = HangUnder;
                    self.state_timer = self.rng.range(3.0, 7.0);
                    return;
                }
            }
            match (self.drag_history.first(), self.drag_history.last()) {
                (Some(&(p0, t0)), Some(&(p1, t1))) if t1 - t0 > 0.001 => {
                    let t = t1 - t0;
                    let lim = 2500.0 * k;
                    self.vx = ((p1.x - p0.x) / t).clamp(-lim, lim);
                    self.vy = ((p1.y - p0.y) / t).clamp(-lim, lim);
                }
                _ => {
                    self.vx = 0.0;
                    self.vy = 0.0;
                }
            }
            self.thrown = true;
            self.state = Falling;
        } else if matches!(self.state, Sleep | LyingDown) {
            self.wake_up();
        } else if self.state == Sitting {
            self.stand_up();
        } else if self.state == HangUnder {
            self.let_go();
        } else if self.has("Pat") {
            if self.can_act() {
                self.pat(self.sprite.length("Pat"));
            }
        } else {
            self.jump();
        }
    }


    pub fn start_special(&mut self, a: &'static SpecialAction, mouse: Pt) {
        if !self.has(a.tag) || !(self.can_act() || self.state == Special) {
            return;
        }
        self.special = Some(a);
        (a.start)(self, mouse);
        self.anim_time = 0.0;
    }


    #[allow(dead_code)]
    pub fn is_free(&self) -> bool {
        !self.paused
            && !self.menu_open
            && self.fade.is_none()
            && (matches!(self.state, Idle | Walk | Chase) || (self.state == Sitting && !self.sit_forced && self.ledge_id.is_none()))
    }

    #[allow(dead_code)]
    pub fn same_ground(&self, o: &Pet) -> bool {
        self.ledge_id == o.ledge_id && (self.pos.y - o.pos.y).abs() < 2.0 * self.k
    }

    #[allow(dead_code)]
    pub fn walk_toward(&mut self, x: f64) {
        self.state = Walk;
        self.facing = if x > self.center_x() { 1.0 } else { -1.0 };
        self.state_timer = 5.0;
    }

    #[allow(dead_code)]
    pub fn on_ledge(&self) -> bool {
        self.ledge_id.is_some()
    }

    #[allow(dead_code)]
    pub fn drop_down(&mut self) {
        self.drop_off();
    }

    #[allow(dead_code)]
    pub fn rest(&mut self, lo: f64, hi: f64) {
        self.become_idle(lo, hi);
    }

    #[allow(dead_code)]
    pub fn walk_bounds(&self, env: &Env) -> (f64, f64) {
        self.walk_range(env)
    }

    pub fn can_act(&self) -> bool {
        matches!(self.state, Idle | Walk | Chase | Petted | Landing | GoClimb | GoUnder)
    }

    pub fn is_seated(&self) -> bool {
        matches!(self.state, SitDown | Sitting)
    }

    pub fn pat(&mut self, seconds: f64) {
        self.state = Petted;
        self.state_timer = seconds;
        self.heart_timer = 1.5;
        self.vx = 0.0;
        self.climb_target = None;
    }

    pub fn jump(&mut self) {
        if !self.can_act() {
            return;
        }
        self.heart_timer = 1.5;
        self.vx = 0.0;
        self.climb_target = None;
        self.state = JumpPrep;
        self.state_timer = if self.has("JumpPrep") { self.sprite.length("JumpPrep") } else { 0.15 };
        if !self.has("JumpPrep") {
            self.squash_y = 0.85;
            self.squash_x = 1.08;
        }
    }

    pub fn climb(&mut self, env: &Env) -> bool {
        self.can_act() && self.start_climb(env)
    }

    pub fn hang_under_window(&mut self, env: &Env) -> bool {
        self.can_act() && self.start_hang_under(env)
    }

    pub fn sit(&mut self, forced: bool) {
        if !self.can_act() || !self.has("SitDown") {
            return;
        }
        self.sit_forced = forced;
        self.vx = 0.0;
        self.climb_target = None;
        self.enter(SitDown, "SitDown", 0.0);
    }

    pub fn stand_up(&mut self) {
        self.sit_forced = false;
        self.enter(SitUp, "SitUp", 0.0);
    }

    pub fn lie_down(&mut self) {
        if !self.can_act() || !self.has("LieDown") {
            return;
        }
        self.enter(LyingDown, "LieDown", 0.2);
    }

    pub fn wake_up(&mut self) {
        self.enter(WakeUp, "WakeUp", 0.2);
    }

    pub fn appear_from(&mut self, old: &Pet) {
        self.facing = old.facing;
        self.squash_y = 1.2;
        self.squash_x = 0.85;
        self.heart_timer = 1.5;
    }


    pub fn visual(&self) -> Visual {
        let k = self.k;
        let r = self.sprite_rect();
        let s = self.sprite_scale();
        let frame = self.current_frame();
        let mid_x = self.width / 2.0;

        let rotation = if self.state == Dragged && !self.has("ScruffHold") {
            ((self.time * 9.0).sin() * 0.1, r.h * 0.8)
        } else if self.state == Hang {
            ((self.time * 2.2).sin() * 0.05, r.h - self.sprite.frame_top[frame] as f64 * s)
        } else if self.state == Dizzy {
            ((self.time * 5.0).sin() * 0.04, 0.0)
        } else {
            (0.0, 0.0)
        };

        let shadow = if matches!(self.state, Dragged | Hang | PullUp | GrabUnder | HangUnder) {
            None
        } else {
            let sc = (1.0 - self.height_above_ground / (300.0 * k)).max(0.3);
            let wide = match self.state {
                Sleep | LyingDown | Crash | Dizzy => 1.6,
                SitDown | Sitting | SitUp => 1.2,
                _ => 1.0,
            };
            let y = self.foot_y() - 5.0 * k - self.height_above_ground.min(0.0);
            Some((mid_x, y, 30.0 * sc * wide * k, 4.5 * sc * k, 0.2 * sc))
        };

        let top = self.head_top();
        let heart = (self.heart_timer > 0.0).then(|| {
            let rise = (1.5 - self.heart_timer) * 20.0 * k;
            (mid_x - 36.0 * k, top - 8.0 * k + rise, 16.0 * k, self.heart_timer.min(1.0))
        });

        let zzz = if self.state == Sleep {
            (0..3)
                .map(|i| {
                    let t = (self.time * 0.6 + i as f64 / 3.0).rem_euclid(1.0);
                    (mid_x + 10.0 * k + t * 16.0 * k, top - 6.0 * k + t * 30.0 * k, (10.0 + t * 9.0) * k, 1.0 - t)
                })
                .collect()
        } else {
            Vec::new()
        };

        let prev = match (self.prev_frame, self.blend < 1.0) {
            (Some(p), true) => Some((p, ease(self.blend))),
            _ => None,
        };

        Visual {
            frame,
            prev,
            sprite_rect: r,
            squash_x: self.squash_x,
            squash_y: self.squash_y,
            mirrored: self.mirrored,
            rotation,
            shadow,
            heart,
            zzz,
            opacity: self.fade.map_or(1.0, |f| (f / 0.25).clamp(0.0, 1.0)) * self.ghost,
        }
    }

    pub fn start_fade(&mut self) {
        if self.fade.is_none() {
            self.fade = Some(0.25);
        }
    }

    pub fn faded_out(&self) -> bool {
        self.fade.is_some_and(|f| f <= 0.0)
    }

    pub fn state_name(&self) -> State {
        self.state
    }
}

fn dist(r: Rect, p: Pt) -> f64 {
    let dx = (r.min_x() - p.x).max(0.0).max(p.x - r.max_x());
    let dy = (r.min_y() - p.y).max(0.0).max(p.y - r.max_y());
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sprite() -> Arc<Sprite> {
        let json = std::fs::read("assets/main.json").unwrap();
        let png = std::fs::read("assets/main.png").unwrap();
        Arc::new(Sprite::load(&json, &png).unwrap())
    }

    fn monitor() -> Monitor {
        Monitor { frame: Rect::from_screen(0, 0, 1920, 1080), work: Rect::from_screen(0, 0, 1920, 1040), scale: 1.0 }
    }

    fn run(pet: &mut Pet, env: &Env, seconds: f64) {
        let steps = (seconds * 60.0) as usize;
        for _ in 0..steps {
            pet.tick(1.0 / 60.0, env);
        }
    }

    #[test]
    fn falls_onto_taskbar_and_stands() {
        let s = sprite();
        let mons = [monitor()];
        let env = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &env, None, 7);
        run(&mut pet, &env, 3.0);
        assert_ne!(pet.state, Falling);
        let feet = pet.pos.y + pet.foot_y();
        assert!((feet - (-1040.0 - SINK)).abs() < 0.01, "feet {feet}");
    }

    #[test]
    fn high_fall_crashes_and_low_fall_lands() {
        let s = sprite();
        let mons = [monitor()];
        let env = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s.clone(), &env, None, 1);
        let mut crashed = false;
        for _ in 0..240 {
            pet.tick(1.0 / 60.0, &env);
            crashed |= pet.state == Crash;
        }
        assert!(crashed);
        let ground = -1040.0 - SINK - pet.foot_y();
        let mut pet = Pet::new("main", s, &env, Some(Pt::new(500.0, ground + 50.0)), 1);
        pet.state = Falling;
        let mut crashed = false;
        for _ in 0..120 {
            pet.tick(1.0 / 60.0, &env);
            crashed |= pet.state == Crash;
        }
        assert!(!crashed);
    }

    #[test]
    fn forced_sit_stays_until_stand_up() {
        let s = sprite();
        let mons = [monitor()];
        let env = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &env, None, 3);
        run(&mut pet, &env, 4.0);
        pet.state = Idle;
        pet.sit(true);
        run(&mut pet, &env, 40.0);
        assert_eq!(pet.state, Sitting);
        pet.stand_up();
        run(&mut pet, &env, 3.0);
        assert!(!matches!(pet.state, Sitting | SitDown));
    }

    #[test]
    fn stands_on_window_and_sits_on_its_edge() {
        let s = sprite();
        let mons = [monitor()];
        let win = Ledge { id: 1, rect: Rect::from_screen(300, 500, 1300, 900) };
        let env = Env { monitors: &mons, windows: &[win], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &env, Some(Pt::new(800.0, -300.0)), 5);
        run(&mut pet, &env, 3.0);
        let top = win.top();
        let feet = pet.pos.y + pet.foot_y();
        assert!((feet - (top - SINK)).abs() < 0.01, "feet {feet} top {top}");
        pet.state = Idle;
        let before = pet.pos.y;
        pet.sit(true);
        run(&mut pet, &env, 3.0);
        let depth = pet.sprite.seat_depth * pet.sprite_scale();
        assert!((before - pet.pos.y - depth).abs() < 0.5);
        pet.stand_up();
        run(&mut pet, &env, 2.0);
        assert!((pet.pos.y - before).abs() < 0.01);
    }

    #[test]
    fn hangs_under_reachable_window() {
        let s = sprite();
        let mons = [monitor()];
        let mut pet_probe = Pet::new("main", s.clone(), &Env { monitors: &mons, windows: &[], mouse: Pt::default(), typing: false, field: None }, None, 1);
        run(&mut pet_probe, &Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None }, 3.0);
        let feet = pet_probe.pos.y + pet_probe.foot_y();
        let bottom = feet + pet_probe.character_height() + 100.0;
        let win = Ledge { id: 9, rect: Rect::new(200.0, bottom, 1400.0, 300.0) };
        let env = Env { monitors: &mons, windows: &[win], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = pet_probe;
        pet.state = Idle;
        assert!(pet.hang_under_window(&env));
        let mut hung = false;
        for _ in 0..(20 * 60) {
            pet.tick(1.0 / 60.0, &env);
            if pet.state == HangUnder {
                hung = true;
                let hands = pet.pos.y + pet.head_top();
                assert!((hands - (bottom + 4.0)).abs() < 1.0, "hands {hands} bottom {bottom}");
                break;
            }
        }
        assert!(hung);
    }

    #[test]
    fn click_without_drag_pats() {
        let s = sprite();
        let mons = [monitor()];
        let env = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &env, None, 2);
        run(&mut pet, &env, 3.0);
        pet.state = Idle;
        let m = Pt::new(pet.center_x(), pet.pos.y + 50.0);
        pet.mouse_down(m, 0.0);
        pet.mouse_up(&env);
        assert_eq!(pet.state, Petted);
    }

    #[test]
    fn hi_dpi_doubles_size() {
        let s = sprite();
        let m1 = [monitor()];
        let m2 = [Monitor { scale: 2.0, ..monitor() }];
        let a = Pet::new("main", s.clone(), &Env { monitors: &m1, windows: &[], mouse: Pt::default(), typing: false, field: None }, None, 1);
        let b = Pet::new("main", s, &Env { monitors: &m2, windows: &[], mouse: Pt::default(), typing: false, field: None }, None, 1);
        assert!((b.character_height() - 2.0 * a.character_height()).abs() < 1e-9);
    }

    #[test]
    fn walks_away_from_input_field_and_fades_while_typing() {
        let s = sprite();
        let mons = [monitor()];
        let quiet = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &quiet, None, 7);
        run(&mut pet, &quiet, 3.0);
        pet.pos.x = 860.0;
        pet.become_idle(30.0, 30.0);
        let field = pet.body_at(pet.pos.x).grow(-40.0);
        let typing = Env { field: Some(field), typing: true, ..quiet };
        pet.tick(1.0 / 60.0, &typing);
        assert_eq!(pet.state, Walk, "칸 위에 있으면 비켜 감");
        assert!(pet.ghost < 1.0, "칸 위에서는 흐려지기 시작");
        run(&mut pet, &typing, 4.0);
        assert!(!field.grow(10.0).intersects(&pet.body_at(pet.pos.x)), "칸에서 벗어남");
        assert_eq!(pet.ghost, 1.0, "칸 밖이면 다시 또렷");
        for _ in 0..600 {
            pet.tick(1.0 / 60.0, &typing);
            if matches!(pet.state, Idle | Walk | Chase) {
                assert!(!field.grow(10.0).intersects(&pet.body_at(pet.pos.x)));
            }
        }
    }

    #[test]
    fn fades_anywhere_when_field_unknown() {
        let s = sprite();
        let mons = [monitor()];
        let quiet = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        let mut pet = Pet::new("main", s, &quiet, None, 7);
        run(&mut pet, &Env { typing: true, ..quiet }, 3.0);
        assert_eq!(pet.ghost, GHOST_ALPHA);
        run(&mut pet, &quiet, 1.0);
        assert_eq!(pet.ghost, 1.0);
    }

    #[cfg(cat_actions)]
    #[test]
    fn menu_hiss_and_roll() {
        let action = |title: &str| special_actions().iter().find(|a| a.title == title).unwrap();
        let (roll, hiss) = (action("구르기"), action("하악질"));
        let mons = [monitor()];
        let env = Env { monitors: &mons, windows: &[], mouse: Pt::new(-5000.0, 0.0), typing: false, field: None };
        for (name, act) in [("cat", Some(roll)), ("blackcat", Some(hiss)), ("main", None)] {
            let dir = if name == "main" { "assets" } else { "DLC/characters" };
            let (Ok(json), Ok(png)) = (std::fs::read(format!("{dir}/{name}.json")), std::fs::read(format!("{dir}/{name}.png"))) else { continue };
            let mut pet = Pet::new(name, Arc::new(Sprite::load(&json, &png).unwrap()), &env, None, 3);
            run(&mut pet, &env, 3.0);
            pet.become_idle(30.0, 30.0);
            let x = pet.pos.x;
            let mouse = Pt::new(x - 500.0, 0.0);
            pet.start_special(act.unwrap_or(hiss), mouse);
            pet.start_special(act.unwrap_or(roll), mouse);
            let Some(a) = act else {
                assert_eq!(pet.state, Idle, "{name}: 그림이 없으면 안 함");
                continue;
            };
            assert_eq!(pet.state, Special, "{name}");
            pet.tick(1.0 / 60.0, &env);
            let is_hiss = std::ptr::eq(a, hiss);
            let tag = if is_hiss { "HissLeft" } else if pet.facing > 0.0 { "RollRight" } else { "RollLeft" };
            assert_eq!(pet.animation, tag, "{name}");
            if is_hiss {
                assert_eq!(pet.pos.x, x, "하악은 제자리");
            } else {
                assert_ne!(pet.pos.x, x, "구르면 이동");
            }
            run(&mut pet, &env, 1.5);
            assert_ne!(pet.state, Special, "{name}: 한 번 하고 끝");
        }
    }
}