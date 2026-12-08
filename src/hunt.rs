//! 5.0: the infected hunt better (Infection mode, offline or as the host).
//!  - Flanking: when two or more chase you on the same map, the extra ones don't follow in a line. They run to
//!    where you're GOING (your speed, a second and a half ahead) and come at you from the sides.
//!  - Watchers: one in seven infected only moves when you're not looking at it. In your flashlight it stands
//!    perfectly still. Turn away and it rushes. You'll hear a screech when you turn back and it's closer.
//!  - Blackouts: every few minutes the power dies for about 20 seconds. The world goes black past your beam, the
//!    infected move faster, and if your Hue lights are linked, your real room drops to a deep red glow.

use super::*;
use std::cell::{Cell, RefCell};

thread_local! {
    static LAST_POS: Cell<Option<Vec2>> = const { Cell::new(None) };
    static VEL: Cell<Vec2> = const { Cell::new(Vec2::ZERO) };
    /// Seconds until the next blackout, and how long the current one has left.
    static NEXT_OUT: Cell<f32> = const { Cell::new(170.0) };
    static OUT: Cell<f32> = const { Cell::new(0.0) };
    /// Watchers: how close each one was when you last looked at it (to screech when it got closer).
    static SEEN_AT: RefCell<Vec<(usize, f32)>> = const { RefCell::new(vec![]) };
    static SCREECH_CD: Cell<f32> = const { Cell::new(0.0) };
    /// 6.2: where you're TRYING to go this frame (your keys or your stick, before walls stop you), and whether it
    /// came from a controller stick.
    static INTENT: Cell<(Vec2, bool)> = const { Cell::new((Vec2::ZERO, false)) };
    /// 6.2: which way you dodge when one gets close (-1 = to its left, +1 = to its right): they learn it.
    static DODGE: Cell<f32> = const { Cell::new(0.0) };
    static READ_SAID: Cell<f32> = const { Cell::new(0.0) };
}

/// 6.2: the player's input this frame (world direction), and whether a controller stick gave it.
pub fn intent(dir: Vec2, stick: bool) { INTENT.with(|i| i.set((dir.normalize_or_zero(), stick))); }

/// 7.0: which way you're heading (unit vector, or zero when you stand still), for the pack to predict.
pub fn heading() -> Vec2 { let v = VEL.with(|s| s.get()); if v.length() > 0.5 * T { v.normalize() } else { Vec2::ZERO } }

const OUT_LEN: f32 = 20.0;

/// Is this one a Watcher?
pub fn watcher(i: usize, c: &Character) -> bool {
    c.infected && !c.mimic && !combat::is_robot(c) && i % 7 == 3
}

/// The power is out right now (0..1: how deep into the blackout, for fading in and out).
pub fn blackout() -> f32 {
    let left = OUT.with(|o| o.get());
    if left <= 0.0 { return 0.0; }
    let gone = OUT_LEN - left;
    (gone / 1.5).min(left / 2.0).clamp(0.0, 1.0)
}

/// What your Hue lights do during a blackout.
pub fn hue() -> Option<hue::Look> { if blackout() > 0.3 { Some(hue::Look::Blackout) } else { None } }

/// Are you looking at this point (in your flashlight)?
fn looking_at(g: &Game, p: Vec2) -> bool {
    let to = p - g.pos;
    let d = to.length() / T;
    if d > 14.0 || !sees_at(g.map, g.pos, p, false, 14.0) { return false; }
    if !g.view3d { return d < 8.0; }
    let look = vec2(g.yaw.cos(), g.yaw.sin());
    to.normalize_or_zero().dot(look) > 0.82
}

/// Before everyone moves: flankers pick where you're going; the Watchers you're looking at freeze.
/// Returns the frozen ones (index, where they stand) for `after`.
pub fn before(g: &mut Game, dt: f32) -> Vec<(usize, Vec2)> {
    if !g.infection || guest(g) || g.screen != Screen::Play { return vec![]; }
    // Your speed (smoothed), to know where you're heading.
    let v = LAST_POS.with(|l| l.get()).map(|p| (g.pos - p) / dt.max(0.001)).unwrap_or(Vec2::ZERO);
    LAST_POS.with(|l| l.set(Some(g.pos)));
    let vel = VEL.with(|s| { let n = s.get() * 0.9 + v * 0.1; s.set(n); n });
    // Blackouts.
    let out = OUT.with(|o| o.get());
    if out > 0.0 {
        OUT.with(|o| o.set((out - dt).max(0.0)));
        if out - dt <= 0.0 { g.log.push("The power comes back. Something moved while it was out.".into()); }
    } else {
        let next = NEXT_OUT.with(|n| { n.set(n.get() - dt); n.get() });
        if next <= 0.0 {
            NEXT_OUT.with(|n| n.set(rand::gen_range(150.0, 260.0)));
            OUT.with(|o| o.set(OUT_LEN));
            g.sfx.sting();
            g.log.push("THE POWER'S OUT. Stay in your light.".into());
        }
    }
    // Flanking: the closest chaser follows you; the others aim ahead of you, off to either side.
    let me = g.pos;
    let mut chasers: Vec<usize> = (0..g.chars.len()).filter(|&i| {
        let c = &g.chars[i];
        c.infected && c.map == g.map && c.crazy > 0.0 && c.stun <= 0.0 && !watcher(i, c) && c.chase.distance(me) < 2.0 * T
    }).collect();
    chasers.sort_by(|&a, &b| g.chars[a].pos.distance(me).total_cmp(&g.chars[b].pos.distance(me)));
    let ahead = me + vel * 1.5;
    let dir = (ahead - me).normalize_or_zero();
    let side = vec2(-dir.y, dir.x);
    for (k, &i) in chasers.iter().enumerate().skip(1) {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let spot = ahead + side * s * 2.5 * T;
        // Only if that spot is open and it's not already on top of you.
        if g.chars[i].pos.distance(me) > 2.5 * T && !solid(g.map, spot.x, spot.y) { g.chars[i].chase = spot; }
    }
    // 6.2: the closest one reads you. With a controller it reads the stick itself (where you're about to go, before
    // you get there); either way it learns which way you dodge and cuts that way. You will get juked.
    let (want, stick) = INTENT.with(|i| i.get());
    if let Some(&i) = chasers.first() {
        let c = &g.chars[i];
        let to_me = me - c.pos;
        let d = to_me.length() / T;
        if want != Vec2::ZERO && d < 7.0 {
            // Learn: a sideways move while it's close is a dodge.
            let across = to_me.normalize_or_zero().perp_dot(want);
            if d < 4.0 && across.abs() > 0.5 {
                DODGE.with(|b| b.set((b.get() * 0.97 + across.signum() * 0.03 * if stick { 2.0 } else { 1.0 }).clamp(-1.0, 1.0)));
            }
            let skill = if g.nightmare { 1.0 } else { 0.6 } * if stick { 1.0 } else { 0.55 };
            let lead = want * (1.0 + d * 0.25) * T * skill;
            let bias = to_me.normalize_or_zero().perp() * DODGE.with(|b| b.get()) * 1.4 * T * skill;
            let spot = me + lead + bias;
            if !solid(g.map, spot.x, spot.y) && d > 1.2 { g.chars[i].chase = spot; }
            let said = READ_SAID.with(|r| r.get());
            READ_SAID.with(|r| r.set((said - dt).max(0.0)));
            if stick && d < 3.0 && said <= 0.0 && DODGE.with(|b| b.get()).abs() > 0.35 {
                READ_SAID.with(|r| r.set(90.0));
                g.log.push(format!("{} moved before you did. It's reading your controller.", g.chars[i].name));
                crate::pad::rumble(0.3, 0.9, 0.25);
            }
        }
    }
    // Watchers: they always stalk you on your map; while you look, they don't move at all.
    let mut frozen = vec![];
    SCREECH_CD.with(|c| c.set((c.get() - dt).max(0.0)));
    let hidden = g.hidden || g.disguise_t > 0.0 || g.lost_control;
    for i in 0..g.chars.len() {
        if !watcher(i, &g.chars[i]) || g.chars[i].map != g.map || g.chars[i].stun > 0.0 { continue; }
        let p = g.chars[i].pos;
        if !hidden && p.distance(me) < 16.0 * T { g.chars[i].crazy = g.chars[i].crazy.max(1.0); g.chars[i].chase = me; }
        if looking_at(g, p) {
            frozen.push((i, p));
            let d = p.distance(me) / T;
            let before = SEEN_AT.with(|s| s.borrow().iter().find(|(j, _)| *j == i).map(|x| x.1));
            if let Some(b) = before {
                if d < b - 3.0 && d < 6.0 && SCREECH_CD.with(|c| c.get()) <= 0.0 {
                    g.sfx.sting();
                    g.log.push(format!("{} is closer. You didn't see it move.", g.chars[i].name));
                    SCREECH_CD.with(|c| c.set(6.0));
                }
            }
            SEEN_AT.with(|s| { let mut s = s.borrow_mut(); s.retain(|(j, _)| *j != i); s.push((i, d)); });
        }
    }
    frozen
}

/// After everyone moved: the frozen Watchers go back to exactly where they stood; the unseen ones (and everyone,
/// in a blackout) get an extra step.
pub fn after(g: &mut Game, frozen: &[(usize, Vec2)], dt: f32) {
    if !g.infection || guest(g) || g.screen != Screen::Play { return; }
    let dark = blackout();
    let speed = g.rules.infected_speed * T;
    for i in 0..g.chars.len() {
        if let Some((_, p)) = frozen.iter().find(|(j, _)| *j == i) {
            g.chars[i].pos = *p;
            continue;
        }
        let c = &g.chars[i];
        if !c.infected || c.crazy <= 0.0 || c.stun > 0.0 || c.map != g.map { continue; }
        let extra = if watcher(i, c) { 0.9 } else { 0.0 } + dark * 0.35;
        if extra <= 0.0 { continue; }
        let to = c.chase - c.pos;
        if to.length() < 1.0 { continue; }
        let step = to.normalize() * speed * extra * dt;
        let c = &mut g.chars[i];
        if !solid(c.map, c.pos.x + step.x, c.pos.y) { c.pos.x += step.x; }
        if !solid(c.map, c.pos.x, c.pos.y + step.y) { c.pos.y += step.y; }
    }
}

/// A new game: no blackout carried over.
pub fn reset() {
    OUT.with(|o| o.set(0.0));
    // HOLLOW_BLACKOUT_NOW=1 (for testing): the first blackout after 5 seconds.
    NEXT_OUT.with(|n| n.set(if std::env::var("HOLLOW_BLACKOUT_NOW").is_ok() { 5.0 } else { rand::gen_range(150.0, 260.0) }));
    LAST_POS.with(|l| l.set(None));
    DODGE.with(|b| b.set(0.0));
    SEEN_AT.with(|s| s.borrow_mut().clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blackouts_fade_in_and_out() {
        OUT.with(|o| o.set(0.0));
        assert_eq!(blackout(), 0.0);
        OUT.with(|o| o.set(OUT_LEN));
        assert!(blackout() < 0.05, "it starts dark slowly");
        OUT.with(|o| o.set(OUT_LEN / 2.0));
        assert_eq!(blackout(), 1.0, "pitch black in the middle");
        OUT.with(|o| o.set(0.5));
        assert!(blackout() < 0.3, "the lights come back gently");
        OUT.with(|o| o.set(0.0));
    }
}
