//! 8.0 chapter 9: HOLLOW HOURS GHOST. You're a ghost: no legs, just two hands. Grab the ground or a wall (left mouse
//! button = left hand, right = right hand) and drag the mouse to throw yourself: pull back to fly forward, push down
//! to launch up, let go to keep your speed. (WASD still drifts you, slowly.) It's a game of ghost tag: whoever is IT glows red; touch someone to pass it on, and
//! they can't tag you straight back. Three-minute rounds; the less time you spend IT, the better.
//! Offline you play against the family (they flee and chase like players). Online it's a private room: share its
//! code, only people with the code get in.

use super::*;
use std::cell::RefCell;

/// Who is IT: you, one of the AIs (index into g.chars), or someone online (their id).
#[derive(Clone, PartialEq, Debug, Default)]
pub enum It { #[default] You, Ai(usize), Remote(String) }

#[derive(Default)]
struct Ghost {
    on: bool,
    online: bool,
    code: String,
    it: It,
    /// Seconds before the one who was just tagged can tag again (no tag-backs).
    grace: f32,
    round: f32,
    it_time: f32,
    tags: u32,
    /// Height above the floor (tiles) and how fast it's changing; your speed over the ground (pixels a second).
    h: f32,
    vy: f32,
    vel: Vec2,
    /// Which hands are holding on (left, right), where each grabbed, and how far each has been dragged.
    hold: [bool; 2],
    grab: [Vec3; 2],
    pull: [Vec2; 2],
    /// The AIs taking part.
    players: Vec<usize>,
    banner: f32,
    /// 0328: when it comes next (seconds), and while it's here: where, how long it stays, how long you've looked at
    /// it, and whether it has already moved since you last looked.
    next_0328: f32,
    w_pos: Option<Vec2>,
    w_left: f32,
    w_seen: f32,
}

thread_local! {
    static G: RefCell<Ghost> = RefCell::new(Ghost::default());
    static JOINING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// The "Play online" screen is open for a Ghost private room.
pub fn joining() -> bool { JOINING.with(|j| j.get()) }
pub fn set_joining(on: bool) { JOINING.with(|j| j.set(on)); }
fn with<R>(f: impl FnOnce(&mut Ghost) -> R) -> R { G.with(|g| f(&mut g.borrow_mut())) }

pub fn active() -> bool { with(|s| s.on) }
pub fn you_are_it() -> bool { with(|s| s.on && s.it == It::You) }
pub fn height() -> f32 { with(|s| if s.on { s.h } else { 0.0 }) }
pub fn grabbing() -> bool { with(|s| s.on && (s.hold[0] || s.hold[1])) }

const ROUND: f32 = 180.0;
const GRAVITY: f32 = 5.5;
const MAX_H: f32 = 2.6;
const TAG_RANGE: f32 = 0.75;
const PARK: usize = 4;

/// Starts a game. `room`: an online private room's code (None: offline, against the family).
pub fn begin(g: &mut Game, room: Option<String>) {
    start_classic(g, Courage::Brave);
    g.screen = Screen::Play;
    g.map = if maps_len() > PARK { PARK } else { 0 };
    g.pos = vec2(5.5, 15.5) * T;
    g.yaw = -std::f32::consts::FRAC_PI_2;
    let mut players = vec![];
    if room.is_none() {
        // Six of the family come and play.
        let names = ["Ember", "Kigo", "Verse", "Atlas", "Clove", "Forge"];
        for (k, n) in names.iter().enumerate() {
            if let Some(i) = g.chars.iter().position(|c| c.name == *n) {
                let c = &mut g.chars[i];
                c.map = g.map;
                c.pos = vec2(6.5 + (k % 3) as f32 * 8.0, 5.0 + (k / 3) as f32 * 7.0) * T;
                c.target = c.pos;
                players.push(i);
            }
        }
    }
    let online = room.is_some();
    if let Some(code) = &room {
        let token = g.account.as_ref().map(|a| a.token.clone()).unwrap_or_default();
        g.net = Some(net::Net::join(code, &token));
    }
    let it = if online { It::You } else { players.first().map(|&i| It::Ai(i)).unwrap_or(It::You) };
    with(|s| *s = Ghost { on: true, online, code: room.unwrap_or_default(), it, players, round: ROUND, banner: 3.0, grace: 3.0, next_0328: std::env::var("HOLLOW_0328").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| rand::gen_range(70.0, 140.0)), ..Default::default() });
    g.log.push(if online { "HOLLOW HOURS GHOST: a private room. Share the code; whoever's IT glows red.".into() }
               else { "HOLLOW HOURS GHOST: grab the ground with the mouse buttons and throw yourself. Don't get tagged.".into() });
}

pub fn end(g: &mut Game) {
    let online = with(|s| s.online);
    with(|s| *s = Ghost::default());
    if online { g.net = None; g.remotes.clear(); }
}

/// What the mouse does while a hand holds on: it drags you instead of turning your head. True if it was used.
pub fn mouse(g: &Game, dm: Vec2) -> bool {
    if !grabbing() { return false; }
    let _ = g;
    with(|s| for i in 0..2 { if s.hold[i] { s.pull[i] += dm; } });
    true
}

/// Is a hand able to hold here: near the floor, or a wall within reach?
fn can_grab(g: &Game, h: f32) -> bool {
    if h < 0.35 { return true; }
    let r = 0.6 * T;
    [vec2(r, 0.0), vec2(-r, 0.0), vec2(0.0, r), vec2(0.0, -r)].iter().any(|o| solid(g.map, g.pos.x + o.x, g.pos.y + o.y))
}

/// Your movement this frame (pixels): the hands, then a slow drift from the keys. Called instead of body::step.
pub fn locomotion(g: &mut Game, keys: Vec2, dt: f32) -> Vec2 {
    let fwd = vec2(g.yaw.cos(), g.yaw.sin());
    let right = vec2(-fwd.y, fwd.x);
    let h = with(|s| s.h);
    let contact = can_grab(g, h);
    let buttons = [is_mouse_button_down(MouseButton::Left), is_mouse_button_down(MouseButton::Right)];
    let (_, rs) = pad::sticks();
    let mut push = Vec2::ZERO; // (sideways, down) in mouse pixels this frame

    with(|s| {
        for i in 0..2 {
            if buttons[i] && contact && !s.hold[i] { s.hold[i] = true; s.pull[i] = Vec2::ZERO; s.grab[i] = vec3(g.pos.x / T, s.h, g.pos.y / T); }
            if !buttons[i] || !contact { s.hold[i] = false; }
            if s.hold[i] {
                let p = s.pull[i] + vec2(rs.x, -rs.y) * 14.0;
                s.pull[i] = Vec2::ZERO;
                push += p;
            }
        }
    });
    let holding = with(|s| s.hold[0] || s.hold[1]);
    if holding {
        // Pull the world: drag back/down and you go forward/up; sideways the other way.
        let k = 0.9 * T;
        let ground = (fwd * push.y.max(0.0) * 0.8 - fwd * (-push.y).max(0.0) * 0.5 - right * push.x * 0.6) * k;
        let lift = push.y.max(0.0) * 0.022;
        with(|s| {
            // Throw speed: what you did this frame, blended in (so a quick flick launches you).
            let want = ground / dt.max(1e-3) * 0.016;
            s.vel = s.vel * 0.6 + want * 0.4;
            s.vy = (s.vy * 0.5 + lift / dt.max(1e-3) * 0.02).min(7.0);
        });
    }
    // Keys: a slow drift (a ghost can float a little on its own).
    let drift = if keys != Vec2::ZERO { keys.normalize() * 1.6 * T } else { Vec2::ZERO };
    with(|s| {
        // In the air you keep your speed (a little drag); on the floor it bleeds away faster.
        let drag = if s.h > 0.05 { 0.35 } else if holding { 0.0 } else { 2.6 };
        s.vel *= (1.0 - drag * dt).max(0.0);
        s.vel = s.vel.clamp_length_max(9.0 * T);
        s.vy -= GRAVITY * dt;
        s.h = (s.h + s.vy * dt).clamp(0.0, MAX_H);
        if s.h <= 0.0 && s.vy < 0.0 { s.vy = 0.0; }
        if s.h >= MAX_H && s.vy > 0.0 { s.vy = 0.0; }
        if s.banner > 0.0 { s.banner -= dt; }
    });
    let (vel, h) = with(|s| (s.vel, s.h));
    if h > 0.05 { g.noise = g.noise.max(0.3); }
    (vel + drift * if h > 0.05 { 0.4 } else { 1.0 }) * dt
}

/// You hit a wall: that direction's speed stops (and a hard hit bounces a little).
pub fn bump(bx: bool, by: bool) {
    with(|s| { if bx { s.vel.x *= -0.25; } if by { s.vel.y *= -0.25; } });
}

fn name_of(g: &Game, it: &It) -> String {
    match it { It::You => "You".into(), It::Ai(i) => g.chars.get(*i).map(|c| c.name.to_string()).unwrap_or_default(),
        It::Remote(id) => g.remotes.iter().find(|r| &r.id == id).map(|r| r.name.clone()).unwrap_or("someone".into()) }
}

fn tag(g: &mut Game, to: It) {
    let who = name_of(g, &to);
    let online = with(|s| s.online);
    with(|s| { s.it = to.clone(); s.grace = 2.0; });
    g.sfx.sting();
    g.log.push(if to == It::You { "TAGGED. You're IT. Go get someone.".into() } else { format!("{who} is IT.") });
    if online {
        let id = match &to { It::Remote(id) => id.clone(), _ => "you".into() };
        if let Some(n) = &mut g.net { n.send(json!({"t": "ghost", "it": id})); }
    }
}

/// An online message about the tag ("it": the id of the one who's IT now, as the sender saw it).
pub fn on_message(g: &mut Game, from: &str, it: &str) {
    if !active() { return; }
    // The sender tagged someone: `it` is that player's id. If it's our own id we're IT; "you" means the sender
    // passed it to themselves (a fresh room): then they're IT.
    let my_id = g.net.as_ref().map(|n| n.me.clone()).unwrap_or_default();
    let new = if it == my_id { It::You } else if it == "you" { It::Remote(from.to_string()) } else { It::Remote(it.to_string()) };
    with(|s| { s.it = new.clone(); s.grace = 2.0; });
    if new == It::You { g.sfx.sting(); g.log.push("TAGGED. You're IT.".into()); } else { g.log.push(format!("{} is IT.", name_of(g, &new))); }
}

/// Every frame of a Ghost game (before movement).
pub fn update(g: &mut Game, dt: f32) {
    if !active() { return; }
    g.food = 1.0; g.water = 1.0; g.inf = 0.0;
    body::calm(dt);
    let (it, grace, players, online) = with(|s| { s.grace = (s.grace - dt).max(0.0); s.round -= dt; (s.it.clone(), s.grace, s.players.clone(), s.online) });
    if it == It::You { with(|s| s.it_time += dt); }
    if with(|s| s.round) <= 0.0 {
        let (it_time, tags) = with(|s| (s.it_time, s.tags));
        g.log.push(format!("ROUND OVER. You were IT for {:.0} s and tagged {tags}. New round.", it_time));
        with(|s| { s.round = ROUND; s.it_time = 0.0; s.tags = 0; s.banner = 3.0; });
    }
    // The AIs: IT chases the nearest; everyone else runs from IT when it's close, and wanders otherwise.
    let it_pos = match &it { It::You => g.pos, It::Ai(i) => g.chars[*i].pos, It::Remote(id) => g.remotes.iter().find(|r| &r.id == id).map(|r| r.pos).unwrap_or(g.pos) };
    for &i in &players {
        let c = &g.chars[i];
        let me = c.pos;
        let target = if It::Ai(i) == it {
            // Chase: the nearest of you and the others.
            let mut best = g.pos;
            for &j in &players { if j != i && g.chars[j].pos.distance(me) < best.distance(me) { best = g.chars[j].pos; } }
            best
        } else if it_pos.distance(me) < 7.0 * T {
            let away = (me - it_pos).normalize_or_zero();
            let side = vec2(-away.y, away.x) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let mut t = me + (away * 3.0 + side * 1.5) * T;
            if solid(g.map, t.x, t.y) { t = me + side * 3.0 * T; }
            t
        } else if c.target.distance(me) < 0.5 * T {
            random_floor(g.map).unwrap_or(me)
        } else { c.target };
        let c = &mut g.chars[i];
        c.target = target;
        c.crazy = 0.0;
        c.stun = 0.0;
    }
    wraith(g, dt);
    if grace > 0.0 { return; }
    // Tags.
    match it.clone() {
        It::You => {
            if let Some(&i) = players.iter().find(|&&i| g.chars[i].map == g.map && g.chars[i].pos.distance(g.pos) < TAG_RANGE * T) {
                with(|s| s.tags += 1);
                tag(g, It::Ai(i));
            } else if online {
                if let Some(r) = g.remotes.iter().find(|r| r.map == g.map && r.pos.distance(g.pos) < TAG_RANGE * T).map(|r| r.id.clone()) {
                    with(|s| s.tags += 1);
                    tag(g, It::Remote(r));
                }
            }
        }
        It::Ai(i) => {
            let p = g.chars[i].pos;
            if p.distance(g.pos) < TAG_RANGE * T && height() < 0.9 { tag(g, It::You); }
            else if let Some(&j) = players.iter().find(|&&j| j != i && g.chars[j].pos.distance(p) < TAG_RANGE * T) { tag(g, It::Ai(j)); }
        }
        It::Remote(_) => {}
    }
}

// ---------------- 0328 ----------------
// Our own ghost. Now and then the room says "0328 joined the room." (the player count never changes). It looks like
// a ghost player, grey and see-through, no hands, standing far off. It's never IT and you can't tag it. Every time
// you look away it's closer. Reach it and it's gone. Only you ever see it (online too). No flashes, no jumpscare:
// just that.

/// Where 0328 is (tiles), while it's here.
pub fn wraith_pos() -> Option<Vec2> { with(|s| if s.on { s.w_pos } else { None }) }

fn looking_at(g: &Game, p: Vec2) -> bool {
    let to = p - g.pos / T;
    let fwd = vec2(g.yaw.cos(), g.yaw.sin());
    to.length() < 16.0 && to.normalize_or_zero().dot(fwd) > 0.82
}

fn wraith(g: &mut Game, dt: f32) {
    let (pos, next) = with(|s| { s.next_0328 -= dt; (s.w_pos, s.next_0328) });
    match pos {
        None if next <= 0.0 => {
            // Somewhere far from you, on open floor, out of sight if it can.
            let me = g.pos / T;
            let spot = (0..60).filter_map(|_| random_floor(g.map)).map(|p| p / T)
                .find(|p| p.distance(me) > 8.0 && p.distance(me) < 14.0 && !looking_at(g, *p));
            if let Some(p) = spot {
                with(|s| { s.w_pos = Some(p); s.w_left = rand::gen_range(35.0, 55.0); s.w_seen = 0.0; });
                g.log.push("0328 joined the room.".into());
            } else {
                with(|s| s.next_0328 = 10.0);
            }
        }
        None => {}
        Some(p) => {
            let me = g.pos / T;
            let left = with(|s| { s.w_left -= dt; s.w_left });
            if left <= 0.0 {
                with(|s| { s.w_pos = None; s.next_0328 = rand::gen_range(150.0, 300.0); });
                g.log.push("0328 left the room.".into());
                return;
            }
            if p.distance(me) < 1.3 {
                // You reached it.
                with(|s| { s.w_pos = None; s.next_0328 = rand::gen_range(200.0, 360.0); });
                g.sfx.radio();
                g.fear = (g.fear + 0.25).min(1.0);
                g.log.push("0328: you can't tag what isn't here.".into());
                return;
            }
            if looking_at(g, p) {
                with(|s| s.w_seen += dt);
            } else if with(|s| s.w_seen) > 0.8 {
                // You looked, then looked away: it comes closer (half the way), somewhere you can stand.
                let mut np = me + (p - me) * 0.5;
                if solid(g.map, np.x * T, np.y * T) { np = p; }
                with(|s| { s.w_pos = Some(np); s.w_seen = 0.0; });
            }
        }
    }
}

/// Over the 3D view: the round, who's IT, your hands' hint.
pub fn draw(g: &Game, x0: f32, w: f32) {
    if !active() { return; }
    let (it, round, it_time, tags, banner, code, online, hold) = with(|s| (s.it.clone(), s.round, s.it_time, s.tags, s.banner, s.code.clone(), s.online, s.hold));
    let cx = x0 + w / 2.0;
    let red = Color::new(1.0, 0.3, 0.3, 1.0);
    let line = if it == It::You { "YOU'RE IT".to_string() } else { format!("{} is IT", name_of(g, &it)) };
    let top = format!("GHOST  ·  {}:{:02}  ·  {line}  ·  tags {tags}  ·  IT for {:.0}s", round as i32 / 60, round.max(0.0) as i32 % 60, it_time);
    let tw = measure_text(&top, None, 18, 1.0).width;
    draw_rectangle(cx - tw / 2.0 - 12.0, 36.0, tw + 24.0, 30.0, Color::new(0.02, 0.03, 0.06, 0.6));
    draw_text(&top, cx - tw / 2.0, 57.0, 18.0, if it == It::You { red } else { WHITE });
    if online { let c = format!("private room {code}"); draw_text(&c, x0 + 16.0, 92.0, 15.0, Color::new(0.7, 0.85, 1.0, 0.8)); }
    if it == It::You {
        // The edges go red while you're IT.
        for i in 0..5 { let k = i as f32 * 10.0; draw_rectangle_lines(x0 + k, k, w - 2.0 * k, view3d::VIEW_H - 2.0 * k, 10.0, Color::new(0.8, 0.05, 0.05, 0.12 * (1.0 - i as f32 / 5.0))); }
    }
    if banner > 0.0 {
        let a = banner.min(1.0);
        let t = "HOLLOW HOURS GHOST";
        let tw = measure_text(t, None, 48, 1.0).width;
        draw_text(t, cx - tw / 2.0, 180.0, 48.0, Color::new(0.85, 0.95, 1.0, a));
        let s = "hold a mouse button to grab the ground or a wall · drag to throw yourself · let go to fly";
        let sw = measure_text(s, None, 16, 1.0).width;
        draw_text(s, cx - sw / 2.0, 208.0, 16.0, Color::new(0.9, 0.9, 0.95, a));
    }
    let hint = match hold { [true, true] => "both hands holding", [true, false] => "left hand holding", [false, true] => "right hand holding", _ => "" };
    if !hint.is_empty() { draw_text(hint, cx - measure_text(hint, None, 15, 1.0).width / 2.0, view3d::VIEW_H - 40.0, 15.0, Color::new(0.85, 0.95, 1.0, 0.8)); }
}

/// In 3D: your two hands (pale, see-through), and a red glow over whoever is IT.
pub fn draw3d(g: &Game, cam: Vec3, t: f32) {
    if !active() { return; }
    let (hold, grab, it) = with(|s| (s.hold, s.grab, s.it.clone()));
    let fwd = vec3(g.yaw.cos() * g.pitch.cos(), g.pitch.sin(), g.yaw.sin() * g.pitch.cos());
    let side = vec3(-g.yaw.sin(), 0.0, g.yaw.cos());
    let hand_c = Color::new(0.85, 0.92, 1.0, 0.55);
    for i in 0..2 {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let p = if hold[i] { vec3(grab[i].x, 0.06, grab[i].z) + side * s * 0.18 }
                else { cam + fwd * 0.55 + side * s * 0.24 - vec3(0.0, 0.2 - 0.02 * (t * 2.0 + i as f32).sin(), 0.0) };
        view3d::sphere(p, 0.05, None, hand_c);
        for f in 0..3 { view3d::sphere(p + fwd * 0.05 + side * (f as f32 - 1.0) * 0.026, 0.018, None, hand_c); }
    }
    // 0328: grey, see-through, no hands, floating a little, two dark hollows where eyes would be (facing you).
    if let Some(p) = wraith_pos() {
        let base = vec3(p.x, 0.12 + 0.04 * (t * 1.3).sin(), p.y);
        let grey = Color::new(0.72, 0.75, 0.8, 0.5);
        draw_cylinder(base + vec3(0.0, 0.1, 0.0), 0.12, 0.2, 0.62, None, grey);
        view3d::sphere(base + vec3(0.0, 0.95, 0.0), 0.2, None, grey);
        let to_cam = (vec3(cam.x, 0.0, cam.z) - vec3(base.x, 0.0, base.z)).normalize_or_zero();
        let side = vec3(-to_cam.z, 0.0, to_cam.x);
        for sx in [-1.0, 1.0] { view3d::sphere(base + vec3(0.0, 0.98, 0.0) + to_cam * 0.17 + side * sx * 0.07, 0.04, None, Color::new(0.0, 0.0, 0.0, 0.85)); }
    }
    let glow = |p: Vec3| view3d::sphere(p, 0.55 + 0.05 * (t * 5.0).sin(), None, Color::new(1.0, 0.1, 0.1, 0.16));
    match it {
        It::Ai(i) => if let Some(c) = g.chars.get(i) { if c.map == g.map { glow(vec3(c.pos.x / T, 0.7, c.pos.y / T)); } },
        It::Remote(id) => if let Some(r) = g.remotes.iter().find(|r| r.id == id) { if r.map == g.map { glow(vec3(r.pos.x / T, 0.7, r.pos.y / T)); } },
        It::You => {}
    }
}

/// A short code for a new private room (letters and digits that can't be mixed up).
pub fn new_code() -> String {
    const A: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    (0..6).map(|_| A[rand::gen_range(0, A.len())] as char).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn room_codes_are_six_clear_letters() {
        let c = super::new_code();
        assert_eq!(c.len(), 6);
        assert!(!c.contains('0') && !c.contains('O') && !c.contains('1') && !c.contains('I'));
    }
}
