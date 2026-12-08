//! 7.0: the infected think as a pack (Infection mode, offline or as the host; never in a Peaceful world).
//!  - Pack calls: the moment one spots you it shrieks, and every infected within earshot on that floor comes running.
//!  - Prediction: when they lose sight of you they don't stop where they saw you last. They run on to where you
//!    were heading, then search around it.
//!  - Hiding memory: they remember the furniture you hid behind. Hide in the same place twice and, once they lose
//!    you, they come to check it. If you're still there, they find you.

use super::*;
use std::cell::RefCell;

/// What the pack remembers over one game.
#[derive(Default)]
struct Mind {
    /// Each infected: did it see you last frame, its shriek cooldown, and whether it already searched since losing you.
    seeing: Vec<bool>,
    call_cd: Vec<f32>,
    searched: Vec<bool>,
    /// Where you hid (map, tile) and how many times.
    spots: Vec<(usize, (i32, i32), u32)>,
    was_hidden: bool,
    said_call: f32,
    said_spot: f32,
}

thread_local! { static MIND: RefCell<Mind> = RefCell::new(Mind::default()); }

/// How far a shriek carries (tiles).
const CALL_RANGE: f32 = 12.0;

fn tile_of(p: Vec2) -> (i32, i32) { ((p.x / T) as i32, (p.y / T) as i32) }

/// Should the pack act this frame?
fn active(g: &Game) -> bool { g.infection && !g.peaceful && !g.after && !guest(g) && g.screen == Screen::Play }

/// After the chase decisions: shrieks, prediction, checking hiding spots.
pub fn update(g: &mut Game, dt: f32) {
    if !active(g) { return; }
    let n = g.chars.len();
    let heading = hunt::heading();
    let me = g.pos;
    let hidden_now = g.hidden;
    let tile_now = tile_of(me);
    let map_now = g.map;
    let mut logs: Vec<String> = vec![];
    let mut found_you = false;
    let mut shriek = false;
    MIND.with(|m| {
        let m = &mut *m.borrow_mut();
        m.seeing.resize(n, false);
        m.call_cd.resize(n, 0.0);
        m.searched.resize(n, false);
        m.said_call = (m.said_call - dt).max(0.0);
        m.said_spot = (m.said_spot - dt).max(0.0);
        // Remember each time you go into hiding.
        if hidden_now && !m.was_hidden {
            if let Some(s) = m.spots.iter_mut().find(|s| s.0 == map_now && s.1 == tile_now) { s.2 += 1; } else { m.spots.push((map_now, tile_now, 1)); }
        }
        m.was_hidden = hidden_now;
        let mut callers: Vec<(usize, Vec2, Vec2)> = vec![];
        for i in 0..n {
            m.call_cd[i] = (m.call_cd[i] - dt).max(0.0);
            let c = &g.chars[i];
            if !c.infected || c.mimic || c.stun > 0.0 || combat::is_robot(c) { m.seeing[i] = false; continue; }
            let sees = c.crazy > 0.0 && c.lost == 0.0;
            if sees && !m.seeing[i] && m.call_cd[i] <= 0.0 && c.map == map_now {
                callers.push((c.map, c.pos, c.chase));
                m.call_cd[i] = 20.0;
            }
            if sees { m.searched[i] = false; }
            m.seeing[i] = sees;
        }
        // Pack calls: the others nearby come to where the caller saw you.
        for (cm, cp, target) in &callers {
            let mut came = 0;
            for c in g.chars.iter_mut() {
                if !c.infected || c.mimic || c.stun > 0.0 || c.map != *cm || c.crazy > 0.0 || combat::is_robot(c) { continue; }
                if c.pos.distance(*cp) < CALL_RANGE * T {
                    c.chase = *target;
                    c.crazy = 4.0;
                    came += 1;
                }
            }
            if came > 0 {
                shriek = true;
                if m.said_call <= 0.0 {
                    m.said_call = 45.0;
                    logs.push(if came == 1 { "A shriek. Something else answers it.".into() } else { format!("A shriek. {came} of them answer it.") });
                }
            }
        }
        // Lost you: run on to where you were heading, or to a place you've hidden twice.
        for i in 0..n {
            let c = &mut g.chars[i];
            if !c.infected || c.mimic || c.stun > 0.0 || c.crazy <= 0.0 || c.lost < 0.25 || m.searched[i] { continue; }
            m.searched[i] = true;
            let favourite = m.spots.iter().filter(|s| s.0 == c.map && s.2 >= 2)
                .map(|s| vec2(s.1 .0 as f32 + 0.5, s.1 .1 as f32 + 0.5) * T)
                .filter(|p| p.distance(c.pos) < 10.0 * T)
                .min_by(|a, b| a.distance(c.pos).total_cmp(&b.distance(c.pos)));
            if let Some(p) = favourite {
                c.chase = p;
                c.crazy = c.crazy.max(5.0);
                if m.said_spot <= 0.0 && c.map == map_now {
                    m.said_spot = 60.0;
                    logs.push(format!("{} goes straight for where you hid last time. It remembers.", c.name));
                }
                continue;
            }
            if heading != Vec2::ZERO {
                for k in [4.0, 3.0, 2.0] {
                    let p = c.chase + heading * k * T;
                    if !solid(c.map, p.x, p.y) { c.chase = p; c.crazy = c.crazy.max(3.0); break; }
                }
            }
        }
        // Checking a spot you're hiding in right now: they find you.
        if hidden_now && m.spots.iter().any(|s| s.0 == map_now && s.1 == tile_now && s.2 >= 2) {
            found_you = g.chars.iter().any(|c| c.infected && !c.mimic && c.stun <= 0.0 && c.map == map_now && c.crazy > 0.0 && c.pos.distance(me) < 1.1 * T);
        }
    });
    if shriek { g.sfx.sting(); }
    if found_you {
        g.hidden = false;
        logs.push("It pulls the furniture away. You hid here before.".into());
        for c in g.chars.iter_mut().filter(|c| c.infected && c.map == map_now && c.pos.distance(me) < 12.0 * T) { c.chase = me; c.crazy = 3.0; }
    }
    g.log.extend(logs);
}

/// A new game: they forget.
pub fn reset() { MIND.with(|m| *m.borrow_mut() = Mind::default()); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hiding_spots_count_up() {
        reset();
        MIND.with(|m| {
            let m = &mut *m.borrow_mut();
            m.spots.push((0, (3, 4), 1));
            if let Some(s) = m.spots.iter_mut().find(|s| s.0 == 0 && s.1 == (3, 4)) { s.2 += 1; }
            assert_eq!(m.spots[0].2, 2);
        });
        reset();
        MIND.with(|m| assert!(m.borrow().spots.is_empty()));
    }
}
