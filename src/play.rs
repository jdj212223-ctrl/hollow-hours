//! 8.0 chapter 5: how you play. Three new ways the night goes:
//!  - Hiding is a held breath. Hidden, you're still a body: an infected right next to your hiding spot can hear your
//!    heart if it's racing (the faster, the further), and your breathing (B) if you breathe. Hold it, calm down, and
//!    hope your air lasts: a gasp gives you away. Found, you're pulled out ("It heard your heart.").
//!  - Throwing (T): a can, a bottle, whatever's lying around. It lands where you're looking (or where you last walked
//!    in 2D) and clatters, and the infected nearby who don't see you go to look. Three to start; you pick up junk as
//!    the night goes on (one more every minute, up to five).
//!  - 3:28 AM: the lights die, and every infected stops dead and listens, for 28 seconds. Any sound louder than
//!    sneaking (sprinting, sliding, a breath, a gasp, a can) and they all come at once. Stay still and silent and it
//!    passes. Once a night.
//! Infection games only, and only the host decides it (online, everyone sees the result through the world updates).

use super::*;
use std::cell::RefCell;

/// How far a racing heart carries, at most (tiles), when you're hidden.
const HEART_REACH: f32 = 2.2;
/// 3:28 in game seconds (2 seconds = 1 game minute, from 23:00).
const THREE_28: f32 = (4.0 * 60.0 + 28.0) * 2.0;
const SILENCE: f32 = 28.0;

#[derive(Default)]
struct Play {
    cans: u32,
    junk_t: f32,
    /// Cans lying where they landed: (map, where, seconds since).
    landed: Vec<(usize, Vec2, f32)>,
    /// 3:28: seconds left of the silence, and whether it's been this night.
    silence: f32,
    happened: bool,
    heard: bool,
    hint_t: f32,
}

thread_local! { static P: RefCell<Play> = RefCell::new(Play { cans: 3, ..Default::default() }); }

pub fn reset() { P.with(|p| *p.borrow_mut() = Play { cans: 3, ..Default::default() }); }

/// How loud your heart is while you hide (as "noise", for the infected's hearing): only racing hearts, only close.
pub fn heart_noise(g: &Game) -> f32 {
    if !g.hidden { return 0.0; }
    let bpm = body::get().bpm;
    let k = ((bpm - 95.0) / 70.0).clamp(0.0, 1.0);
    k * HEART_REACH / g.rules.hearing.max(0.1)
}

/// The 3:28 silence is on (the lights are out and they're listening).
pub fn silent() -> bool { P.with(|p| p.borrow().silence > 0.0) }
pub fn cans() -> u32 { P.with(|p| p.borrow().cans) }

/// Every frame of an Infection game.
pub fn update(g: &mut Game, dt: f32) {
    if !g.infection || g.peaceful || g.after { return; }
    let host = !guest(g);
    // Junk to throw: one more every minute, up to five.
    P.with(|p| {
        let mut p = p.borrow_mut();
        p.junk_t += dt;
        if p.junk_t > 60.0 { p.junk_t = 0.0; if p.cans < 5 { p.cans += 1; } }
        for c in p.landed.iter_mut() { c.2 += dt; }
        p.landed.retain(|c| c.2 < 25.0);
        p.hint_t = (p.hint_t - dt).max(0.0);
    });
    // T: throw.
    if pressed(KeyCode::T) && g.screen == Screen::Play && !g.hidden && !g.lost_control && host { throw(g); }

    // Hidden: can they hear you?
    if g.hidden && host {
        let heart = heart_noise(g) * g.rules.hearing * T;
        let breath = g.noise * g.rules.hearing * T * 0.6;
        let near = g.chars.iter().enumerate().filter(|(_, c)| c.infected && c.map == g.map && c.stun <= 0.0 && !c.mimic)
            .map(|(k, c)| (k, c.pos.distance(g.pos))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        if let Some((k, d)) = near {
            if d < 4.0 * T && P.with(|p| p.borrow().hint_t) <= 0.0 {
                P.with(|p| p.borrow_mut().hint_t = 12.0);
                g.log.push("Something's right outside. Hold your breath. Slow your heart.".into());
            }
            let by_heart = d < heart && d < HEART_REACH * T;
            let by_breath = d < breath && d < 3.0 * T;
            if by_heart || by_breath {
                g.hidden = false;
                let c = &mut g.chars[k];
                c.crazy = 4.0;
                c.chase = g.pos;
                c.lost = 0.0;
                g.fear = (g.fear + 0.35).min(1.0);
                g.sfx.sting();
                g.log.push(if by_heart { format!("{} heard your heart.", c.name) } else { format!("{} heard you breathe.", c.name) });
            }
        }
    }

    // 3:28.
    let start = !P.with(|p| p.borrow().happened) && g.clock >= THREE_28 && g.clock < THREE_28 + 60.0;
    if start {
        P.with(|p| { let mut p = p.borrow_mut(); p.happened = true; p.silence = SILENCE; p.heard = false; });
        g.log.push("3:28. The lights go out. Everything stops. Something is listening.".into());
        g.sfx.bang();
    }
    if silent() {
        let left = P.with(|p| { let mut p = p.borrow_mut(); p.silence -= dt; p.silence });
        let heard = P.with(|p| p.borrow().heard);
        if host && !heard {
            // Frozen, listening.
            for c in g.chars.iter_mut().filter(|c| c.infected && !c.mimic) {
                c.target = c.pos;
                c.crazy = 0.0;
                c.stun = c.stun.max(0.15);
            }
            // Louder than sneaking (0.3 lets the softest breath at rest through) and they all come.
            if g.noise > 0.45 && !g.lost_control {
                P.with(|p| p.borrow_mut().heard = true);
                for c in g.chars.iter_mut().filter(|c| c.infected && !c.mimic && c.map == g.map) {
                    c.stun = 0.0;
                    c.crazy = 8.0;
                    c.chase = g.pos;
                    c.lost = 0.0;
                    c.sprint = 3.0;
                }
                g.fear = 1.0;
                g.sfx.scream();
                g.log.push("They heard you. All of them.".into());
            }
        }
        if left <= 0.0 {
            P.with(|p| p.borrow_mut().silence = 0.0);
            if !P.with(|p| p.borrow().heard) { g.log.push("The lights come back. Whatever was listening has moved on.".into()); }
        }
    }
}

/// Throws a can: where you're looking (3D) or where you last walked (2D), up to 7 tiles, stopping at a wall.
fn throw(g: &mut Game) {
    if P.with(|p| p.borrow().cans) == 0 { g.log.push("Nothing left to throw. You'll find more.".into()); return; }
    let dir = if g.view3d { vec2(g.yaw.cos(), g.yaw.sin()) } else { body::get().vel.normalize_or(vec2(1.0, 0.0)) };
    let mut at = g.pos;
    for _ in 0..28 {
        let next = at + dir * 0.25 * T;
        if solid(g.map, next.x, next.y) { break; }
        at = next;
    }
    P.with(|p| { let mut p = p.borrow_mut(); p.cans -= 1; p.landed.push((g.map, at, 0.0)); });
    g.sfx.hit();
    // Whoever is close to where it lands, and isn't already after you, goes to look.
    let mut lured = 0;
    for c in g.chars.iter_mut().filter(|c| c.infected && !c.mimic && c.map == g.map && c.stun <= 0.0) {
        if c.pos.distance(at) < 9.0 * T && c.crazy <= 0.0 {
            c.crazy = 2.5;
            c.chase = at;
            c.lost = 0.0;
            lured += 1;
        }
    }
    g.noise = g.noise.max(0.35);
    g.log.push(match lured { 0 => "The can clatters across the floor. Nothing comes.".into(), 1 => "The can clatters. Something goes to look.".into(), n => format!("The can clatters. {n} of them go to look.") });
}

/// The cans lying on this map, in 3D: small and silver.
pub fn draw_cans3d(m: usize) {
    P.with(|p| {
        for (map, at, _) in p.borrow().landed.iter().filter(|c| c.0 == m) {
            let _ = map;
            let c = vec3(at.x / T, 0.06, at.y / T);
            draw_cylinder(c, 0.05, 0.05, 0.14, None, Color::new(0.7, 0.72, 0.75, 1.0));
        }
    });
}

/// The 3:28 dark, over the 3D view: nearly black, the flashlight just a dim pool, and a small reminder.
pub fn draw_dark(x0: f32, w: f32, h: f32) {
    let left = P.with(|p| p.borrow().silence);
    if left <= 0.0 { return; }
    let k = ((SILENCE - left) / 1.5).min(1.0).min(left / 1.5);
    draw_rectangle(x0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.82 * k));
    let heard = P.with(|p| p.borrow().heard);
    let t = if heard { "RUN.".to_string() } else { format!("3:28   don't make a sound   {}", left.ceil() as i32) };
    let tw = measure_text(&t, None, 18, 1.0).width;
    draw_text(&t, x0 + w / 2.0 - tw / 2.0, h - 30.0, 18.0, if heard { Color::new(1.0, 0.3, 0.25, k) } else { Color::new(0.75, 0.8, 0.9, 0.8 * k) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_twenty_eight_is_at_three_twenty_eight() {
        let mins = (THREE_28 / 2.0) as i32;
        assert_eq!(((23 + mins / 60) % 24, mins % 60), (3, 28));
    }
}
