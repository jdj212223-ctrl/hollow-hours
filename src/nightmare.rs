//! NIGHTMARE INFECTION (title: 5), 6.2. It replaced INSANE INFECTION (80 more of them, all fast): not MORE of them,
//! WORSE. The same world as Infection, a little faster and sharper, and two meters that are real now:
//!   - FEAR: rises fast and calms slowly. Darkness, the infected close by, blackouts, being without the family, your
//!     own infection. Scared, you see things: figures at the edge of your light that aren't there (some of them run at
//!     you). The screen shakes, your light shrinks, your heart pounds.
//!   - LIMINALITY: how wrong the world feels. Alone, in empty places, the longer the night goes. High, you hear
//!     footsteps behind you that stop when you stop, the family's radio says things that can't be right, and the
//!     colour drains out of everything.
//!   - JUMPSCARES: they come on their own, more often the more scared you are. Some are a face and a scream. Some are
//!     just the lights going out, and nothing happening. You won't know which.
//! The kind family is still on your side.

use super::*;
use std::cell::{Cell, RefCell};

/// How much harder the infected are (1.0 in every other mode).
pub fn speed(g: &Game) -> f32 { if g.nightmare { 1.12 } else { 1.0 } }
pub fn senses(g: &Game) -> f32 { if g.nightmare { 1.3 } else { 1.0 } }
pub fn spread(g: &Game) -> f32 { if g.nightmare { 1.15 } else { 1.0 } }

/// Something you see that isn't there.
#[derive(Clone, Copy)]
struct Phantom { map: usize, pos: Vec2, life: f32, lunge: bool }

thread_local! {
    static PHANTOMS: RefCell<Vec<Phantom>> = const { RefCell::new(Vec::new()) };
    static NEXT_PHANTOM: Cell<f32> = const { Cell::new(14.0) };
    static NEXT_SCARE: Cell<f32> = const { Cell::new(75.0) };
    static NEXT_RADIO: Cell<f32> = const { Cell::new(80.0) };
    /// Footsteps behind you: seconds left in this stretch, and until the next step.
    static FOLLOW: Cell<f32> = const { Cell::new(0.0) };
    static NEXT_FOLLOW: Cell<f32> = const { Cell::new(40.0) };
    static STEP_T: Cell<f32> = const { Cell::new(0.0) };
    static LAST: Cell<(Vec2, f32)> = const { Cell::new((Vec2::ZERO, 0.0)) };
    /// The lights just went out for no reason (seconds left).
    static BLACK: Cell<f32> = const { Cell::new(0.0) };
}

const RADIO: [&str; 8] = [
    "(radio) Ember: ...are you still there? We've been looking for you for hours.",
    "(radio) Atlas: Don't open the front door. We're all inside. All of us. ...Then who's knocking?",
    "(radio) Verse: The house has one more room than it did this morning. I counted twice.",
    "(radio) Kigo: count us. Five. There were four of us.",
    "(radio) Ember: Why did you walk past me just now? I said your name.",
    "(radio) Atlas: Your footsteps on my map are going the wrong way. Are you walking backwards?",
    "(radio) Verse: I can hear you breathing on this channel. ...You're not holding the radio, are you.",
    "(radio) Clove: I made tea for you. You already drank it. You were here an hour ago. Weren't you?",
];

/// A new Nightmare: nothing seen yet.
pub fn start(g: &mut Game) {
    PHANTOMS.with(|p| p.borrow_mut().clear());
    NEXT_PHANTOM.with(|c| c.set(20.0));
    // HOLLOW_SCARE_NOW=1 (testing): the first jumpscare after 4 seconds, a real one.
    let now = std::env::var("HOLLOW_SCARE_NOW").is_ok();
    NEXT_SCARE.with(|c| c.set(if now { 4.0 } else { rand::gen_range(60.0, 100.0) }));
    NEXT_RADIO.with(|c| c.set(rand::gen_range(70.0, 110.0)));
    NEXT_FOLLOW.with(|c| c.set(rand::gen_range(35.0, 60.0)));
    FOLLOW.with(|c| c.set(0.0));
    BLACK.with(|c| c.set(0.0));
    g.fear = 0.25;
    g.liminality = 0.1;
    g.log.push("NIGHTMARE INFECTION. Your fear and the world's wrongness are real now. Watch both meters.".into());
    g.log.push("Ember (radio): Stay in the light. If you see one of us somewhere we shouldn't be... it isn't us.".into());
}

/// The phantoms to draw on this map: (where, how solid 0..1).
pub fn phantoms(m: usize) -> Vec<(Vec2, f32)> {
    PHANTOMS.with(|p| p.borrow().iter().filter(|f| f.map == m).map(|f| (f.pos, (f.life * 2.0).min(1.0))).collect())
}

/// The lights are out for no reason (0..1, for the overlay).
pub fn black() -> f32 { (BLACK.with(|b| b.get()) * 3.0).min(1.0) }

/// A jumpscare: the face, the scream, every motor you've got.
pub fn jumpscare(g: &mut Game, face: Color, len: f32) {
    g.scare_t = len;
    g.scare_face = face;
    g.fear = (g.fear + 0.35).min(1.0);
    g.vest.play(haptics::Effect::Tense);
    crate::pad::rumble(1.0, 1.0, 0.7);
    crate::xr::buzz(1.0, 0.6);
}

pub fn update(g: &mut Game, dt: f32) {
    if !g.nightmare || g.screen != Screen::Play || g.lost_control { return; }
    let me = g.pos;
    let m = g.map;
    // ---- Fear ----
    let near = g.chars.iter().filter(|c| c.map == m && c.infected && c.stun <= 0.0 && !(c.mimic && c.crazy <= 0.0))
        .map(|c| 1.0 - (c.pos.distance(me) / (10.0 * T)).min(1.0)).fold(0.0f32, f32::max);
    let family = g.chars.iter().any(|c| c.map == m && c.kind && !c.infected && c.pos.distance(me) < 6.0 * T);
    let target = (map_dark(m) * 0.3 + near * 0.85 + hunt::blackout() * 0.45 + if family { 0.0 } else { 0.15 }
        + g.inf * 0.25 + g.liminality * 0.2 + black() * 0.3).min(1.0) * if g.hidden { 0.8 } else { 1.0 };
    g.fear += (target - g.fear) * dt * if target > g.fear { 0.6 } else { 0.12 };
    // ---- Liminality ----
    let anyone = g.chars.iter().any(|c| c.map == m && c.pos.distance(me) < 9.0 * T);
    let lim = (map_liminal(m) * 0.6 + if anyone { 0.0 } else { 0.35 } + (g.survived / 900.0).min(0.3) + hunt::blackout() * 0.2).min(1.0)
        * if family { 0.5 } else { 1.0 };
    g.liminality += (lim - g.liminality) * dt * 0.12;

    // ---- Phantoms: the scared see things ----
    let mut vanished = false;
    let mut lunged = false;
    PHANTOMS.with(|p| {
        let mut p = p.borrow_mut();
        for f in p.iter_mut() {
            f.life -= dt;
            if f.lunge && f.map == m {
                let to = me - f.pos;
                if to.length() > 1.0 { f.pos += to.normalize() * 7.5 * T * dt; }
                if to.length() < 1.4 * T { f.life = 0.0; lunged = true; }
            } else if f.map == m && f.pos.distance(me) < 2.5 * T && f.life > 0.0 {
                f.life = 0.0;
                vanished = true;
            }
        }
        p.retain(|f| f.life > 0.0);
    });
    if lunged { jumpscare(g, Color::new(0.06, 0.09, 0.07, 1.0), 0.9); }
    if vanished { g.sfx.caption("[nothing there]"); }
    if g.fear > 0.4 {
        let next = NEXT_PHANTOM.with(|n| { n.set(n.get() - dt); n.get() });
        if next <= 0.0 {
            NEXT_PHANTOM.with(|n| n.set(rand::gen_range(9.0, 22.0) * (1.4 - g.fear)));
            for _ in 0..30 {
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let pos = me + vec2(a.cos(), a.sin()) * rand::gen_range(5.0, 10.0) * T;
                if pos.x > T && pos.y > T && pos.x < (MW as f32 - 1.0) * T && pos.y < (MH as f32 - 1.0) * T && !solid(m, pos.x, pos.y) {
                    let lunge = g.fear > 0.6 && rand::gen_range(0.0, 1.0) < 0.3;
                    PHANTOMS.with(|p| p.borrow_mut().push(Phantom { map: m, pos, life: rand::gen_range(1.5, 3.5), lunge }));
                    break;
                }
            }
        }
    }

    // ---- Footsteps behind you: they stop when you stop ----
    let (last, last_yaw) = LAST.with(|l| l.get());
    let moving = last != Vec2::ZERO && last.distance(me) > 0.4 * dt * T;
    let turned = (g.yaw - last_yaw).abs() > 2.2 * dt.max(0.001) * 3.0 && g.view3d;
    LAST.with(|l| l.set((me, g.yaw)));
    let follow = FOLLOW.with(|f| f.get());
    if follow > 0.0 {
        FOLLOW.with(|f| f.set(follow - dt));
        if turned && (g.yaw - last_yaw).abs() > 0.3 {
            // You spun around: nothing.
            FOLLOW.with(|f| f.set(0.0));
            g.log.push("You turn around. Nothing there. The footsteps stopped.".into());
        } else if moving {
            let s = STEP_T.with(|s| { s.set(s.get() - dt); s.get() });
            if s <= 0.0 { STEP_T.with(|s| s.set(0.42)); g.sfx.step(true); }
        }
    } else if g.liminality > 0.45 {
        let next = NEXT_FOLLOW.with(|n| { n.set(n.get() - dt); n.get() });
        if next <= 0.0 {
            NEXT_FOLLOW.with(|n| n.set(rand::gen_range(30.0, 60.0)));
            FOLLOW.with(|f| f.set(rand::gen_range(6.0, 12.0)));
            STEP_T.with(|s| s.set(0.6));
            g.sfx.caption("[footsteps behind you. They stop when you stop.]");
        }
    }

    // ---- The radio says things that can't be right ----
    if g.liminality > 0.55 {
        let next = NEXT_RADIO.with(|n| { n.set(n.get() - dt); n.get() });
        if next <= 0.0 {
            NEXT_RADIO.with(|n| n.set(rand::gen_range(70.0, 130.0)));
            g.sfx.radio();
            g.log.push(RADIO[rand::gen_range(0, RADIO.len())].into());
        }
    }

    // ---- Jumpscares, on their own ----
    let b = BLACK.with(|b| b.get());
    if b > 0.0 {
        BLACK.with(|c| c.set((b - dt).max(0.0)));
        if b - dt <= 0.0 { g.sfx.caption("[...nothing. The lights come back.]"); }
    }
    let pace = if std::env::var("HOLLOW_SCARE_NOW").is_ok() { 1.0 } else { 0.5 + g.fear };
    let next = NEXT_SCARE.with(|n| { n.set(n.get() - dt * pace); n.get() });
    if next <= 0.0 && !g.hidden && g.scare_t <= 0.0 {
        NEXT_SCARE.with(|n| n.set(rand::gen_range(55.0, 130.0)));
        if rand::gen_range(0.0, 1.0) < 0.3 && std::env::var("HOLLOW_SCARE_NOW").is_err() {
            // The fake-out: the lights cut, your heart, and nothing.
            BLACK.with(|c| c.set(1.6));
            g.sfx.heart(1.0);
            crate::pad::rumble(0.6, 0.0, 0.15);
        } else {
            let face = g.chars.iter().filter(|c| c.infected).nth(rand::gen_range(0, 6)).map(|c| c.color).unwrap_or(Color::new(0.1, 0.12, 0.1, 1.0));
            jumpscare(g, face, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phantoms_and_the_blackout_start_empty() {
        PHANTOMS.with(|p| p.borrow_mut().clear());
        BLACK.with(|b| b.set(0.0));
        assert!(phantoms(0).is_empty());
        assert_eq!(black(), 0.0);
        PHANTOMS.with(|p| p.borrow_mut().push(Phantom { map: 2, pos: Vec2::ZERO, life: 1.0, lunge: false }));
        assert!(phantoms(0).is_empty(), "a phantom only shows on its own map");
        assert_eq!(phantoms(2).len(), 1);
        PHANTOMS.with(|p| p.borrow_mut().clear());
    }
}
