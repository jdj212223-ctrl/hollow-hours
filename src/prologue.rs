//! 8.0 chapter 6: the night starts while you play. After the story intro, Infection opens in the living room with the
//! family, and the first minutes happen around you:
//!   calm (tea, rain, small talk) -> the radio ("don't let anyone in. even if you know them.") and the lights flicker
//!   -> three knocks at the front door -> the door opens by itself, and someone from the house stands there
//!   -> "That's not them anymore. HIDE. NOW." You have ten seconds to get next to the couch or a bed and press H
//!   while it walks toward you. Hidden: it stands right beside you, sniffs, and leaves. Not hidden: it lunges
//!   (and Clawd is in the room). Then: THE NIGHT BEGINS, and the game is the game.
//! Enter skips it. Offline Infection only (online rooms start as they always did). Everyone else infected waits,
//! frozen, far away, until it's over.

use super::*;
use std::cell::RefCell;

#[derive(Default)]
struct Pro {
    armed: bool,
    on: bool,
    t: f32,
    step: u32,
    first: Option<usize>,
    hide_t: f32,
    outcome: Option<bool>,
    end_t: f32,
    banner: f32,
}

thread_local! { static P: RefCell<Pro> = RefCell::new(Pro::default()); }

const DOOR: Vec2 = Vec2::new(1.5, 10.5);
const HIDE_FOR: f32 = 10.0;

/// The next Infection game opens with the prologue (the story intro calls this).
pub fn arm() { P.with(|p| p.borrow_mut().armed = true); }
pub fn active() -> bool { P.with(|p| p.borrow().on) }
/// "HIDE. NOW." and the countdown (for the Hue lights).
pub fn hiding() -> bool { P.with(|p| { let p = p.borrow(); p.on && (6..=7).contains(&p.step) }) }
/// It's lunging at you (you didn't hide): the one moment in the prologue Clawd may step in.
pub fn lunging() -> bool { P.with(|p| { let p = p.borrow(); p.on && p.step == 8 && p.outcome == Some(false) }) }

/// At the start of an Infection game: set the room up if it's armed.
pub fn begin(g: &mut Game) {
    let armed = P.with(|p| std::mem::take(&mut p.borrow_mut().armed));
    P.with(|p| *p.borrow_mut() = Pro::default());
    if !armed || g.net.is_some() || g.nightmare || g.peaceful || maps_len() < 2 { return; }
    // You, in the living room. The family around you. Clawd too.
    g.map = 0;
    g.pos = vec2(6.5, 14.5) * T;
    let spots = [("Ember", 4.5, 14.5), ("Kigo", 10.5, 12.5), ("Atlas", 2.5, 15.5), ("Clawd", 8.5, 15.5), ("Verse", 11.5, 14.5)];
    for (n, x, y) in spots {
        if let Some(c) = g.chars.iter_mut().find(|c| c.name == n && !c.infected) { c.map = 0; c.pos = vec2(x, y) * T; c.target = c.pos; }
    }
    // The one at the door: someone from the house, waiting out on the beach until it's time.
    let first = ["Spark", "Twin", "Forge", "Palette"].iter().find_map(|n| g.chars.iter().position(|c| c.name == *n && c.infected && !c.mimic))
        .or_else(|| g.chars.iter().position(|c| c.infected && !c.mimic));
    if let Some(i) = first {
        let c = &mut g.chars[i];
        c.map = 1;
        c.pos = vec2(20.5, 9.5) * T;
        c.target = c.pos;
    }
    P.with(|p| { let mut p = p.borrow_mut(); p.on = true; p.first = first; });
}

fn say(g: &mut Game, who: &str, line: &str) {
    if let Some(c) = g.chars.iter_mut().find(|c| c.name == who && !c.infected) {
        c.bubble = line.into();
        c.bubble_t = 5.0;
    }
    g.log.push(format!("{who}: {line}"));
}

fn end(g: &mut Game) {
    P.with(|p| { let mut p = p.borrow_mut(); p.on = false; p.banner = 3.5; });
    // A scare, not a lost game: whatever it managed in the first minute stays small, and the one from the door
    // runs back out into the night (Clawd made sure of that).
    g.inf = g.inf.min(0.12);
    let first = P.with(|p| p.borrow().first);
    if let Some(i) = first {
        if g.chars[i].map == 0 {
            let c = &mut g.chars[i];
            c.map = 1; c.pos = vec2(20.5, 9.5) * T; c.target = c.pos; c.crazy = 0.0; c.stun = 2.0;
            g.log.push(format!("{} runs back out into the rain.", c.name));
        }
    }
    g.log.push("THE NIGHT BEGINS.".into());
}

/// Every frame of an Infection game, before the infected move.
pub fn update(g: &mut Game, dt: f32) {
    P.with(|p| { let mut p = p.borrow_mut(); p.banner = (p.banner - dt).max(0.0); });
    if !active() { return; }
    g.inf = g.inf.min(0.12);
    let first = P.with(|p| p.borrow().first);
    // Everyone else infected waits, frozen.
    for (k, c) in g.chars.iter_mut().enumerate() {
        if c.infected && Some(k) != first { c.stun = c.stun.max(0.3); c.crazy = 0.0; c.target = c.pos; }
    }
    if pressed(KeyCode::Enter) || pressed(KeyCode::KpEnter) {
        if let Some(i) = first { if g.chars[i].map == 0 { let c = &mut g.chars[i]; c.map = 1; c.pos = vec2(20.5, 9.5) * T; c.stun = 1.0; c.crazy = 0.0; } }
        end(g);
        return;
    }
    let (t, step) = P.with(|p| { let mut p = p.borrow_mut(); p.t += dt; (p.t, p.step) });
    let next = |s: u32| P.with(|p| p.borrow_mut().step = s);
    let fam = |g: &Game, n: &str| g.chars.iter().any(|c| c.name == n && !c.infected);
    let pick = |g: &Game, want: [&'static str; 3]| want.into_iter().find(|n| fam(g, n)).unwrap_or("Ember");
    match step {
        0 if t > 1.5 => { let w = pick(g, ["Ember", "Clove", "Atlas"]); say(g, w, "Tea's still warm. Sit with us a while."); next(1); }
        1 if t > 5.5 => { let w = pick(g, ["Kigo", "Verse", "Lumen"]); say(g, w, "It's raining again. I like it when it rains."); next(2); }
        2 if t > 8.0 => {
            // The calm minutes teach the one thing you'll need: breathing.
            let w = pick(g, ["Lumen", "Ember", "Atlas"]);
            if body::get().air < 0.75 && !settings::with(|s| s.auto_breathe) && !pad::touch_mode() { say(g, w, "You're holding your breath. Breathe. (B)"); }
            else { say(g, w, "Good. Slow breaths. In here you're safe."); }
            next(25);
        }
        25 if t > 10.5 => { let w = pick(g, ["Clawd", "Forge", "Quill"]); say(g, w, "all quiet tonight. zero bugs."); next(3); }
        3 if t > 12.5 => {
            g.sfx.radio();
            g.log.push("(radio) ...if you can hear this, stay inside. Don't let anyone in. Even if you know them. Even if they call your na-".into());
            next(4);
        }
        4 if t > 20.0 => { g.sfx.bang(); g.log.push("Three knocks at the front door.".into()); let w = pick(g, ["Atlas", "Ember", "Clove"]); say(g, w, "...Who knocks at this hour?"); next(5); }
        5 if t > 24.0 => {
            if let Some(i) = first {
                let c = &mut g.chars[i];
                c.map = 0; c.pos = DOOR * T; c.target = c.pos; c.stun = 3.0; c.crazy = 0.0;
                let name = c.name;
                g.sfx.door();
                g.log.push("The front door opens by itself.".into());
                let w = pick(g, ["Verse", "Kigo", "Lumen"]);
                say(g, w, &format!("...{name}? Is that you?"));
            }
            next(6);
        }
        6 if t > 27.5 => {
            let name = first.map(|i| g.chars[i].name).unwrap_or("that");
            let w = pick(g, ["Ember", "Atlas", "Clove"]);
            say(g, w, &format!("That's not {name} anymore. HIDE. NOW."));
            g.fear = (g.fear + 0.4).min(1.0);
            g.sfx.sting();
            P.with(|p| p.borrow_mut().hide_t = HIDE_FOR);
            next(7);
        }
        7 => {
            // It walks toward you, slowly. You have until the count runs out.
            let left = P.with(|p| { let mut p = p.borrow_mut(); p.hide_t -= dt; p.hide_t });
            if let Some(i) = first {
                let c = &mut g.chars[i];
                c.stun = c.stun.max(0.3);
                let to = g.pos - c.pos;
                if to.length() > 1.3 * T {
                    let step = to.normalize() * 1.1 * T * dt;
                    let n = c.pos + step;
                    if !solid(0, n.x, c.pos.y) { c.pos.x = n.x; }
                    if !solid(0, c.pos.x, n.y) { c.pos.y = n.y; }
                    c.target = c.pos + step;
                }
            }
            if left <= 0.0 {
                if g.hidden {
                    g.log.push("It stands right beside you. It breathes in, slowly... and turns away.".into());
                    P.with(|p| { let mut p = p.borrow_mut(); p.outcome = Some(true); p.end_t = 6.0; });
                } else {
                    // Seen. It lunges. (Clawd is in the room.)
                    if let Some(i) = first { let c = &mut g.chars[i]; c.stun = 0.0; c.crazy = 5.0; c.chase = g.pos; c.lost = 0.0; c.sprint = 2.0; }
                    g.sfx.scream();
                    g.log.push("It sees you. It lunges.".into());
                    // ...and Clawd is faster: in between you and it, right now.
                    let pos = g.pos;
                    let from = first.map(|i| g.chars[i].pos).unwrap_or(pos);
                    let between = pos + (from - pos).normalize_or(vec2(-1.0, 0.0)) * 0.6 * T;
                    if let Some(c) = g.chars.iter_mut().find(|c| c.name == "Clawd" && !c.infected) {
                        c.map = 0; c.pos = between; c.target = between;
                        g.log.push("...and Clawd is faster.".into());
                    }
                    P.with(|p| { let mut p = p.borrow_mut(); p.outcome = Some(false); p.end_t = 6.0; });
                }
                next(8);
            }
        }
        8 => {
            let (won, left) = P.with(|p| { let mut p = p.borrow_mut(); p.end_t -= dt; (p.outcome == Some(true), p.end_t) });
            if won {
                // It leaves the way it came.
                if let Some(i) = first {
                    let c = &mut g.chars[i];
                    c.stun = c.stun.max(0.3);
                    if c.map == 0 {
                        let to = DOOR * T - c.pos;
                        if to.length() < 0.6 * T { c.map = 1; c.pos = vec2(20.5, 9.5) * T; }
                        else { let n = c.pos + to.normalize() * 1.4 * T * dt; if !solid(0, n.x, n.y) { c.pos = n; } }
                        c.target = c.pos;
                    }
                }
            }
            // Flung: it's had enough. A moment later it runs.
            let flung = !won && first.is_some_and(|i| g.chars[i].stun > 0.5);
            if flung && left > 2.5 { P.with(|p| p.borrow_mut().end_t = 2.5); }
            if left <= 0.0 { end(g); }
        }
        _ => {}
    }
}

/// What's on screen: the countdown to hide, the skip hint, and the title when the night begins.
pub fn draw(x0: f32, w: f32, h: f32) {
    let (on, step, hide_t, banner) = P.with(|p| { let p = p.borrow(); (p.on, p.step, p.hide_t, p.banner) });
    if on {
        if step == 7 {
            let t = format!("HIDE   {}", hide_t.ceil().max(0.0) as i32);
            let tw = measure_text(&t, None, 46, 1.0).width;
            draw_text(&t, x0 + w / 2.0 - tw / 2.0 + 2.0, 92.0, 46.0, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text(&t, x0 + w / 2.0 - tw / 2.0, 90.0, 46.0, Color::new(1.0, 0.3, 0.25, 1.0));
            let s = "get next to the couch or a bed, then press H";
            let sw = measure_text(s, None, 17, 1.0).width;
            draw_text(s, x0 + w / 2.0 - sw / 2.0, 116.0, 17.0, Color::new(0.95, 0.9, 0.9, 0.95));
        }
        let k = "Enter: skip";
        draw_text(k, x0 + w - measure_text(k, None, 14, 1.0).width - 16.0, h - 14.0, 14.0, Color::new(0.8, 0.82, 0.88, 0.6));
    }
    if banner > 0.0 {
        let a = (banner / 0.8).min(1.0).min((3.5 - banner) / 0.5);
        let t = "THE NIGHT BEGINS";
        let tw = measure_text(t, None, 54, 1.0).width;
        draw_rectangle(x0, h / 2.0 - 50.0, w, 80.0, Color::new(0.0, 0.0, 0.0, 0.55 * a));
        draw_text(t, x0 + w / 2.0 - tw / 2.0, h / 2.0 + 8.0, 54.0, Color::new(0.95, 0.93, 0.9, a));
    }
}
