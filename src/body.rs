//! 8.0 chapter 3: your body. Movement with momentum, the ninja slide, and a heart and lungs that are really there.
//!  - Momentum: you speed up and slow down instead of starting and stopping on the spot. Sprinting is faster now.
//!  - The slide: sprint, then Ctrl. Low, fast and loud, it carries you along the floor and fades out; turn a little
//!    while you slide. Keep Ctrl held at the end and you stay down, sneaking.
//!  - The heart: it beats faster with fear, sprinting, sliding, the infection and too little air, and slows down
//!    slowly. The heart monitor in the HUD shows the real thing now.
//!  - The lungs: you have to breathe (B). Your air runs down all the time, faster the faster your heart goes, and the
//!    heart sits right next to the lungs: the higher it beats, the smaller every breath is and the sooner you can't
//!    take another. Breathing is heard (more when you pant). Run out and you gasp: loud, dark, the heart jumps.
//!    Not breathing is how you stay quiet, for a while. Settings > Controls > Auto-breathe does it for you.
//!  - The view: it bobs with your steps and darkens at the edges when you move, more when you sprint or slide, and
//!    pulses with your heartbeat when you're short of air.

use super::*;
use std::cell::RefCell;

/// Speeds (tiles a second) relative to the map's player speed, and how quickly you get to them.
const SPRINT: f32 = 1.95;
const WALK: f32 = 1.12;
const ACCEL: f32 = 11.0;
const DECEL: f32 = 13.0;
/// The slide: how long, how much faster than the sprint it starts, how much you can steer, and the rest between two.
const SLIDE_T: f32 = 0.8;
const SLIDE_BOOST: f32 = 1.35;
const SLIDE_STEER: f32 = 2.2;
const SLIDE_REST: f32 = 0.5;

#[derive(Clone)]
pub struct Body {
    /// How you're moving (pixels a second).
    pub vel: Vec2,
    /// Beats a minute.
    pub bpm: f32,
    /// Air in your lungs, 0..1.
    pub air: f32,
    /// The slide: seconds left, and until the next one is allowed.
    pub slide: f32,
    pub slide_rest: f32,
    /// Until you can take the next breath, and the last breath (seconds ago) for the sound and the camera.
    pub next_breath: f32,
    pub breathed: f32,
    /// Where you are in your stride (for the bob).
    pub stride: f32,
    /// A gasp just happened (seconds left of its darkness).
    pub gasp: f32,
    /// The "B to breathe" hint has been shown this game.
    pub told: bool,
}

impl Default for Body {
    fn default() -> Self {
        Body { vel: Vec2::ZERO, bpm: 64.0, air: 1.0, slide: 0.0, slide_rest: 0.0, next_breath: 0.0, breathed: 9.0, stride: 0.0, gasp: 0.0, told: false }
    }
}

thread_local! { static B: RefCell<Body> = RefCell::new(Body::default()); }

pub fn get() -> Body { B.with(|b| b.borrow().clone()) }
pub fn reset() { B.with(|b| *b.borrow_mut() = Body::default()); }

/// How much faster or slower the current heart rate makes breathing: 0 at rest (60), 1 at 180.
fn strain(bpm: f32) -> f32 { ((bpm - 60.0) / 120.0).clamp(0.0, 1.0) }

/// How big a breath is right now: big at rest, small with a racing heart.
pub fn breath_size(bpm: f32) -> f32 { 0.55 * (1.0 - strain(bpm) * 0.75) }
/// How long after one breath before the next can come (shorter, shallower breaths as the heart races).
fn breath_gap(bpm: f32) -> f32 { 0.9 - strain(bpm) * 0.45 }
/// How fast air runs out (a second).
pub fn drain(bpm: f32, sprinting: bool) -> f32 { 0.035 + strain(bpm) * 0.15 + if sprinting { 0.04 } else { 0.0 } }

/// Moves you for this frame (instead of the old instant movement). `d` is where your keys point (any length),
/// `sprint` whether the sprint key is held and allowed. Returns the step to take (pixels), already speed-limited.
pub fn step(g: &mut Game, d: Vec2, sprint: bool, dt: f32) -> Vec2 {
    let base = g.rules.player_speed * T * if g.weak_t > 0.0 { 0.6 } else { 1.0 };
    let slide_key = down(KeyCode::LeftControl) || down(KeyCode::RightControl);
    let slide_tap = pressed(KeyCode::LeftControl) || pressed(KeyCode::RightControl);
    B.with(|b| {
        let mut b = b.borrow_mut();
        b.slide_rest = (b.slide_rest - dt).max(0.0);
        let speed = b.vel.length();
        // Start a slide: from a real sprint, on Ctrl.
        if slide_tap && b.slide <= 0.0 && b.slide_rest <= 0.0 && sprint && speed > base * SPRINT * 0.8 && b.air > 0.05 {
            b.slide = SLIDE_T;
            b.vel = b.vel.normalize_or_zero() * speed.max(base * SPRINT) * SLIDE_BOOST;
            g.sfx.step(true);
            g.noise = g.noise.max(1.3);
        }
        if b.slide > 0.0 {
            b.slide -= dt;
            // Steer a little toward where your keys point; the floor takes the speed.
            if d != Vec2::ZERO {
                let want = d.normalize() * b.vel.length();
                let cur = b.vel;
                b.vel = cur + (want - cur) * (SLIDE_STEER * dt).min(1.0);
            }
            b.vel *= (1.0 - dt * 1.6).max(0.0);
            if b.slide <= 0.0 { b.slide_rest = SLIDE_REST; if slide_key { g.sneaking = true; } }
            g.noise = g.noise.max(1.1);
        } else {
            let target = if d == Vec2::ZERO { 0.0 } else if g.sneaking { g.rules.sneak * T } else if sprint { base * SPRINT } else { base * WALK };
            let want = if d == Vec2::ZERO { Vec2::ZERO } else { d.normalize() * target };
            let rate = if want.length() > b.vel.length() { ACCEL } else { DECEL };
            let cur = b.vel;
            b.vel = cur + (want - cur) * (rate * dt).min(1.0);
            if b.vel.length() < 2.0 && d == Vec2::ZERO { b.vel = Vec2::ZERO; }
        }
        let v = b.vel.length() / T;
        b.stride += dt * (4.0 + v * 2.2) * if v > 0.1 { 1.0 } else { 0.0 };
        b.vel * dt
    })
}

/// When you ran into a wall: the speed into it is gone.
pub fn bump(x: bool, y: bool) {
    B.with(|b| { let mut b = b.borrow_mut(); if x { b.vel.x = 0.0; } if y { b.vel.y = 0.0; } });
}

/// The heart and the lungs, every frame you play.
/// An ordinary day (8.0 chapter 8): you breathe without thinking about it, and your heart is calm.
pub fn calm(dt: f32) { B.with(|b| { let mut b = b.borrow_mut(); b.air = 1.0; b.bpm += (68.0 - b.bpm) * (dt * 2.0).min(1.0); }); }

pub fn breathe(g: &mut Game, dt: f32) {
    if tube::robot() || g.lost_control { B.with(|b| { let mut b = b.borrow_mut(); b.air = 1.0; b.bpm = 0.0_f32.max(b.bpm - dt * 10.0); }); return; }
    // Phones and tablets breathe by themselves (the BREATHE button still takes a breath when you want one).
    let auto = settings::with(|s| s.auto_breathe) || pad::touch_mode();
    let key = pressed(KeyCode::B);
    let sprinting = g.sprinting;
    let mut gasped = false;
    let mut breath_noise = 0.0;
    B.with(|b| {
        let mut b = b.borrow_mut();
        let sliding = b.slide > 0.0;
        // The heart: where it's heading, up fast and down slowly.
        let target = 62.0 + g.fear * 55.0 + if sprinting { 48.0 } else if b.vel.length() > T { 10.0 } else { 0.0 } + if sliding { 22.0 } else { 0.0 }
            + (1.0 - b.air).powf(1.5) * 60.0 + if g.infection { g.inf * 25.0 } else { 0.0 } + if g.hidden { 6.0 } else { 0.0 };
        let target = target.min(195.0);
        b.bpm += (target - b.bpm) * (if target > b.bpm { 0.9 } else { 0.18 } * dt).min(1.0);
        // The lungs.
        b.air = (b.air - drain(b.bpm, sprinting) * dt).max(0.0);
        b.next_breath = (b.next_breath - dt).max(0.0);
        b.breathed += dt;
        b.gasp = (b.gasp - dt).max(0.0);
        let want = key || (auto && b.air < 0.45);
        if want && b.next_breath <= 0.0 && b.air < 0.98 {
            b.air = (b.air + breath_size(b.bpm)).min(1.0);
            b.next_breath = breath_gap(b.bpm);
            b.breathed = 0.0;
            // Breathing is heard: a soft breath at rest, panting with a racing heart.
            breath_noise = 0.25 + strain(b.bpm) * 0.9;
        }
        if b.air <= 0.0 {
            // A gasp: you can't not breathe any more.
            b.air = breath_size(b.bpm) * 0.6;
            b.next_breath = 1.2;
            b.breathed = 0.0;
            b.gasp = 1.1;
            b.bpm = (b.bpm + 18.0).min(195.0);
            breath_noise = 1.6;
            gasped = true;
        }
        if !b.told && b.air < 0.6 && !auto {
            b.told = true;
            g.log.push(if pad::touch_mode() { "Breathe: tap BREATHE (it also happens by itself). The faster your heart beats, the smaller each breath.".into() }
                       else { "Breathe: press B. The faster your heart beats, the smaller each breath. (Settings > Controls > Auto-breathe)".into() });
        }
    });
    if breath_noise > 0.0 { g.noise = g.noise.max(breath_noise); }
    if gasped {
        g.fear = (g.fear + 0.12).min(1.0);
        g.log.push("You gasp for air.".into());
        g.sfx.hit();
    }
}

/// Camera height change (slide: down low), the bob, and how much wider the view gets with speed.
pub fn camera() -> (f32, f32, f32) {
    let calm = settings::FULL.reduce_motion;
    B.with(|b| {
        let b = b.borrow();
        let v = b.vel.length() / T;
        let low = if b.slide > 0.0 { -0.55 * (b.slide / SLIDE_T).min(1.0).powf(0.3) } else { 0.0 };
        let bob = if calm || b.slide > 0.0 { 0.0 } else { (b.stride * 2.0).sin().abs() * 0.045 * (v / 4.0).min(1.3) };
        let breath = if calm { 0.0 } else { (1.0 - (b.breathed / 0.8).min(1.0)) * 0.03 };
        let fov = 1.2 + (v / 9.0).min(0.22) + if b.slide > 0.0 { 0.08 } else { 0.0 };
        (low + bob + breath, fov, v)
    })
}

/// The movement vignette, drawn over the 3D view: dark edges when you move (more when fast), and when you're out of
/// air, a darkness that closes in and pulses with your heartbeat.
pub fn vignette(x0: f32, w: f32, h: f32) {
    let b = get();
    let v = b.vel.length() / T;
    let move_k = ((v - 1.0) / 6.0).clamp(0.0, 1.0) * 0.55 + if b.slide > 0.0 { 0.25 } else { 0.0 };
    let beat = ((get_time() as f32 * b.bpm.max(40.0) / 60.0).fract() < 0.12) as i32 as f32;
    let starve = (1.0 - b.air / 0.35).clamp(0.0, 1.0);
    let k = (move_k + starve * (0.55 + 0.25 * beat) + b.gasp * 0.6).min(1.0);
    if k <= 0.01 { return; }
    for i in 0..14 {
        let f = i as f32 / 14.0;
        let e = 10.0 + f * (90.0 + starve * 120.0);
        let a = 0.07 * k * (1.0 - f);
        let c = Color::new(0.0, 0.0, 0.0, a);
        draw_rectangle(x0, 0.0, w, e, c);
        draw_rectangle(x0, h - e, w, e, c);
        draw_rectangle(x0, 0.0, e, h, c);
        draw_rectangle(x0 + w - e, 0.0, e, h, c);
    }
    if b.gasp > 0.0 { draw_rectangle(x0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, b.gasp * 0.35)); }
}

/// The lungs gauge for the HUD: (air, and whether to show the B hint).
pub fn lungs() -> (f32, bool) {
    let b = get();
    (b.air, b.air < 0.45 && !settings::with(|s| s.auto_breathe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_racing_heart_makes_breathing_harder() {
        assert!(breath_size(160.0) < breath_size(70.0) * 0.6, "smaller breaths");
        assert!(breath_gap(160.0) < breath_gap(70.0), "faster, shallower breaths");
        assert!(drain(160.0, true) > drain(70.0, false) * 2.0, "air goes faster");
        assert!(breath_size(195.0) > 0.1, "you can always get some air");
    }
}
