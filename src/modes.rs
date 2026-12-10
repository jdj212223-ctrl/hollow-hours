//! 8.0 chapter 9: more ways to play Infection (title: 6 and 7).
//!   BLACKOUT: the power's gone. Everything is dark except your flashlight, a circle in front of you, and it
//!     flickers when one of them is close (slowly: never a strobe).
//!   HUNTED: every 45 seconds the house's old Helix system pings your position to all of them, and every one of
//!     them comes running for a while. Hide before the ping, or keep moving.

use super::*;
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mode { #[default] Normal, Blackout, Hunted }

thread_local! {
    static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
    static PING: Cell<f32> = const { Cell::new(45.0) };
    static FLASH: Cell<f32> = const { Cell::new(0.0) };
}

pub fn mode() -> Mode { MODE.with(|m| m.get()) }
/// HUNTED pinged in the last two seconds.
pub fn pinged() -> bool { mode() == Mode::Hunted && PING.with(|p| p.get()) > PING_EVERY - 2.0 }
pub fn set(m: Mode) { MODE.with(|x| x.set(m)); PING.with(|p| p.set(45.0)); }

const PING_EVERY: f32 = 45.0;

pub fn update(g: &mut Game, dt: f32) {
    if !g.infection { return; }
    match mode() {
        Mode::Hunted => {
            let left = PING.with(|p| { p.set(p.get() - dt); p.get() });
            if left <= 0.0 {
                PING.with(|p| p.set(PING_EVERY));
                g.sfx.radio();
                g.log.push(if g.hidden { "PING. They know which room. Stay still.".into() } else { "PING. Every one of them knows where you are.".into() });
                let (me, map) = (g.pos, g.map);
                for c in g.chars.iter_mut().filter(|c| c.infected && c.stun <= 0.0) {
                    if c.map == map && !g.hidden { c.target = me; c.crazy = c.crazy.max(6.0); }
                    else if c.map == map { c.target = me + vec2(rand::gen_range(-3.0, 3.0), rand::gen_range(-3.0, 3.0)) * T; }
                }
            }
        }
        Mode::Blackout => {
            // The flashlight flickers when one of them is close (at most twice a second).
            let near = g.chars.iter().any(|c| c.infected && c.map == g.map && c.pos.distance(g.pos) < 5.0 * T);
            FLASH.with(|f| f.set(if near { f.get() + dt } else { 0.0 }));
        }
        Mode::Normal => {}
    }
}

/// Over the 3D view.
pub fn draw(g: &Game, x0: f32, w: f32, h: f32) {
    if !g.infection || g.screen != Screen::Play { return; }
    match mode() {
        Mode::Blackout => {
            let t = FLASH.with(|f| f.get());
            // Flicker: off for a moment, twice a second at most, only while one of them is close.
            let off = t > 0.0 && (t * 2.0).fract() < 0.12;
            let r = if off { 40.0 } else { h * 0.32 };
            let (cx, cy) = (x0 + w / 2.0, h / 2.0 + 20.0);
            let dark = Color::new(0.0, 0.0, 0.01, 1.0);
            // Everything outside the circle is dark; the edge is soft.
            draw_rectangle(x0, 0.0, w, cy - r, dark);
            draw_rectangle(x0, cy + r, w, h - cy - r, dark);
            draw_rectangle(x0, cy - r, cx - r - x0, 2.0 * r, dark);
            draw_rectangle(cx + r, cy - r, x0 + w - cx - r, 2.0 * r, dark);
            let steps = 40;
            for i in 0..steps {
                let a0 = i as f32 / steps as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / steps as f32 * std::f32::consts::TAU;
                // fill the corners between the circle and its square
                let p0 = vec2(cx + a0.cos() * r, cy + a0.sin() * r);
                let p1 = vec2(cx + a1.cos() * r, cy + a1.sin() * r);
                let q0 = vec2(cx + a0.cos() * r * 1.45, cy + a0.sin() * r * 1.45);
                let q1 = vec2(cx + a1.cos() * r * 1.45, cy + a1.sin() * r * 1.45);
                draw_triangle(p0, q0, q1, dark);
                draw_triangle(p0, q1, p1, dark);
            }
            for k in 0..8 {
                let rr = r * (1.0 - k as f32 * 0.03);
                draw_circle_lines(cx, cy, rr, r * 0.03 + 1.0, Color::new(0.0, 0.0, 0.01, 0.5 * (1.0 - k as f32 / 8.0)));
            }
            let s = "BLACKOUT";
            draw_text(s, x0 + 16.0, 30.0, 16.0, Color::new(0.7, 0.75, 0.85, 0.6));
        }
        Mode::Hunted => {
            let left = PING.with(|p| p.get());
            let s = format!("HUNTED  ·  next ping {}", left.ceil() as i32);
            let warn = left < 8.0;
            draw_text(&s, x0 + w / 2.0 - measure_text(&s, None, 18, 1.0).width / 2.0, 30.0, 18.0,
                if warn { Color::new(1.0, 0.35, 0.3, 1.0) } else { Color::new(0.8, 0.85, 0.95, 0.8) });
        }
        Mode::Normal => {}
    }
}
