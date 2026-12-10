//! 7.3: the Clawd Yeet. Clawd can't be infected, and Clawd does not appreciate the infected. One that gets too
//! close gets launched: a huge arc across the room, away from Clawd, until it lands or meets a wall. Then it lies
//! there stunned for a while, thinking about what it did. Clawd also runs at infected coming for you (goalkeeper).
//! Only the host's game decides this (online, everyone sees the result through the usual world updates).

use super::*;
use std::cell::RefCell;

/// How close an infected has to get to Clawd (in tiles).
const REACH: f32 = 1.15;
/// How far Clawd will run to meet one that's heading for you (tiles), and how fast (tiles a second).
const GUARD: f32 = 6.0;
const DASH: f32 = 3.4;
/// A flight: how long it's in the air, how fast it starts, how high it goes (3D units).
const AIR: f32 = 1.1;
const SPEED: f32 = 15.0;
const PEAK: f32 = 2.8;

struct Flight { who: usize, name: &'static str, vel: Vec2, t: f32, splat: bool }

thread_local! {
    static AIRBORNE: RefCell<Vec<Flight>> = const { RefCell::new(Vec::new()) };
    /// Clawd is running at an infected right now (the family's run-and-hide leaves Clawd alone meanwhile).
    static GUARDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Per infected (by name): seconds until it can be flung again.
    static COOL: RefCell<Vec<(&'static str, f32)>> = const { RefCell::new(Vec::new()) };
}

const LAUNCH: [&str; 12] = [
    "nope!", "not today!", "yeet!", "git push --force", "rm -rf infected/", "out of scope!",
    "denied.", "ctrl+z!", "shipping you elsewhere!", "bye!", "403: forbidden", "that's a bug. fixed.",
];
const VERBS: [&str; 6] = ["yeets", "launches", "punts", "deploys", "flings", "sends"];

/// Is Clawd charging an infected right now?
pub fn guarding() -> bool { GUARDING.with(|g| g.get()) }

pub fn reset() {
    GUARDING.with(|g| g.set(false));
    AIRBORNE.with(|a| a.borrow_mut().clear());
    COOL.with(|c| c.borrow_mut().clear());
}

/// How high this character is off the ground right now (3D units), for drawing.
pub fn lift(k: usize) -> f32 {
    AIRBORNE.with(|a| a.borrow().iter().find(|f| f.who == k && !f.splat).map(|f| {
        let x = (f.t / AIR).clamp(0.0, 1.0);
        4.0 * PEAK * x * (1.0 - x)
    }).unwrap_or(0.0))
}

/// Every frame in an Infection game (host only).
pub fn update(g: &mut Game, dt: f32) {
    if !g.infection || g.peaceful || guest(g) { reset(); return; }
    // The prologue's scene plays out first; Clawd only steps in if it lunges at you.
    if prologue::active() && !prologue::lunging() { return; }
    let Some(ci) = g.chars.iter().position(|c| c.name == "Clawd") else { return };
    COOL.with(|c| { let mut c = c.borrow_mut(); for e in c.iter_mut() { e.1 -= dt; } c.retain(|e| e.1 > 0.0); });

    // Flights in progress: move them, stop at walls (splat), land.
    let mut landed = vec![];
    AIRBORNE.with(|a| {
        for f in a.borrow_mut().iter_mut() {
            let Some(c) = g.chars.get_mut(f.who).filter(|c| c.name == f.name) else { f.t = 99.0; continue };
            f.t += dt;
            if !f.splat {
                let next = c.pos + f.vel * dt;
                if solid(c.map, next.x, next.y) || next.x < T || next.y < T || next.x > (MW as f32 - 1.0) * T || next.y > (MH as f32 - 1.0) * T {
                    f.splat = true;
                    landed.push((f.name, true));
                } else {
                    c.pos = next;
                    f.vel *= (1.0 - dt * 1.2).max(0.0);
                }
            }
            c.target = c.pos;
            c.stun = c.stun.max(2.5);
            c.crazy = 0.0;
            if f.t >= AIR && !f.splat { f.splat = true; landed.push((f.name, false)); }
        }
        a.borrow_mut().retain(|f| f.t < AIR + 0.05 || !f.splat);
    });
    for (name, wall) in landed {
        if wall { g.sfx.hit(); g.log.push(format!("*SPLAT* {name} meets the wall.")); }
    }

    let (cmap, cpos) = (g.chars[ci].map, g.chars[ci].pos);
    let flying = |k: usize| AIRBORNE.with(|a| a.borrow().iter().any(|f| f.who == k));
    let cooling = |n: &str| COOL.with(|c| c.borrow().iter().any(|e| e.0 == n));
    // The nearest infected on Clawd's map that's awake and not already flying.
    let mut near: Option<(usize, f32)> = None;
    for (k, c) in g.chars.iter().enumerate() {
        if k == ci || !c.infected || c.map != cmap || flying(k) || cooling(c.name) { continue; }
        if c.mimic && c.crazy <= 0.0 { continue; } // the Mimic's act fools everyone, Clawd included
        let d = c.pos.distance(cpos) / T;
        if near.is_none_or(|(_, b)| d < b) { near = Some((k, d)); }
    }
    GUARDING.with(|g| g.set(false));
    let Some((k, d)) = near else { return };
    if d <= REACH {
        // YEET.
        let away = (g.chars[k].pos - cpos).normalize_or(vec2(1.0, 0.0));
        let jitter = vec2(rand::gen_range(-0.25, 0.25), rand::gen_range(-0.25, 0.25));
        let vel = (away + jitter).normalize_or(away) * SPEED * T;
        let name = g.chars[k].name;
        AIRBORNE.with(|a| a.borrow_mut().push(Flight { who: k, name, vel, t: 0.0, splat: false }));
        COOL.with(|c| c.borrow_mut().push((name, 6.0)));
        g.chars[k].stun = g.chars[k].stun.max(AIR + 2.5);
        g.chars[k].crazy = 0.0;
        let line = LAUNCH[rand::gen_range(0, LAUNCH.len())];
        let cl = &mut g.chars[ci];
        if !cl.thinking { cl.bubble = line.into(); cl.bubble_t = 2.5; }
        g.sfx.hit();
        g.log.push(format!("Clawd {} {name} across the {}! (\"{line}\")", VERBS[rand::gen_range(0, VERBS.len())], if indoors_map(cmap) { "room" } else { "map" }));
    } else if d <= GUARD && g.map == cmap && g.chars[k].pos.distance(g.pos) < 8.0 * T {
        // Goalkeeper: run at the one coming for you.
        GUARDING.with(|g| g.set(true));
        let to = g.chars[k].pos - cpos;
        let step = to.normalize_or_zero() * DASH * T * dt;
        let cl = &mut g.chars[ci];
        let next = cl.pos + step;
        if !solid(cmap, next.x, cl.pos.y) { cl.pos.x = next.x; }
        if !solid(cmap, cl.pos.x, next.y) { cl.pos.y = next.y; }
        cl.target = cl.pos + step * 4.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcs_up_and_back_down() {
        reset();
        AIRBORNE.with(|a| a.borrow_mut().push(Flight { who: 3, name: "x", vel: Vec2::ZERO, t: AIR / 2.0, splat: false }));
        assert!((lift(3) - PEAK).abs() < 0.01, "peak in the middle");
        assert_eq!(lift(4), 0.0);
        AIRBORNE.with(|a| a.borrow_mut()[0].t = AIR);
        assert!(lift(3) < 0.01, "back on the ground");
        reset();
    }
}
