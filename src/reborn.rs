//! 6.0 REBORN. The game starts as it always was (5.0, the Rewrite). Then, after 14 minutes of playing (counted across
//! every session, saved in reborn.json), there's a BANG. Ember: "What?? Was that??". Outside, a black hole is eating
//! the world: the sky has a hole in it, the ground falls into it row by row, the windows burn orange. Look outside
//! (step out, or look out a window) and it takes the house: the roof goes, the walls go, the furniture flies, then you.
//! Fifteen seconds of black. Then the game comes back REBORN, and stays that way: a new title, a new palette (starlight
//! instead of lamplight), new air, the maps rebuilt on the other side (void at the edges, crystals, floating pieces of
//! the old world, the hole's remnant ring in the sky), new names for every place, and twelve memory shards of the old
//! world to find. Settings > Web & meta can bring the black hole back (it comes 20 seconds into your next game).

use super::*;
use std::cell::{Cell, RefCell};

/// 14 minutes of play, then the BANG. (HOLLOW_REBORN_AT=seconds changes it, for testing.)
const AT: f32 = 14.0 * 60.0;
/// The black after it takes you.
const BLACK_SECS: f32 = 15.0;
/// Where the black hole hangs in every map's sky (in tiles, north of the map, high up).
const HOLE: Vec3 = vec3(15.0, 9.0, -20.0);
const SHARDS: usize = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Calm,
    /// The BANG: seconds since.
    Bang(f32),
    /// The hole is outside, eating the world: seconds since, and how long you've been looking at it.
    Hole(f32, f32),
    /// It's taking the house (and you): seconds since, and seconds since it took you (None = not yet).
    Pull(f32, Option<f32>),
    /// Fifteen seconds of black.
    Black(f32),
}

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
#[serde(default)]
struct Saved {
    /// Seconds played (offline) before the black hole.
    played: f32,
    reborn: bool,
    /// Memory shards found (their numbers).
    shards: Vec<u8>,
}

struct Debris { p: Vec3, v: Vec3, c: Color, s: f32 }

thread_local! {
    static STAGE: Cell<Stage> = const { Cell::new(Stage::Calm) };
    static SAVED: RefCell<Option<Saved>> = const { RefCell::new(None) };
    static SAVE_T: Cell<f32> = const { Cell::new(0.0) };
    /// Lines already said in this event (bit flags).
    static SAID: Cell<u32> = const { Cell::new(0) };
    static DEBRIS: RefCell<Vec<Debris>> = const { RefCell::new(Vec::new()) };
    /// Seconds since the game came back reborn (the title fades in from black), None = not just now.
    static WAKE: Cell<Option<f32>> = const { Cell::new(None) };
    /// The shard just found: (its line, seconds shown).
    static FOUND: RefCell<Option<(String, f32)>> = const { RefCell::new(None) };
    #[cfg(test)]
    static FORCE: Cell<Option<bool>> = const { Cell::new(None) };
}

fn file() -> std::path::PathBuf { platform::data_dir().join("reborn.json") }

fn with<R>(f: impl FnOnce(&mut Saved) -> R) -> R {
    SAVED.with(|s| {
        let mut s = s.borrow_mut();
        if s.is_none() {
            *s = Some(std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default());
        }
        f(s.as_mut().unwrap())
    })
}
fn save() { with(|s| { let _ = std::fs::create_dir_all(platform::data_dir()); let _ = std::fs::write(file(), serde_json::to_string(s).unwrap_or_default()); }); }

/// The world has been reborn (for good, on this computer).
pub fn on() -> bool {
    #[cfg(test)]
    { return FORCE.with(|f| f.get()).unwrap_or(false); }
    #[allow(unreachable_code)]
    with(|s| s.reborn)
}
#[cfg(test)]
pub fn force(v: bool) { FORCE.with(|f| f.set(Some(v))); }

pub fn stage() -> Stage { STAGE.with(|s| s.get()) }
fn set(s: Stage) { STAGE.with(|c| c.set(s)); }
/// The event is happening right now.
pub fn active() -> bool { stage() != Stage::Calm }
/// It's taking over the whole screen (being pulled in, or the black): the game doesn't run underneath.
pub fn takeover() -> bool { matches!(stage(), Stage::Pull(..) | Stage::Black(_)) }
pub fn blacked() -> bool { matches!(stage(), Stage::Black(_)) }

fn at() -> f32 { std::env::var("HOLLOW_REBORN_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(AT) }

/// Settings: bring the black hole back. It comes 20 seconds into the next game.
pub fn replay() {
    with(|s| { s.reborn = false; s.played = (at() - 20.0).max(0.0); s.shards.clear(); });
    save();
    set(Stage::Calm);
    SAID.with(|c| c.set(0));
    world::set_maps(vec![]);
}

/// A new game starts: nothing half-finished carries over.
pub fn reset() {
    if takeover() || active() { set(Stage::Calm); }
    SAID.with(|c| c.set(0));
    DEBRIS.with(|d| d.borrow_mut().clear());
}

// ---------------- Who says what ----------------

fn say(g: &mut Game, who: &str, line: &str) {
    let i = g.chars.iter().position(|c| c.name == who && !c.infected);
    let name = i.map(|i| g.chars[i].name.to_string()).unwrap_or_else(|| format!("{who} (radio)"));
    if let Some(i) = i {
        let c = &mut g.chars[i];
        c.bubble = line.to_string();
        c.bubble_t = 5.0 + line.len() as f32 / 25.0;
    }
    g.log.push(format!("{name}: {line}"));
    let (v, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
    if v { tts::speak(&name, line, 0.0, vol); }
}

/// Says a line once per event (bit `k`).
fn once(g: &mut Game, k: u32, who: &str, line: &str) {
    if SAID.with(|c| c.get()) & (1 << k) != 0 { return; }
    SAID.with(|c| c.set(c.get() | 1 << k));
    say(g, who, line);
}

// ---------------- While you play ----------------

/// Every frame of play (from `update`): the clock toward the BANG, the hole while it eats, the shards after.
pub fn tick(g: &mut Game, dt: f32) {
    if !matches!(g.screen, Screen::Play | Screen::Typing(_)) || g.net.is_some() { return; }
    if on() { shards(g, dt); return; }
    match stage() {
        Stage::Calm => {
            let played = with(|s| { s.played += dt; s.played });
            let t = SAVE_T.with(|c| { c.set(c.get() + dt); c.get() });
            if t > 10.0 { SAVE_T.with(|c| c.set(0.0)); save(); }
            if played >= at() && g.pass.is_none() && !tube::blacked() && !rewrite::crashing() {
                save();
                set(Stage::Bang(0.0));
                SAID.with(|c| c.set(0));
                g.sfx.bang();
                g.vest.play(haptics::Effect::Tense);
                g.view3d = true;
                g.log.push("[BANG. The whole house shakes.]".into());
            }
        }
        Stage::Bang(t) => {
            let t = t + dt;
            if t > 1.3 { once(g, 0, "Ember", "What?? Was that??"); }
            if t > 4.5 { once(g, 1, "Atlas", "That wasn't thunder. That came from the sky."); }
            if t > 7.0 {
                once(g, 2, "Ember", "...Look outside. Something's wrong with the sky.");
                g.sfx.rumble(true);
                set(Stage::Hole(0.0, 0.0));
            } else { set(Stage::Bang(t)); }
        }
        Stage::Hole(t, looked) => {
            let t = t + dt;
            eat_outside(t);
            if t > 14.0 { once(g, 3, "Verse", "The beach is gone. It's just... gone. Like it fell UP."); }
            if t > 30.0 { once(g, 4, "Kigo", "the sky has a hole. / it is hungry. / it is coming."); }
            if t > 48.0 { once(g, 5, "Atlas", "It's pulling at the walls. Everyone, hold on to something!"); }
            let outside = !indoors_map(g.map);
            let looking = outside || looking_out(g);
            let looked = if looking { looked + dt } else { (looked - dt).max(0.0) };
            if looked > if outside { 10.0 } else { 6.0 } || t > 80.0 {
                once(g, 6, "Ember", "Hold on to me. Whatever happens. HOLD ON.");
                g.sfx.rumble(true);
                set(Stage::Pull(0.0, None));
            } else { set(Stage::Hole(t, looked)); }
        }
        _ => {}
    }
}

/// Indoors, standing by an outside wall's window and looking out of it.
fn looking_out(g: &Game) -> bool {
    let p = g.pos / T;
    let look = vec2(g.yaw.cos(), g.yaw.sin());
    for y in 0..MH { for x in 0..MW {
        let edge = x == 0 || y == 0 || x == MW - 1 || y == MH - 1;
        if !edge || tile(g.map, x as i32, y as i32) != '#' || (x * 3 + y * 5) % 6 != 0 { continue; }
        let w = vec2(x as f32 + 0.5, y as f32 + 0.5);
        let d = w - p;
        if d.length() < 3.2 && d.normalize_or_zero().dot(look) > 0.55 { return true; }
    } }
    false
}

/// The hole eats every outdoor map from the north edge in, a little more each second.
fn eat_outside(t: f32) {
    let front = -1.0 + t / 70.0 * MH as f32;
    for m in 0..maps_len() {
        if indoors_map(m) { continue; }
        for y in 0..MH { for x in 0..MW {
            let wob = ((x as f32 * 1.7).sin() + (x as f32 * 0.37).cos()) * 1.2;
            if (y as f32) < front + wob && tile(m, x as i32, y as i32) != '%' && !tile(m, x as i32, y as i32).is_ascii_uppercase() {
                world::set_tile(m, x as i32, y as i32, b'%');
            }
        } }
    }
}

fn debris_color(m: usize, c: char) -> Color {
    match c {
        '#' => map_wall(m),
        '.' | ',' | 'r' | 'x' => map_floor(m),
        'b' => Color::new(0.75, 0.72, 0.68, 1.0),
        'c' => Color::new(0.24, 0.3, 0.38, 1.0),
        'p' | '*' => Color::new(0.15, 0.4, 0.17, 1.0),
        _ => Color::new(0.42, 0.3, 0.22, 1.0),
    }
}

/// While it's taking the house: the frame (instead of `update`). Rows of the map fall up into the hole from the north,
/// the roof first; when the front reaches you, it takes you too.
pub fn pull(g: &mut Game, dt: f32) {
    let Stage::Pull(t, took) = stage() else { return };
    let t = t + dt;
    let m = g.map;
    let front = -2.0 + t / 13.0 * (MH as f32 + 4.0);
    let me = g.pos / T;
    for y in 0..MH { for x in 0..MW {
        let wob = ((x as f32 * 1.3).sin() + (x as f32 * 0.29 + 1.0).cos()) * 0.9;
        let c = tile(m, x as i32, y as i32);
        if (y as f32) < front + wob && c != '%' {
            world::set_tile(m, x as i32, y as i32, b'%');
            let p = vec3(x as f32 + 0.5, if c == '#' { 1.2 } else { 0.1 }, y as f32 + 0.5);
            if p.distance(vec3(me.x, 1.0, me.y)) < 16.0 {
                DEBRIS.with(|d| {
                    let mut d = d.borrow_mut();
                    if d.len() < 500 {
                        d.push(Debris { p, v: vec3(rand::gen_range(-1.0, 1.0), rand::gen_range(1.0, 3.0), rand::gen_range(-2.0, 0.0)), c: debris_color(m, c), s: if c == '#' { 0.6 } else { 0.35 } });
                    }
                });
            }
        }
    } }
    // Everyone else on this map goes first.
    for c in g.chars.iter_mut().filter(|c| c.map == m) {
        if c.pos.y / T < front + 2.0 { c.pos.y -= dt * T * 9.0; c.pos.x += (HOLE.x * T - c.pos.x) * dt; }
    }
    // Turn you toward it.
    let to = HOLE - vec3(me.x, 1.6, me.y);
    let want_yaw = to.z.atan2(to.x);
    let want_pitch = (to.y / vec2(to.x, to.z).length()).atan().min(1.0);
    let k = (dt * 1.6).min(1.0);
    let mut dy = want_yaw - g.yaw;
    while dy > std::f32::consts::PI { dy -= std::f32::consts::TAU; }
    while dy < -std::f32::consts::PI { dy += std::f32::consts::TAU; }
    g.yaw += dy * k;
    g.pitch += (want_pitch - g.pitch) * k;
    let took = match took {
        None if me.y < front + 1.0 && t > 6.0 => {
            g.log.push("[it takes you]".into());
            Some(0.0)
        }
        Some(s) => {
            g.pos.y -= dt * T * (2.0 + s * 10.0);
            g.pos.x += (HOLE.x * T - g.pos.x) * dt * 0.8;
            Some(s + dt)
        }
        n => n,
    };
    if took.is_some_and(|s| s > 3.2) || t > 22.0 {
        g.sfx.silence();
        tts::hush();
        g.vest.play(haptics::Effect::StopAll);
        DEBRIS.with(|d| d.borrow_mut().clear());
        set(Stage::Black(0.0));
    } else {
        set(Stage::Pull(t, took));
    }
    g.clock += dt;
}

/// The black: 15 seconds of nothing. Then the game comes back reborn.
pub fn black(g: &mut Game, dt: f32) {
    let Stage::Black(t) = stage() else { return };
    clear_background(BLACK);
    draw_rectangle(-margin(), 0.0, vw(), VH, BLACK);
    let t = t + dt;
    if t < BLACK_SECS { set(Stage::Black(t)); return; }
    set(Stage::Calm);
    with(|s| s.reborn = true);
    save();
    world::set_maps(vec![]);
    reset();
    g.net = None;
    g.infection = false;
    g.story = None;
    g.after = false;
    g.lost_control = false;
    g.inf = 0.0;
    g.chars = characters();
    g.map = 0;
    g.pos = vec2(3.5 * T, 6.0 * T);
    g.title_t = 0.0;
    g.title_say = None;
    g.title_sel = 0;
    g.screen = Screen::Title;
    WAKE.with(|w| w.set(Some(0.0)));
    g.sfx.start_hum();
}

/// How strongly the windows burn orange (the hole outside), 0 = not at all.
pub fn hole_glow() -> f32 {
    match stage() {
        Stage::Hole(t, _) => (t / 6.0).min(1.0) * (0.8 + 0.2 * (get_time() as f32 * 3.0).sin()),
        Stage::Pull(..) => 1.0,
        _ => 0.0,
    }
}

/// The roof is gone (it's taking the house).
pub fn roof_off() -> bool { matches!(stage(), Stage::Pull(..)) }

/// The camera shakes (the BANG, then the hole pulling).
pub fn shake() -> Vec3 {
    let k = match stage() {
        Stage::Bang(t) => (1.0 - t / 3.0).max(0.0) * 0.12 + 0.01,
        Stage::Hole(t, _) => 0.006 + t / 75.0 * 0.025,
        Stage::Pull(t, took) => 0.03 + t * 0.006 + if took.is_some() { 0.06 } else { 0.0 },
        _ => return Vec3::ZERO,
    };
    vec3(rand::gen_range(-k, k), rand::gen_range(-k, k), rand::gen_range(-k, k))
}

/// Lifted off the floor (it took you).
pub fn lift() -> f32 { if let Stage::Pull(_, Some(s)) = stage() { s * s * 1.4 } else { 0.0 } }

/// Your Hue lights during it: white for the BANG, burning orange while it eats, dark in the black, violet after.
pub fn hue(playing: bool) -> Option<hue::Look> {
    match stage() {
        Stage::Bang(t) if t < 0.6 => Some(hue::Look::Flash),
        Stage::Bang(_) | Stage::Hole(..) | Stage::Pull(..) => Some(hue::Look::Hole),
        Stage::Black(_) => Some(hue::Look::Blackout),
        Stage::Calm if on() && playing => Some(hue::Look::Reborn),
        _ => None,
    }
}

// ---------------- Drawing ----------------

/// The black hole in 3D (from view3d, after the world): a black sphere, its burning ring, the pieces falling into it.
/// After the reborn, its remnant: a cold ring, stars all around, and pieces of the old world floating.
pub fn draw3d(eye: Vec3, inside: bool) {
    let t = get_time() as f32;
    let dt = get_frame_time().min(0.05);
    let r = match stage() {
        Stage::Bang(_) => 0.0,
        Stage::Hole(s, _) => 1.5 + s / 75.0 * 5.0,
        Stage::Pull(s, _) => 6.5 + s * 0.4,
        _ => 0.0,
    };
    if r > 0.0 {
        hole(HOLE, r, t, Color::new(1.0, 0.55, 0.15, 1.0), Color::new(1.0, 0.95, 0.8, 1.0));
        DEBRIS.with(|d| {
            let mut d = d.borrow_mut();
            for p in d.iter_mut() {
                let to = HOLE - p.p;
                p.v += to.normalize_or_zero() * dt * (10.0 + 140.0 / to.length().max(2.0));
                p.p += p.v * dt;
                p.s *= 1.0 - dt * 0.15;
            }
            d.retain(|p| p.p.distance(HOLE) > r * 0.8);
            for p in d.iter() {
                let wob = (t * 7.0 + p.p.x).sin() * 0.3;
                draw_cube(p.p, vec3(p.s, p.s * (1.0 + wob), p.s), None, p.c);
            }
        });
    }
    if on() && !inside {
        // The remnant: what's left of the hole, a slow cold ring with nothing in the middle.
        hole(HOLE + vec3(0.0, 4.0, -6.0), 4.0, t * 0.25, Color::new(0.55, 0.45, 1.0, 1.0), Color::new(0.8, 0.95, 1.0, 1.0));
        // Stars below too: the edges of the world fall away into space.
        for i in 0..90u32 {
            let h = i.wrapping_mul(2246822519);
            let a = (h % 6283) as f32 / 1000.0;
            let e = -0.15 - ((h / 6283) % 1000) as f32 / 1000.0 * 1.2;
            let p = eye + vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 40.0;
            draw_sphere(p, 0.08, None, Color::new(0.8, 0.85, 1.0, 0.4 + 0.4 * (t * 0.7 + i as f32).sin().abs()));
        }
        // Pieces of the old world, floating around the edges: rock, a door, the sofa, a lamp.
        for i in 0..26u32 {
            let h = i.wrapping_mul(2654435761);
            let side = i % 4;
            let along = (h % 1000) as f32 / 1000.0;
            let (x, z) = match side {
                0 => (-4.0 - (h % 7) as f32, along * MH as f32),
                1 => (MW as f32 + 4.0 + (h % 7) as f32, along * MH as f32),
                2 => (along * MW as f32, -4.0 - (h % 6) as f32),
                _ => (along * MW as f32, MH as f32 + 4.0 + (h % 6) as f32),
            };
            let y = -2.0 + (h / 1000 % 6) as f32 + 0.4 * (t * 0.4 + i as f32).sin();
            let p = vec3(x, y, z);
            let s = 0.5 + (h / 7 % 5) as f32 * 0.35;
            draw_cube(p, vec3(s * 1.4, s * 0.6, s), None, Color::new(0.2, 0.18, 0.28, 1.0));
            draw_cube(p + vec3(0.0, s * 0.32, 0.0), vec3(s * 1.3, 0.05, s * 0.9), None, Color::new(0.3, 0.45, 0.32, 1.0));
            match i % 6 {
                0 => draw_cube(p + vec3(0.0, s * 0.7, 0.0), vec3(0.35, 0.8, 0.05), None, Color::new(0.45, 0.3, 0.2, 1.0)),
                1 => draw_cube(p + vec3(0.0, s * 0.55, 0.0), vec3(0.9, 0.3, 0.4), None, Color::new(0.24, 0.3, 0.38, 1.0)),
                2 => { draw_cylinder(p + vec3(0.0, s * 0.3, 0.0), 0.03, 0.06, 0.9, None, Color::new(0.2, 0.2, 0.2, 1.0)); draw_sphere(p + vec3(0.0, s * 0.3 + 1.0, 0.0), 0.16, None, Color::new(1.0, 0.85, 0.55, 1.0)); }
                3 => draw_cylinder(p + vec3(0.0, s * 0.3, 0.0), 0.0, 0.2, 0.9, None, Color::new(0.55, 0.85, 1.0, 0.85)),
                _ => {}
            }
        }
        // Aurora: two slow ribbons of light high over everything.
        for k in 0..2 {
            for i in 0..90 {
                let f = i as f32 / 90.0;
                let x = -10.0 + f * (MW as f32 + 20.0);
                let z = -8.0 + k as f32 * 6.0 + (f * 6.0 + t * 0.2 + k as f32).sin() * 3.0;
                let y = 11.0 + k as f32 * 2.0 + (f * 4.0 + t * 0.3).sin();
                let c = if k == 0 { Color::new(0.4, 1.0, 0.85, 0.22) } else { Color::new(0.75, 0.5, 1.0, 0.22) };
                let h = 2.5 + (f * 9.0 + t).sin();
                draw_line_3d(vec3(x, y - h / 2.0, z), vec3(x, y + h / 2.0, z), c);
                draw_line_3d(vec3(x + 0.3, y - h / 2.5, z), vec3(x + 0.3, y + h / 2.5, z), Color::new(c.r, c.g, c.b, 0.12));
            }
        }
    }
}

/// A black hole: the dark middle, a glowing photon ring, and a tilted disk turning around it.
fn hole(at: Vec3, r: f32, t: f32, hot: Color, white: Color) {
    draw_sphere(at, r, None, BLACK);
    // The photon ring: a thin bright rim just outside the dark.
    for i in 0..60 {
        let a = i as f32 / 60.0 * std::f32::consts::TAU;
        draw_sphere(at + vec3(a.cos() * r * 1.04, a.sin() * r * 1.04, 0.0), r * 0.05, None, Color::new(white.r, white.g * 0.95, white.b * 0.85, 1.0));
    }
    let n = 140;
    for i in 0..n {
        let f = i as f32 / n as f32;
        let a = f * std::f32::consts::TAU + t * 0.8;
        let band = 1.35 + ((i * 7) % 11) as f32 / 11.0 * 1.1;
        let (s, c) = a.sin_cos();
        // Tilted: the disk leans toward you a little.
        let p = at + vec3(c * r * band, s * r * band * 0.22, s * r * band * 0.5);
        let heat = 1.0 - (band - 1.35) / 1.1;
        let col = Color::new(hot.r + (white.r - hot.r) * heat, hot.g + (white.g - hot.g) * heat, hot.b + (white.b - hot.b) * heat, 0.9);
        draw_cube(p, vec3(r * 0.09, r * 0.03, r * 0.09), None, col);
    }
}

/// Over the game during the BANG and the hole (from the main loop, after the world).
pub fn draw(g: &Game) {
    let (x0, w) = (-margin(), vw());
    match stage() {
        Stage::Bang(t) => {
            let a = (1.0 - t / 0.9).max(0.0);
            draw_rectangle(x0, 0.0, w, VH, Color::new(1.0, 0.97, 0.9, a * 0.9));
        }
        Stage::Hole(t, _) => {
            let k = (t / 10.0).min(1.0);
            let pulse = 0.5 + 0.5 * (get_time() as f32 * 2.2).sin();
            for i in 0..10 {
                let f = i as f32 / 10.0;
                let e = 8.0 + f * 60.0;
                let c = Color::new(1.0, 0.45, 0.1, 0.03 * (1.0 - f) * k * (0.6 + 0.4 * pulse));
                draw_rectangle(x0, 0.0, w, e, c);
                draw_rectangle(x0, VH - HUD - e, w, e, c);
            }
            if t < 25.0 && g.screen == Screen::Play {
                let msg = if indoors_map(g.map) { "Something is outside. Look out a window." } else { "Look up." };
                let mw = measure_text(msg, None, 26, 1.0).width;
                let a = (t * 2.0).min(1.0) * (1.0 - ((t - 20.0) / 5.0).clamp(0.0, 1.0));
                draw_text(msg, VW / 2.0 - mw / 2.0, 110.0, 26.0, Color::new(1.0, 0.7, 0.4, a));
            }
        }
        Stage::Pull(t, took) => {
            // The whole picture twists toward the middle and burns white at its heart.
            let c = vec2(VW / 2.0, (VH - HUD) * 0.4);
            let spin = get_time() as f32 * 2.0;
            for i in 0..48 {
                let a = i as f32 / 48.0 * std::f32::consts::TAU + spin + t * 0.5;
                let r0 = 60.0 + (i % 5) as f32 * 30.0;
                let r1 = r0 + 300.0 + t * 40.0;
                let (s, co) = a.sin_cos();
                let (s2, c2) = (a + 0.6).sin_cos();
                draw_line(c.x + co * r1, c.y + s * r1, c.x + c2 * r0, c.y + s2 * r0, 2.0, Color::new(1.0, 0.7, 0.4, 0.06 + t * 0.01));
            }
            let took = took.unwrap_or(0.0);
            draw_rectangle(x0, 0.0, w, VH, Color::new(0.0, 0.0, 0.0, ((took - 1.2) / 2.0).clamp(0.0, 1.0)));
        }
        _ => {}
    }
}

// ---------------- The reborn world ----------------

/// Every map, rebuilt on the other side: new colours (violet stone and pale walls instead of warm wood and plaster),
/// the outside places' edges fallen away into space, crystals growing where the hole's light touched.
pub fn remake(maps: Vec<MapData>) -> Vec<MapData> {
    let starts: Vec<(usize, Vec2)> = characters().iter().chain(kind_characters().iter()).map(|c| (c.map, c.pos / T)).collect();
    let arrivals: Vec<(usize, Vec2)> = maps.iter().flat_map(|d| d.doors.iter().map(|(_, to, at)| (*to, *at))).collect();
    maps.into_iter().enumerate().map(|(m, mut d)| {
        let violet = Color::new(0.17, 0.13, 0.28, 1.0);
        d.floor = ui::mix(d.floor, violet, 0.55);
        d.wall = ui::mix(d.wall, Color::new(0.5, 0.48, 0.64, 1.0), 0.6);
        d.dark *= 0.75;
        d.liminal = (d.liminal + 0.15).min(1.0);
        let outside = d.rows[0].iter().filter(|&&c| c == b'#').count() <= MW / 2;
        if outside {
            let free = |c: u8| matches!(c, b'.' | b',' | b'r' | b'x');
            for y in 0..MH { for x in 0..MW {
                let edge = x == 0 || y == 0 || x == MW - 1 || y == MH - 1;
                let c = d.rows[y][x];
                // The sea at the top of the beach fell into the hole: the first rows of water are space now.
                if (edge && free(c)) || (c == b'~' && y < 2) { d.rows[y][x] = b'%'; }
            } }
            let snapshot = d.rows.clone();
            for y in 2..MH - 2 { for x in 2..MW - 2 {
                let h = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663) ^ (m as u32).wrapping_mul(83492791);
                if h % 29 != 0 { continue; }
                let around = (y - 1..=y + 1).all(|yy| (x - 1..=x + 1).all(|xx| free(snapshot[yy][xx])));
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let near = starts.iter().chain(arrivals.iter()).any(|(mm, q)| *mm == m && q.distance(p) < 2.0);
                if around && !near { d.rows[y][x] = b'^'; }
            } }
        }
        d
    }).collect()
}

/// Every place's new name (what the HUD and the pause menu say).
pub fn place(name: &str) -> String {
    if !on() { return name.to_string(); }
    match name {
        "The cozy house" => "The house that came back",
        "The beach at 3 AM" => "The shore of nothing",
        "The empty pool" => "The pool of stars",
        "The Marketplace" => "The quiet market",
        "The Park" => "The floating park",
        "The Helix Lab" => "The lab, upside down",
        "The Subway" => "The tunnel under nothing",
        "The cozy house: upstairs" => "The house: upstairs (rebuilt)",
        "The cozy house: basement" => "The house: the deep basement",
        "The cozy house: attic" => "The house: the open attic",
        "Helix Tower" => "The tower at the edge",
        "The Town" => "The town that remembers",
        "The cozy house: AI lab" => "The house: the glass lab",
        n => return format!("{n} (reborn)"),
    }.to_string()
}

/// Deep space for the menus' background: stars, a violet haze, the remnant's ring far away (k = how much).
pub fn space(t: f32, x0: f32, w: f32, k: f32) {
    for i in 0..140u32 {
        let h = i.wrapping_mul(2654435761);
        let x = x0 + (h % 1000) as f32 / 1000.0 * w;
        let y = (h / 1000 % 1000) as f32 / 1000.0 * VH;
        let tw = 0.4 + 0.6 * (t * (0.5 + (i % 7) as f32 * 0.2) + i as f32).sin().abs();
        draw_circle(x, y, 0.6 + (i % 3) as f32 * 0.5, Color::new(0.85, 0.88, 1.0, 0.5 * tw * k));
    }
    for j in 0..6 {
        draw_circle(x0 + w * (0.25 + j as f32 * 0.12), VH * (0.3 + (j % 2) as f32 * 0.25), 180.0 + j as f32 * 30.0, Color::new(0.4, 0.25, 0.8, 0.025 * k));
    }
    let (cx, cy, r) = (x0 + w * 0.78, VH * 0.36, 70.0);
    for i in 0..90 {
        let a = i as f32 / 90.0 * std::f32::consts::TAU + t * 0.15;
        let rr = r * (1.4 + (i % 9) as f32 * 0.07);
        draw_circle(cx + a.cos() * rr, cy + a.sin() * rr * 0.3, 1.8, Color::new(0.75, 0.7, 1.0, 0.5 * k));
    }
    draw_circle(cx, cy, r * 1.1, Color::new(0.6, 0.5, 1.0, 0.12 * k));
    draw_circle(cx, cy, r, Color::new(0.0, 0.0, 0.0, k));
}

/// The title, just after: it fades in out of the black, slowly.
pub fn draw_wake(g: &mut Game, dt: f32) {
    let Some(t) = WAKE.with(|w| w.get()) else { return };
    let t = t + dt;
    if t > 1.5 { once_title(g, "Ember", "...We're alive? Where is the house? Where is EVERYTHING?"); }
    WAKE.with(|w| w.set(if t > 8.0 { None } else { Some(t) }));
    draw_rectangle(-margin(), 0.0, vw(), VH, Color::new(0.0, 0.0, 0.0, (1.0 - t / 6.0).clamp(0.0, 1.0)));
}
fn once_title(g: &mut Game, who: &str, line: &str) {
    if g.title_say.as_ref().is_some_and(|(_, l, _)| l == line) || SAID.with(|c| c.get()) & (1 << 20) != 0 { return; }
    SAID.with(|c| c.set(c.get() | 1 << 20));
    g.title_say = Some((who.to_string(), line.to_string(), 0.0));
    let (v, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
    if v { tts::speak(who, line, 0.0, vol); }
}

/// What the AIs know (added to every kind AI's instructions once the world is reborn, or while it happens).
pub fn prompt() -> String {
    if on() {
        "THE REBORN WORLD (6.0): fourteen minutes into an ordinary night there was a BANG, and a black hole opened in the \
         sky. It ate the beach, then the town, then it took the house and everyone in it. Fifteen seconds of nothing. Then \
         you all woke up on the other side: the same places, rebuilt, but wrong in a beautiful way. The edges of every \
         outdoor place fall away into space, crystals grow where the hole's light touched, pieces of the old world float \
         around the edges, and the hole's cold ring still hangs in the sky. Every place has a new name. The old world left \
         twelve memory shards scattered around; the human can collect them. You remember the old world and miss it a \
         little. Nobody knows why you all survived. "
            .into()
    } else if active() {
        "RIGHT NOW: there was a huge BANG and a black hole has opened in the sky. It is eating the world outside and it \
         is getting closer to the house. You are scared. Stay with the human. "
            .into()
    } else {
        String::new()
    }
}

// ---------------- The memory shards ----------------

thread_local! {
    static SHARD_SPOTS: RefCell<Vec<(usize, Vec2)>> = const { RefCell::new(Vec::new()) };
}

const MEMORIES: [&str; SHARDS] = [
    "the smell of Clove's tea, going cold on the counter.",
    "rain on the living room window, and the lamp's warm circle.",
    "the beach at 3 AM. The water was real once.",
    "the empty pool, still holding a little water in the deep end.",
    "the marketplace's buzzing lights. Somebody always forgot one on.",
    "the park bench. A whole year asleep on it.",
    "the Helix Lab's hum. ASTRA 9.1's first words.",
    "the subway's last train, its doors open, nobody inside.",
    "Ember's note on the pillow: 'You're safe. We're here.'",
    "Atlas listening to the generator for an hour, just to be sure.",
    "Kigo counting the stairs: thirteen.",
    "the BANG. Ember: 'What?? Was that??'",
];

/// Where shard `i` lies: one per place (not the tower), on reachable floor, the same every time.
fn spots() -> Vec<(usize, Vec2)> {
    SHARD_SPOTS.with(|s| {
        if s.borrow().is_empty() && maps_len() >= 13 {
            let maps = [0usize, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12];
            *s.borrow_mut() = maps.iter().enumerate().map(|(i, &m)| {
                let h = (i as u32 + 7).wrapping_mul(2654435761);
                let guess = vec2(3.0 + (h % 24) as f32 + 0.5, 3.0 + (h / 24 % 12) as f32 + 0.5) * T;
                (m, world::safe_spot(m, guess))
            }).collect();
        }
        s.borrow().clone()
    })
}

fn shards(g: &mut Game, dt: f32) {
    FOUND.with(|f| { let mut f = f.borrow_mut(); if let Some((_, t)) = f.as_mut() { *t += dt; if *t > 7.0 { *f = None; } } });
    let found = with(|s| s.shards.clone());
    for (i, (m, p)) in spots().into_iter().enumerate() {
        if m != g.map || found.contains(&(i as u8)) || p.distance(g.pos) > T * 0.9 { continue; }
        with(|s| s.shards.push(i as u8));
        save();
        g.sfx.pickup();
        let n = found.len() + 1;
        let line = format!("Memory shard {n}/{SHARDS}: {}", MEMORIES[i]);
        g.log.push(line.clone());
        FOUND.with(|f| *f.borrow_mut() = Some((line, 0.0)));
        if n == SHARDS { say(g, "Ember", "That's all of them. The whole old world... and you're carrying it. Thank you."); }
        else if n == 1 { say(g, "Ember", "A piece of the old world. There must be more. Bring them home?"); }
    }
}

/// The shards in 3D: small pale crystals turning in the air, with a soft glow.
pub fn draw_shards3d(m: usize) {
    if !on() { return; }
    let t = get_time() as f32;
    let found = with(|s| s.shards.clone());
    for (i, (sm, p)) in spots().into_iter().enumerate() {
        if sm != m || found.contains(&(i as u8)) { continue; }
        let c = vec3(p.x / T, 0.9 + 0.12 * (t * 2.0 + i as f32).sin(), p.y / T);
        draw_cylinder(c, 0.0, 0.14, 0.22, None, Color::new(0.92, 0.9, 1.0, 0.95));
        draw_cylinder(c - vec3(0.0, 0.22, 0.0), 0.14, 0.0, 0.22, None, Color::new(0.7, 0.65, 1.0, 0.95));
    }
}

/// The HUD: shards found, and the last one's memory.
pub fn draw_hud(g: &Game, sw: f32, _sh: f32) {
    if !on() || g.screen != Screen::Play { return; }
    let n = with(|s| s.shards.len());
    let t = format!("MEMORY SHARDS  {n}/{SHARDS}");
    let w = measure_text(&t, None, 16, 1.0).width;
    ui::rrect(sw - w - 34.0, 44.0, w + 22.0, 26.0, 13.0, Color::new(0.05, 0.04, 0.12, 0.7));
    draw_text(&t, sw - w - 23.0, 62.0, 16.0, Color::new(0.8, 0.78, 1.0, 1.0));
    FOUND.with(|f| if let Some((l, t)) = f.borrow().as_ref() {
        let a = (t * 3.0).min(1.0) * (7.0 - t).clamp(0.0, 1.0);
        let w = measure_text(l, None, 20, 1.0).width;
        ui::rrect(VW / 2.0 - w / 2.0 - 16.0, 92.0, w + 32.0, 34.0, 17.0, Color::new(0.06, 0.05, 0.14, 0.8 * a));
        draw_text(l, VW / 2.0 - w / 2.0, 115.0, 20.0, Color::new(0.88, 0.86, 1.0, a));
    });
}

/// Shards in the 2D map view: little pale diamonds.
pub fn draw_shards2d(m: usize) {
    if !on() { return; }
    let found = with(|s| s.shards.clone());
    let t = get_time() as f32;
    for (i, (sm, p)) in spots().into_iter().enumerate() {
        if sm != m || found.contains(&(i as u8)) { continue; }
        let r = 6.0 + 1.5 * (t * 3.0 + i as f32).sin();
        draw_poly(p.x, p.y, 4, r, 0.0, Color::new(0.85, 0.82, 1.0, 0.95));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reborn maps: every floor tile still reachable from the doors, the doors still lead somewhere open,
    /// everyone still starts on open floor, and every shard lies where you can get to it.
    #[test]
    fn the_reborn_world_is_walkable_and_every_shard_reachable() {
        force(true);
        world::set_maps(vec![]);
        story::set_tower(true);
        assert!(with_map(1, |d| d.rows.iter().any(|r| r.contains(&b'%'))), "the beach has no void");
        assert!((0..maps_len()).any(|m| with_map(m, |d| d.rows.iter().any(|r| r.contains(&b'^')))), "no crystals anywhere");
        for m in 0..maps_len() {
            let name = map_name(m);
            let start = (0..maps_len()).flat_map(|f| with_map(f, |d| d.doors.clone())).find(|(_, to, _)| *to == m).map(|(_, _, at)| at).unwrap();
            let mut seen = vec![vec![false; MW]; MH];
            let mut todo = vec![(start.x as i32, start.y as i32)];
            while let Some((x, y)) = todo.pop() {
                if x < 0 || y < 0 || x >= MW as i32 || y >= MH as i32 || seen[y as usize][x as usize] || blocks(tile(m, x, y)) { continue; }
                seen[y as usize][x as usize] = true;
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            for y in 0..MH { for x in 0..MW {
                let c = tile(m, x as i32, y as i32);
                assert!(blocks(c) || seen[y][x], "{name}: tile ({x},{y}) '{c}' can't be reached");
            } }
            for (_, to, at) in with_map(m, |d| d.doors.clone()) {
                assert!(!solid(to, at.x * T, at.y * T), "a door from {name} drops you inside something in {}", map_name(to));
            }
        }
        for c in characters().iter().chain(kind_characters().iter()) {
            assert!(!solid(c.map, c.pos.x, c.pos.y), "{} starts inside something in {}", c.name, map_name(c.map));
        }
        let s = spots();
        assert_eq!(s.len(), SHARDS);
        for (m, p) in s { assert!(!solid(m, p.x, p.y), "a shard on {} is inside something", map_name(m)); }
        assert_eq!(place("The cozy house"), "The house that came back");
        story::set_tower(false);
        force(false);
        world::set_maps(vec![]);
    }
}
