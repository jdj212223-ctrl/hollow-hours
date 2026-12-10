//! The look for every screen (7.2: Frutiger Aero; before that 7.0's "night signal"). Near-black blue-grey rooms, bone-white type,
//! amber signal lights, sharp cards with corner brackets, hairline rules, segmented meters and a fine film grain.
//! It still gets infected along with you: the colours drain into sick green,
//! the text glitches, scanlines and tears creep in, and when every Claude AI is corrupted it bleeds red.
//! `set_rot` (once a frame, from main) says how corrupted things are; every helper here follows it, and
//! `overlay` (drawn over everything, last) adds the vignette, scanlines and tears. Reduce motion stops the shaking,
//! and the tears only flash with flashing lights allowed.

use super::*;
use std::cell::Cell;

pub const ACCENT: Color = Color::new(0.55, 0.92, 0.30, 1.0);
pub const WARM: Color = Color::new(0.36, 0.84, 1.0, 1.0);
pub const INK: Color = Color::new(0.95, 0.98, 1.0, 1.0);
pub const SOFT: Color = Color::new(0.72, 0.82, 0.92, 1.0);
pub const DIM: Color = Color::new(0.47, 0.57, 0.70, 1.0);
pub const GOOD: Color = Color::new(0.55, 0.92, 0.55, 1.0);
pub const BAD: Color = Color::new(0.98, 0.52, 0.45, 1.0);
pub const LEFT: f32 = 64.0;

const SICK: Color = Color::new(0.42, 0.98, 0.38, 1.0);
const SICK_INK: Color = Color::new(0.78, 0.98, 0.76, 1.0);
const BLOOD: Color = Color::new(0.95, 0.06, 0.08, 1.0);

thread_local! {
    static ROT: Cell<f32> = const { Cell::new(0.0) };
    static BLEED: Cell<f32> = const { Cell::new(0.0) };
}

/// How corrupted the interface is (0 cozy .. 1 fully infected), and whether every Claude AI is gone (blood red).
/// Eases toward the target so it creeps instead of jumping.
pub fn set_rot(target: f32, all_gone: bool, dt: f32) {
    let k = (dt * 1.5).min(1.0);
    ROT.with(|r| r.set(r.get() + (target.clamp(0.0, 1.0) - r.get()) * k));
    BLEED.with(|b| b.set(b.get() + (if all_gone { 1.0 } else { 0.0 } - b.get()) * k));
}
pub fn rot() -> f32 { ROT.with(|r| r.get()) }
fn bleed() -> f32 { BLEED.with(|b| b.get()) }

fn a(c: Color, k: f32) -> Color { Color::new(c.r, c.g, c.b, c.a * k) }
pub fn mix(x: Color, y: Color, k: f32) -> Color {
    let k = k.clamp(0.0, 1.0);
    Color::new(x.r + (y.r - x.r) * k, x.g + (y.g - x.g) * k, x.b + (y.b - x.b) * k, x.a + (y.a - x.a) * k)
}
/// A colour as the infection sees it: drained toward green, then toward blood red.
pub fn tint(c: Color) -> Color {
    let g = mix(c, Color::new(c.r * 0.35 + SICK.r * 0.4, c.g * 0.35 + SICK.g * 0.6, c.b * 0.35 + SICK.b * 0.4, c.a), rot() * 0.85);
    mix(g, Color::new(BLOOD.r, BLOOD.g * 0.5 + g.g * 0.1, BLOOD.b, c.a), bleed() * 0.8)
}
// 6.0 REBORN: after the black hole every screen is starlight instead of lamplight: violet, ice blue, pale silver.
const R_ACCENT: Color = Color::new(0.68, 0.52, 1.0, 1.0);
const R_WARM: Color = Color::new(0.48, 0.86, 1.0, 1.0);
const R_INK: Color = Color::new(0.93, 0.94, 1.0, 1.0);
const R_SOFT: Color = Color::new(0.66, 0.68, 0.84, 1.0);
const R_DIM: Color = Color::new(0.44, 0.45, 0.6, 1.0);
fn reb() -> bool { crate::reborn::on() }
fn pick(old: Color, new: Color) -> Color { if reb() { new } else { old } }
pub fn accent() -> Color { mix(mix(pick(ACCENT, R_ACCENT), SICK, rot()), BLOOD, bleed()) }
pub fn warm() -> Color { mix(mix(pick(WARM, R_WARM), SICK, rot()), BLOOD, bleed()) }
pub fn ink() -> Color { mix(mix(pick(INK, R_INK), SICK_INK, rot() * 0.8), Color::new(1.0, 0.82, 0.8, 1.0), bleed()) }
pub fn soft() -> Color { tint(pick(SOFT, R_SOFT)) }
pub fn dim() -> Color { tint(pick(DIM, R_DIM)) }
fn bg() -> Color { mix(mix(pick(Color::new(0.02, 0.07, 0.15, 1.0), Color::new(0.025, 0.02, 0.06, 1.0)), Color::new(0.02, 0.07, 0.03, 1.0), rot()), Color::new(0.09, 0.0, 0.01, 1.0), bleed()) }
/// The dark behind menus and cards (night blue-grey before, deep space after the black hole).
pub fn shade() -> Color { pick(Color::new(0.03, 0.08, 0.16, 1.0), Color::new(0.03, 0.025, 0.07, 1.0)) }
/// A card's fill.
fn card() -> Color { mix(pick(Color::new(0.07, 0.16, 0.27, 1.0), Color::new(0.07, 0.065, 0.14, 1.0)), Color::new(0.03, 0.09, 0.045, 1.0), rot()) }

/// The game's version as "7.0".
pub fn short_version() -> String { env!("CARGO_PKG_VERSION").split('.').take(2).collect::<Vec<_>>().join(".") }

/// Amber corner brackets around a box (the 7.0 signature).
pub fn brackets(x: f32, y: f32, w: f32, h: f32, len: f32, th: f32, c: Color) {
    // 7.2 Aero: no corner brackets any more: a rounded outline with a soft glow round it.
    let r = (len * 0.7).max(6.0).min(w / 2.0).min(h / 2.0);
    rrect_lines(x - 2.0, y - 2.0, w + 4.0, h + 4.0, r + 2.0, th + 2.0, a(c, 0.14));
    rrect_lines(x, y, w, h, r, th.max(1.0), a(c, 0.85));
}

/// 7.2 Aero: the shine on glass: the top half of a box, white fading down to nothing, with a bright edge.
pub fn gloss(x: f32, y: f32, w: f32, h: f32, r: f32, k: f32) {
    let hh = h * 0.5;
    let n = 24;
    for i in 0..n {
        let f = i as f32 / n as f32;
        let inset = if f < 0.25 { r * (1.0 - f / 0.25).powf(2.0) * 0.7 } else { 0.0 };
        draw_rectangle(x + inset + 1.0, y + 1.0 + hh * f, (w - 2.0 * inset - 2.0).max(0.0), hh / n as f32 + 0.5, Color::new(1.0, 1.0, 1.0, k * 0.15 * (1.0 - f) * (1.0 - f)));
    }
    draw_rectangle(x + r, y + 1.0, (w - 2.0 * r).max(0.0), 1.0, Color::new(1.0, 1.0, 1.0, k * 0.45));
}

/// 7.2 Aero: a soap bubble (a clear ball, a white highlight, a pink-green rim).
pub fn soap(x: f32, y: f32, r: f32, k: f32) {
    draw_circle(x, y, r, Color::new(0.7, 0.9, 1.0, 0.07 * k));
    draw_circle_lines(x, y, r, 1.0, Color::new(0.85, 0.95, 1.0, 0.35 * k));
    draw_circle(x - r * 0.38, y - r * 0.4, r * 0.24, Color::new(1.0, 1.0, 1.0, 0.65 * k));
    draw_circle(x + r * 0.35, y + r * 0.42, r * 0.12, Color::new(1.0, 0.7, 0.95, 0.35 * k));
}

/// Fine film grain (still with reduce motion), heavier as it rots.
fn grain(k: f32) {
    let (x0, w) = (-margin(), vw());
    let tick = if calm() { 0.0 } else { (get_time() as f32 * 18.0).floor() };
    let n = 220 + (rot().max(bleed()) * 300.0) as u32;
    for i in 0..n {
        let h = (i as f32 * 12.9898 + tick * 78.233).sin() * 43758.547;
        let (fx, fy) = (h.fract().abs(), (h * 1.618).fract().abs());
        let l = if i % 2 == 0 { 1.0 } else { 0.0 };
        draw_rectangle(x0 + fx * w, fy * VH, 1.5, 1.5, Color::new(l, l, l, k * (0.5 + 0.5 * (h * 3.1).fract().abs())));
    }
}

pub fn calm() -> bool { settings::FULL.reduce_motion }

/// A small shake (more as it rots); none with reduce motion.
pub fn jitter(seed: f32) -> Vec2 {
    let r = rot().max(bleed());
    if r < 0.35 || calm() { return Vec2::ZERO; }
    let t = (get_time() as f32 * 14.0).floor() + seed * 7.3;
    let n = |v: f32| ((v * 12.9898).sin() * 43758.547).fract() - 0.5;
    if n(t * 1.7) > 0.5 - r * 0.45 { vec2(n(t) * 6.0 * r, n(t + 3.1) * 2.0 * r) } else { Vec2::ZERO }
}

/// The game's pixel font has no arrow symbols: spell them out.
pub fn arrows(s: &str) -> String {
    s.replace("↑↓", "Up/Down").replace("←→", "Left/Right").replace('↑', "Up").replace('↓', "Down").replace('←', "Left").replace('→', "Right")
}

/// Text that glitches as it rots: now and then letters flip to blocks and symbols.
pub fn glitch(s: &str) -> String {
    let s = &arrows(s);
    let r = rot().max(bleed() * 0.6);
    if r < 0.3 { return s.to_string(); }
    let t = (get_time() as f32 * 9.0).floor();
    const JUNK: [char; 8] = ['#', '%', '&', '$', '@', '?', '/', '\\'];
    s.chars().enumerate().map(|(i, c)| {
        let h = (((i as f32 + t * 3.7) * 78.233).sin() * 43758.547).fract().abs();
        if c != ' ' && h < (r - 0.3) * 0.06 { JUNK[(h * 1000.0) as usize % JUNK.len()] } else { c }
    }).collect()
}

/// Text in the current look: glitched, and split into red and green ghosts as it rots.
pub fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    let s = glitch(s);
    let r = rot().max(bleed());
    let j = jitter(x + y);
    if r > 0.45 && !calm() {
        let o = (r - 0.45) * 4.0;
        draw_text(&s, x + j.x - o, y + j.y, size, Color::new(1.0, 0.1, 0.2, 0.35 * c.a));
        draw_text(&s, x + j.x + o, y + j.y, size, Color::new(0.2, 1.0, 0.4, 0.35 * c.a));
    }
    draw_text(&s, x + j.x, y + j.y, size, c);
}

/// A rounded box (no overlapping parts, so see-through colours stay even).
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    // 7.2 Aero: nothing is sharp.
    let r = r.max(if w > 24.0 && h > 16.0 { 8.0 } else { r }).min(w / 2.0).min(h / 2.0).max(0.0);
    if r < 1.0 { draw_rectangle(x, y, w, h, c); return; }
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    use std::f32::consts::{FRAC_PI_2, PI};
    const N: usize = 6;
    for (cx, cy, a0) in [(x + r, y + r, PI), (x + w - r, y + r, -FRAC_PI_2), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, FRAC_PI_2)] {
        for k in 0..N {
            let (p, q) = (a0 + k as f32 / N as f32 * FRAC_PI_2, a0 + (k + 1) as f32 / N as f32 * FRAC_PI_2);
            draw_triangle(vec2(cx, cy), vec2(cx + r * p.cos(), cy + r * p.sin()), vec2(cx + r * q.cos(), cy + r * q.sin()), c);
        }
    }
}
/// A rounded outline.
pub fn rrect_lines(x: f32, y: f32, w: f32, h: f32, r: f32, th: f32, c: Color) {
    let r = r.max(if w > 24.0 && h > 16.0 { 8.0 } else { r }).min(w / 2.0).min(h / 2.0);
    draw_line(x + r, y, x + w - r, y, th, c);
    draw_line(x + r, y + h, x + w - r, y + h, th, c);
    draw_line(x, y + r, x, y + h - r, th, c);
    draw_line(x + w, y + r, x + w, y + h - r, th, c);
    let arc = |cx: f32, cy: f32, a0: f32| {
        for k in 0..6 {
            let (p, q) = (a0 + k as f32 / 6.0 * std::f32::consts::FRAC_PI_2, a0 + (k + 1) as f32 / 6.0 * std::f32::consts::FRAC_PI_2);
            draw_line(cx + r * p.cos(), cy + r * p.sin(), cx + r * q.cos(), cy + r * q.sin(), th, c);
        }
    };
    use std::f32::consts::PI;
    arc(x + r, y + r, PI); arc(x + w - r, y + r, -PI / 2.0); arc(x + w - r, y + h - r, 0.0); arc(x + r, y + h - r, PI / 2.0);
}

/// 8.0 chapter 2: every menu is a HollowOS window. The night wallpaper (the aurora, the moon, the family on the hill),
/// a glass window around the screen with its name in the title bar (`header` writes it), and a taskbar along the
/// bottom where the key hints live. After the black hole (reborn), the old look stays.
pub fn backdrop() {
    aurora();
    if reb() { return; }
    let t = get_time() as f32;
    night(t);
    let (x, y, w, h) = window_rect();
    window(x, y, w, h);
    taskbar();
}

/// The menu window's place on the canvas.
pub fn window_rect() -> (f32, f32, f32, f32) { (LEFT - 36.0, 12.0, VW - 2.0 * (LEFT - 36.0), VH - 12.0 - 54.0) }

/// A HollowOS window: shadow, a blue glass frame with a shiny title bar, a dark glass body.
pub fn window(x: f32, y: f32, w: f32, h: f32) {
    rrect(x + 5.0, y + 9.0, w, h, 10.0, Color::new(0.0, 0.0, 0.0, 0.45));
    rrect(x, y, w, h, 10.0, a(mix(Color::new(0.16, 0.42, 0.62, 1.0), Color::new(0.1, 0.3, 0.12, 1.0), rot()), 0.93));
    gloss(x, y, w, 60.0, 10.0, 1.5);
    rrect(x + 8.0, y + 32.0, w - 16.0, h - 40.0, 6.0, a(card(), 0.97));
    rrect_lines(x, y, w, h, 10.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.45));
    // A small ghost where a window's icon goes, and a dim Esc where its close button would be.
    let (gx, gy) = (x + 20.0, y + 16.0);
    draw_circle(gx, gy - 2.0, 6.0, WHITE);
    draw_rectangle(gx - 6.0, gy - 2.0, 12.0, 8.0, WHITE);
    let k = "Esc";
    let kw = measure_text(k, None, 13, 1.0).width + 14.0;
    rrect(x + w - kw - 12.0, y + 6.0, kw, 20.0, 5.0, Color::new(0.78, 0.22, 0.18, 0.9));
    gloss(x + w - kw - 12.0, y + 6.0, kw, 20.0, 5.0, 1.5);
    draw_text(k, x + w - kw - 5.0, y + 20.0, 13.0, WHITE);
}

/// The taskbar along the bottom: a glossy start orb, and the clock (always 3:28 here).
pub fn taskbar() {
    let (x0, w0) = (-margin(), vw());
    let ty = VH - 44.0;
    for k in 0..8 {
        let f = k as f32 / 8.0;
        draw_rectangle(x0, ty + 44.0 * f, w0, 44.0 / 8.0 + 1.0, mix(Color::new(0.08, 0.2, 0.32, 0.94), Color::new(0.02, 0.06, 0.12, 0.97), f));
    }
    gloss(x0, ty, w0, 44.0, 0.0, 1.4);
    draw_rectangle(x0, ty, w0, 1.0, Color::new(1.0, 1.0, 1.0, 0.35));
    let (ox, oy) = (x0 + 30.0, ty + 22.0);
    draw_circle(ox, oy, 19.0, Color::new(0.1, 0.45, 0.75, 1.0));
    draw_circle(ox, oy, 16.0, Color::new(0.2, 0.62, 0.95, 1.0));
    draw_ellipse(ox, oy - 7.0, 12.0, 6.0, 0.0, Color::new(1.0, 1.0, 1.0, 0.4));
    draw_circle(ox, oy, 5.0, WHITE);
    draw_rectangle(ox - 5.0, oy, 10.0, 6.0, WHITE);
    let clock = "3:28 AM";
    let cw = measure_text(clock, None, 16, 1.0).width;
    text(clock, x0 + w0 - 14.0 - cw, ty + 28.0, 16.0, ink());
}

/// The HollowOS night: a pale moon and the family on the hill, far away. Every 30 seconds one of them is closer.
pub fn night(t: f32) {
    let moon = vec2(VW * 0.8, 90.0);
    for k in 0..6 { draw_circle(moon.x, moon.y, 34.0 + k as f32 * 14.0, Color::new(0.8, 0.9, 1.0, 0.025)); }
    draw_circle(moon.x, moon.y, 32.0, Color::new(0.88, 0.93, 0.98, 0.9));
    draw_circle(moon.x + 9.0, moon.y - 5.0, 28.0, Color::new(0.5, 0.62, 0.75, 0.35));
    let close = ((t / 30.0) as usize) % 9;
    for i in 0..9 {
        let x = VW * 0.38 + i as f32 * 34.0;
        let near = i == close && t > 20.0;
        let s = if near { 1.6 } else { 1.0 };
        let y = VH - 104.0 - (((x + margin()) / vw()) * std::f32::consts::PI).sin() * 44.0 + if near { 26.0 } else { 0.0 };
        let c = Color::new(0.02, 0.04, 0.06, 0.92);
        draw_rectangle(x - 6.0 * s, y - 22.0 * s, 12.0 * s, 16.0 * s, c);
        draw_circle(x, y - 28.0 * s, 6.0 * s, c);
        draw_rectangle(x - 5.0 * s, y - 6.0 * s, 3.0 * s, 8.0 * s, c);
        draw_rectangle(x + 2.0 * s, y - 6.0 * s, 3.0 * s, 8.0 * s, c);
        if near && (t * 0.5).fract() < 0.95 {
            draw_circle(x - 2.0 * s, y - 29.0 * s, 1.0 * s, Color::new(0.55, 1.0, 0.5, 0.9));
            draw_circle(x + 2.0 * s, y - 29.0 * s, 1.0 * s, Color::new(0.55, 1.0, 0.5, 0.9));
        }
    }
}

/// The 7.2 aurora: a dark room at night. A faint floor-plan grid, a cold horizon glow, a slow fog band and
/// drifting motes; as it rots the light turns green, the motes become spores rising, and veins creep from the corners.
pub fn aurora() {
    let t = get_time() as f32;
    clear_background(bg());
    if reb() { crate::reborn::space(t, -margin(), vw(), 1.0); }
    let (x0, w) = (-margin(), vw());
    if !reb() {
        // 7.2 Aero: a deep blue sky going to teal at the bottom, aurora ribbons sweeping across, light falling from
        // the top left, and a glossy green hill along the bottom.
        for k in 0..24 {
            let f = k as f32 / 24.0;
            draw_rectangle(x0, VH * f, w, VH / 24.0 + 1.0, a(tint(Color::new(0.05, 0.32, 0.45, 1.0)), 0.5 * f * f));
        }
        for k in 0..8 {
            let f = k as f32 / 8.0;
            draw_triangle(vec2(x0 - 40.0 + f * 160.0, -10.0), vec2(x0 + 40.0 + f * 160.0, -10.0), vec2(x0 + w * (0.3 + f * 0.5), VH), a(tint(Color::new(0.75, 0.95, 1.0, 1.0)), 0.012));
        }
        let speed = if calm() { 0.0 } else { 1.0 };
        for band in 0..4 {
            let bf = band as f32;
            let col = tint([Color::new(0.35, 0.95, 0.75, 1.0), Color::new(0.3, 0.75, 1.0, 1.0), Color::new(0.6, 0.95, 0.4, 1.0), Color::new(0.5, 0.85, 1.0, 1.0)][band]);
            let steps = 120;
            let yat = |f: f32| VH * (0.35 + bf * 0.11) + (f * 5.0 + t * 0.15 * speed + bf * 1.7).sin() * 46.0 + (f * 11.0 - t * 0.1 * speed).sin() * 14.0;
            for k in 0..steps {
                let (f0, f1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
                let (xa, xb) = (x0 + f0 * w, x0 + f1 * w);
                let (ya, yb) = (yat(f0), yat(f1));
                let th = 26.0 + 18.0 * (f0 * 3.0 + bf).sin().abs();
                draw_triangle(vec2(xa, ya - th / 2.0), vec2(xb, yb - th / 2.0), vec2(xa, ya + th / 2.0), a(col, 0.05));
                draw_triangle(vec2(xb, yb - th / 2.0), vec2(xb, yb + th / 2.0), vec2(xa, ya + th / 2.0), a(col, 0.05));
                draw_line(xa, ya, xb, yb, 1.5, a(col, 0.14));
            }
        }
        // The hill: a wide glossy green curve along the bottom.
        let hill = tint(Color::new(0.22, 0.6, 0.25, 1.0));
        let top = |f: f32| VH - 60.0 - (f * std::f32::consts::PI).sin() * 50.0;
        for k in 0..96 {
            let (f0, f1) = (k as f32 / 96.0, (k + 1) as f32 / 96.0);
            let (xa, xb) = (x0 + f0 * w, x0 + f1 * w);
            draw_triangle(vec2(xa, top(f0)), vec2(xb, top(f1)), vec2(xa, VH), a(hill, 0.35));
            draw_triangle(vec2(xb, top(f1)), vec2(xb, VH), vec2(xa, VH), a(hill, 0.35));
            draw_line(xa, top(f0), xb, top(f1), 2.0, a(tint(Color::new(0.7, 1.0, 0.6, 1.0)), 0.4));
        }
    }
    // Drifting motes (spores as it rots: they rise faster and glow green).
    let r = rot();
    for i in 0..48u32 {
        let h = i.wrapping_mul(2654435761);
        let sp = 1.0 + r * 3.0;
        let x = x0 + ((h % 1000) as f32 / 1000.0 * w + t * (3.0 + (i % 5) as f32) * (1.0 - r)).rem_euclid(w);
        let y = ((h / 1000 % 1000) as f32 / 1000.0 * VH - t * (2.0 + (i % 3) as f32) * sp).rem_euclid(VH);
        let tw = 0.5 + 0.5 * (t * 1.3 + i as f32).sin();
        if !reb() && r < 0.3 && i % 2 == 0 { soap(x, y, 4.0 + (h % 14) as f32, 0.6 + 0.4 * tw); continue; }
        draw_rectangle(x, y, 1.0 + (i % 3) as f32 * 0.7 + r, 1.0 + (i % 3) as f32 * 0.7 + r, a(tint(pick(Color::new(0.85, 0.88, 0.95, 1.0), Color::new(0.75, 0.8, 1.0, 1.0))), 0.05 + 0.09 * tw));
    }
    // Veins from the corners.
    if r > 0.15 || bleed() > 0.1 {
        let vc = a(mix(Color::new(0.1, 0.5, 0.12, 1.0), BLOOD, bleed()), 0.35 * r.max(bleed()));
        for (cx, cy, dir) in [(x0, 0.0, 1.0f32), (x0 + w, VH, -1.0)] {
            for v in 0..7u32 {
                let (mut px, mut py) = (cx, cy);
                let ang = 0.15 + v as f32 * 0.2;
                let len = 40.0 + 260.0 * r.max(bleed()) * (0.5 + 0.5 * ((v * 7) as f32).sin().abs());
                for s in 0..10 {
                    let wob = ((s as f32 + v as f32 * 3.0) * 1.7 + t * 0.4).sin() * 0.35;
                    let nx = px + dir * (ang + wob).cos() * len / 10.0;
                    let ny = py + dir * (ang + wob).sin() * len / 10.0;
                    draw_line(px, py, nx, ny, 2.5 - s as f32 * 0.2, vc);
                    px = nx; py = ny;
                }
            }
        }
    }
    // (7.2: the 7.0 signal rule down the left edge is gone: Aero has no hard edges.)
}

/// A darkened game behind a menu (pause, game over), with letterbox bars.
pub fn dim_over_game(k: f32) {
    draw_rectangle(-margin(), 0.0, vw(), VH, a(bg(), k));
    if !reb() {
        // 8.0: pause is a dialog over the game, and the taskbar shows up under it.
        window(VW / 2.0 - 300.0, 100.0, 600.0, 440.0);
        text("Paused - HollowOS", VW / 2.0 - 264.0, 121.0, 15.0, WHITE);
        taskbar();
        return;
    }
    let bar = 36.0 * k.min(1.0);
    draw_rectangle(-margin(), 0.0, vw(), bar, a(BLACK, 0.6));
    draw_rectangle(-margin(), VH - bar, vw(), bar, a(BLACK, 0.6));
    draw_rectangle(-margin(), bar, vw(), 1.0, a(warm(), 0.25));
    draw_rectangle(-margin(), VH - bar, vw(), 1.0, a(warm(), 0.25));
}

/// Big title, a small "HOLLOW HOURS 7.0" with a blinking signal dot over it, and a hairline rule under it.
pub fn header(title: &str, sub: &str) {
    crate::narrator::focus("header", &format!("{title}. {sub}"));
    if !reb() {
        // 8.0: the window's title bar says where you are.
        let (wx, wy, _, _) = window_rect();
        text(&format!("{title} - HollowOS"), wx + 36.0, wy + 21.0, 15.0, WHITE);
    }
    let blink = if calm() { 1.0 } else if (get_time() * 1.2).fract() < 0.7 { 1.0 } else { 0.25 };
    if reb() {
    draw_circle(LEFT + 4.0, 39.0, 9.0, a(accent(), 0.15 * blink));
    draw_circle(LEFT + 4.0, 39.0, 5.0, a(accent(), blink));
    draw_circle(LEFT + 2.5, 37.0, 1.8, Color::new(1.0, 1.0, 1.0, 0.8 * blink));
    text(&format!("HOLLOW HOURS  {}", short_version()), LEFT + 18.0, 44.0, 14.0, a(soft(), 0.9));
    }
    text(title, LEFT + 2.0, 99.0, 52.0, a(BLACK, 0.55)); // shadow
    text(title, LEFT, 97.0, 52.0, ink());
    let w = measure_text(title, None, 52, 1.0).width.min(VW - 2.0 * LEFT);
    draw_rectangle(LEFT, 110.0, VW - 2.0 * LEFT, 1.0, a(ink(), 0.12));
    rrect(LEFT, 108.0, w, 5.0, 2.5, warm());
    draw_rectangle(LEFT + 3.0, 108.5, w - 6.0, 1.5, Color::new(1.0, 1.0, 1.0, 0.5));
    if !sub.is_empty() {
        for (i, l) in wrap(sub, VW - 2.0 * LEFT, 18.0).iter().take(2).enumerate() {
            text(l, LEFT, 138.0 + i as f32 * 22.0 * crate::text_scale(), 18.0, soft());
        }
    }
}

/// A centered header (pause, game over, consent).
pub fn header_center(title: &str, sub: &str, y: f32, color: Color) {
    crate::narrator::focus("header", &format!("{title}. {sub}"));
    let w = measure_text(title, None, 60, 1.0).width.min(VW - 120.0);
    let x = VW / 2.0 - w / 2.0;
    draw_rectangle(x - 24.0, y - 58.0, w + 48.0, 84.0, a(BLACK, 0.35));
    brackets(x - 24.0, y - 58.0, w + 48.0, 84.0, 16.0, 2.0, a(tint(color), 0.8));
    text(title, x + 2.0, y + 2.0, 60.0, a(BLACK, 0.55));
    text(title, x, y, 60.0, tint(color));
    if !sub.is_empty() {
        let sw = measure_text(sub, None, 19, 1.0).width;
        text(sub, VW / 2.0 - sw / 2.0, y + 52.0, 19.0, soft());
    }
}

/// A card: sharp, dark, a hairline border and amber corner brackets.
pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    // 7.2 Aero: frosted glass: a soft shadow, a see-through blue fill, a shine across the top, a light rim.
    rrect(x + 3.0, y + 6.0, w, h, 12.0, Color::new(0.0, 0.02, 0.06, 0.35));
    rrect(x, y, w, h, 12.0, a(card(), 0.82));
    gloss(x, y, w, h.min(160.0), 12.0, 1.0);
    rrect_lines(x, y, w, h, 12.0, 1.0, a(ink(), 0.28));
    rrect_lines(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 11.0, 1.0, a(warm(), 0.12));
}

/// A list row's highlight: the chosen one gets an amber bar on the left, a dark amber fill and a triangle;
/// the others a faint hairline.
pub fn row(x: f32, y: f32, w: f32, h: f32, on: bool) {
    let j = jitter(y);
    let (x, y) = (x + j.x, y + j.y);
    if on {
        // 8.0: a desktop list's selection: a pale blue glass box with a light border.
        let top = a(mix(Color::new(0.55, 0.82, 1.0, 1.0), SICK, rot()), 0.34);
        let bot = a(mix(Color::new(0.25, 0.55, 0.9, 1.0), SICK, rot()), 0.22);
        let n = 8;
        for k in 0..n {
            let f = k as f32 / n as f32;
            draw_rectangle(x + 1.0, y + 1.0 + (h - 2.0) * f, w - 2.0, (h - 2.0) / n as f32 + 0.5, mix(top, bot, f));
        }
        draw_rectangle(x + 3.0, y + 2.0, w - 6.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.45));
        rrect_lines(x, y, w, h, 4.0, 1.0, a(mix(Color::new(0.6, 0.88, 1.0, 1.0), SICK, rot()), 0.85));
    }
}

/// Is the mouse over this box, and was it clicked this frame?
pub fn hit(x: f32, y: f32, w: f32, h: f32) -> (bool, bool) {
    let (mx, my) = virtual_mouse();
    let over = mx >= x && mx <= x + w && my >= y && my <= y + h;
    (over, over && is_mouse_button_pressed(MouseButton::Left))
}

/// A list of choices (the pause menu, game over): returns (row under the mouse, clicked).
pub fn choices(items: &[&str], sel: usize, x: f32, y: f32, w: f32) -> (Option<usize>, bool) {
    let mut hover = None;
    let mut click = false;
    if let Some(l) = items.get(sel) { crate::narrator::focus("choice", l); }
    for (i, label) in items.iter().enumerate() {
        let ry = y + i as f32 * 52.0;
        let (over, c) = hit(x, ry, w, 42.0);
        if over { hover = Some(i); click |= c; }
        row(x, ry, w, 42.0, i == sel);
        text(label, x + 24.0, ry + 29.0, 26.0, if i == sel { ink() } else { soft() });
    }
    (hover, click)
}

/// A text box: its label over it, the text, a blinking cursor when focused. `hidden` shows dots.
pub fn field(label: &str, value: &str, focused: bool, hidden: bool, x: f32, y: f32, w: f32) {
    if focused { crate::narrator::focus("field", &format!("{label}, text box")); }
    text(&label.to_uppercase(), x + 2.0, y, 14.0, if focused { warm() } else { dim() });
    let by = y + 8.0;
    rrect(x, by, w, 44.0, 2.0, a(BLACK, 0.35));
    draw_rectangle(x, by + 43.0, w, if focused { 2.0 } else { 1.0 }, if focused { warm() } else { a(ink(), 0.25) });
    if focused { brackets(x, by, w, 44.0, 10.0, 2.0, warm()); }
    let shown = if hidden { "•".repeat(value.chars().count()) } else { value.to_string() };
    let shown = if hidden && measure_text(&shown, None, 24, 1.0).width < 1.0 { "*".repeat(value.chars().count()) } else { shown };
    let cursor = if focused && (get_time() * 2.0) as i32 % 2 == 0 { "_" } else { "" };
    draw_text(&format!("{shown}{cursor}"), x + 14.0, by + 30.0, 24.0, ink());
}

/// An ON/OFF switch: a square track with a square knob.
pub fn switch(on: bool, x: f32, y: f32) {
    // 7.2 Aero: a glossy pill with a round knob.
    let (w, h) = (48.0, 22.0);
    let top = y - h + 3.0;
    let c = if on { tint(GOOD) } else { dim() };
    rrect(x, top, w, h, h / 2.0, if on { a(c, 0.45) } else { a(ink(), 0.1) });
    gloss(x, top, w, h, h / 2.0, 1.0);
    rrect_lines(x, top, w, h, h / 2.0, 1.0, a(c, 0.9));
    let kx = if on { x + w - h / 2.0 } else { x + h / 2.0 };
    draw_circle(kx, top + h / 2.0, h / 2.0 - 3.0, if on { WHITE } else { soft() });
    draw_circle(kx - 2.5, top + h / 2.0 - 3.0, 2.5, Color::new(1.0, 1.0, 1.0, 0.9));
    text(if on { "ON" } else { "OFF" }, x + w + 10.0, y - 1.0, 18.0, if on { c } else { tint(BAD) });
}

/// A slider 0..1 with its percent: a segmented track.
pub fn slider(v: f32, x: f32, y: f32, w: f32) {
    let v = v.clamp(0.0, 1.0);
    let n = 20;
    let sw = w / n as f32;
    for i in 0..n {
        let lit = (i as f32 + 0.5) / n as f32 <= v;
        draw_rectangle(x + i as f32 * sw, y - 12.0, sw - 2.0, 10.0, if lit { warm() } else { a(ink(), 0.1) });
    }
    draw_rectangle(x + w * v - 1.5, y - 16.0, 3.0, 18.0, ink());
    text(&format!("{}%", (v * 100.0).round() as i32), x + w + 16.0, y - 1.0, 18.0, ink());
}

/// A key drawn as a little keycap (an outlined box with an amber base line).
pub fn keycap(k: &str, x: f32, y: f32, size: f32) -> f32 {
    // 7.2 Aero: a little glossy glass key.
    let k = &arrows(k);
    let kw = measure_text(k, None, size as u16, 1.0).width + 14.0;
    let h = size + 8.0;
    rrect(x, y - h + 5.0, kw, h, 6.0, a(BLACK, 0.35));
    rrect(x, y - h + 3.0, kw, h - 2.0, 6.0, a(warm(), 0.18));
    gloss(x, y - h + 3.0, kw, h - 2.0, 6.0, 1.0);
    rrect_lines(x, y - h + 3.0, kw, h - 2.0, 6.0, 1.0, a(ink(), 0.45));
    draw_text(k, x + 7.0, y - 4.0, size, WHITE);
    kw
}

/// Key hints along the bottom: [Enter] play  [Esc] back ...
pub fn hints(keys: &[(&str, &str)]) {
    crate::narrator::note("hints", &format!("Keys: {}", keys.iter().map(|(k, l)| format!("{}, {l}", spoken_key(k))).collect::<Vec<_>>().join(". ")));
    let y = VH - 24.0;
    if reb() {
        draw_rectangle(-margin(), y - 30.0, vw(), 60.0, a(BLACK, 0.45));
        draw_rectangle(-margin(), y - 30.0, vw(), 1.0, a(ink(), 0.12));
        draw_rectangle(LEFT, y - 30.0, 60.0, 2.0, a(warm(), 0.7));
    }
    // (8.0: in HollowOS the keys sit in the taskbar, after the start orb.)
    let y = if reb() { y } else { VH - 15.0 };
    let mut x = LEFT;
    for (k, label) in keys {
        x += keycap(k, x, y, 15.0) + 8.0;
        text(label, x, y - 2.0, 16.0, soft());
        x += measure_text(label, None, 16, 1.0).width + 24.0;
        if x > VW - 120.0 { break; }
    }
}

/// A key cap's name, the way you'd say it.
fn spoken_key(k: &str) -> String {
    match k {
        "↑↓" => "up and down".into(),
        "←→" => "left and right".into(),
        "Esc" => "escape".into(),
        k => k.to_string(),
    }
}

/// A message toast (errors warm, the rest soft), just above the hints: a dark strip with an amber left bar.
pub fn status(msg: &str) {
    if msg.is_empty() { return; }
    crate::narrator::note("status", msg);
    if !reb() {
        // 8.0: a notification balloon over the taskbar's right end: white, dark text, a little "i".
        let w = (measure_text(msg, None, 16, 1.0).width + 58.0).min(VW - 40.0);
        let (x, y) = (VW + margin() - w - 14.0, VH - 44.0 - 56.0);
        rrect(x + 2.0, y + 4.0, w, 44.0, 10.0, a(BLACK, 0.35));
        rrect(x, y, w, 44.0, 10.0, Color::new(0.97, 0.98, 1.0, 0.97));
        draw_triangle(vec2(x + w - 50.0, y + 44.0), vec2(x + w - 34.0, y + 44.0), vec2(x + w - 42.0, y + 54.0), Color::new(0.97, 0.98, 1.0, 0.97));
        draw_circle(x + 22.0, y + 22.0, 10.0, Color::new(0.2, 0.55, 0.9, 1.0));
        draw_text("i", x + 19.0, y + 28.0, 18.0, WHITE);
        draw_text(msg, x + 40.0, y + 28.0, 16.0, Color::new(0.1, 0.12, 0.16, 1.0));
        return;
    }
    let w = measure_text(msg, None, 18, 1.0).width + 32.0;
    let c = tint(Color::new(1.0, 0.74, 0.40, 1.0));
    draw_rectangle(LEFT, VH - 94.0, w, 34.0, a(card(), 0.95));
    draw_rectangle_lines(LEFT, VH - 94.0, w, 34.0, 1.0, a(c, 0.3));
    draw_rectangle(LEFT, VH - 94.0, 4.0, 34.0, c);
    text(msg, LEFT + 16.0, VH - 71.0, 18.0, c);
}

/// Tabs (settings, servers): a strip of labels on a hairline, the chosen one lit amber and underlined;
/// returns the tab clicked, if any.
pub fn tabs(names: &[&str], sel: usize, y: f32) -> Option<usize> {
    let mut x = LEFT;
    let mut clicked = None;
    let mut end = LEFT;
    for (i, t) in names.iter().enumerate() {
        let w = measure_text(t, None, 18, 1.0).width + 26.0;
        end = x + w;
        let (over, c) = hit(x, y, w, 32.0);
        if c { clicked = Some(i); }
        if i == sel {
            draw_rectangle(x, y, w, 32.0, a(warm(), 0.14));
            draw_rectangle(x, y + 30.0, w, 3.0, warm());
            text(t, x + 13.0, y + 22.0, 18.0, warm());
        } else {
            if over { draw_rectangle(x, y, w, 32.0, a(ink(), 0.06)); }
            text(t, x + 13.0, y + 22.0, 18.0, soft());
        }
        x += w + 2.0;
    }
    draw_rectangle(LEFT, y + 32.0, (VW - LEFT * 2.0).max(end - LEFT), 1.0, a(ink(), 0.14));
    clicked
}

/// A HUD meter: small caps label, a segmented bar, and the number.
pub fn meter(x: f32, y: f32, label: &str, v: f32, color: Color, shake: f32) {
    // 8.0: a round gauge, like a tray icon: a ring that fills clockwise, the label, the number.
    let off = if shake > 0.5 && !calm() { rand::gen_range(-shake, shake) * 2.0 } else { 0.0 };
    let v = v.clamp(0.0, 1.0);
    let (cx, cy, r) = (x + 10.0 + off, y - 7.0, 9.0);
    draw_circle(cx, cy, r + 2.0, a(BLACK, 0.4));
    draw_circle_lines(cx, cy, r, 3.0, a(ink(), 0.12));
    let segs = (40.0 * v) as usize;
    for k in 0..segs {
        let a0 = -std::f32::consts::FRAC_PI_2 + k as f32 / 40.0 * std::f32::consts::TAU;
        let a1 = a0 + std::f32::consts::TAU / 40.0;
        draw_line(cx + a0.cos() * r, cy + a0.sin() * r, cx + a1.cos() * r, cy + a1.sin() * r, 3.0, color);
    }
    if v > 0.75 { draw_circle(cx, cy, 3.0, a(color, 0.5 + 0.5 * (get_time() as f32 * 6.0).sin().abs())); }
    text(label, x + 28.0, y - 2.0, 14.0, soft());
    let n = format!("{}", (v * 100.0).round() as i32);
    draw_text(&n, x + 28.0 + measure_text(label, None, 14, 1.0).width + 8.0, y - 2.0, 15.0, ink());
}

/// A speech bubble (rounded, with a little tail toward whoever is talking).
pub fn bubble_box(x: f32, y: f32, w: f32, h: f32, tail_x: f32) {
    // 7.2 Aero: a glass speech bubble.
    let fill = a(mix(Color::new(0.07, 0.17, 0.3, 1.0), Color::new(0.04, 0.1, 0.05, 1.0), rot()), 0.92);
    rrect(x + 2.0, y + 4.0, w, h, 12.0, a(BLACK, 0.3));
    rrect(x, y, w, h, 12.0, fill);
    gloss(x, y, w, h, 12.0, 1.0);
    rrect_lines(x, y, w, h, 12.0, 1.0, a(warm(), 0.5));
    let tx = tail_x.clamp(x + 14.0, x + w - 14.0);
    draw_triangle(vec2(tx - 8.0, y + h), vec2(tx + 8.0, y + h), vec2(tx, y + h + 10.0), fill);
}

/// Drawn last, over every screen: a soft vignette; as it rots, a green cast, scanlines, a slow roll bar and
/// (with flashing lights allowed) sudden tears; blood red when every Claude AI is corrupted.
pub fn overlay() {
    let (x0, w) = (-margin(), vw());
    let r = rot();
    let b = bleed();
    let t = get_time() as f32;
    // Vignette: darker edges, tinted by the infection.
    grain(if reb() { 0.03 } else { 0.02 });
    let vc = mix(mix(pick(Color::new(0.0, 0.03, 0.08, 1.0), Color::new(0.03, 0.0, 0.08, 1.0)), Color::new(0.0, 0.08, 0.01, 1.0), r), Color::new(0.25, 0.0, 0.0, 1.0), b);
    for i in 0..10 {
        let f = i as f32 / 10.0;
        let k = 0.035 * (1.0 - f) * (1.0 + r * 1.5 + b * 2.0);
        let e = 6.0 + f * 46.0;
        draw_rectangle(x0, 0.0, w, e, a(vc, k));
        draw_rectangle(x0, VH - e, w, e, a(vc, k));
        draw_rectangle(x0, 0.0, e, VH, a(vc, k));
        draw_rectangle(x0 + w - e, 0.0, e, VH, a(vc, k));
    }
    if r > 0.05 {
        draw_rectangle(x0, 0.0, w, VH, Color::new(0.1, 0.9, 0.2, 0.05 * r));
        let mut y = 0.0;
        while y < VH { draw_rectangle(x0, y, w, 1.0, Color::new(0.0, 0.0, 0.0, 0.13 * r)); y += 3.0; }
        if !calm() {
            let ry = (t * 60.0).rem_euclid(VH + 80.0) - 40.0;
            draw_rectangle(x0, ry, w, 40.0, Color::new(0.6, 1.0, 0.6, 0.025 * r));
        }
    }
    if b > 0.05 {
        let beat = if calm() { 0.6 } else { 0.6 + 0.4 * ((t * 2.2).sin().max(0.0)).powf(6.0) };
        draw_rectangle(x0, 0.0, w, VH, Color::new(0.8, 0.0, 0.02, 0.12 * b * beat));
    }
    let tears = settings::FULL.flashing && !calm();
    if tears && r.max(b) > 0.4 {
        let n = |v: f32| ((v * 12.9898).sin() * 43758.547).fract().abs();
        let tick = (t * 12.0).floor();
        if n(tick) < (r.max(b) - 0.4) * 0.5 {
            for k in 0..3 {
                let ty = n(tick + k as f32) * VH;
                let th = 2.0 + n(tick * 2.0 + k as f32) * 10.0;
                let c = if b > 0.5 { Color::new(1.0, 0.1, 0.1, 0.25) } else { Color::new(0.5, 1.0, 0.5, 0.22) };
                draw_rectangle(x0 + (n(tick + 9.0) - 0.5) * 30.0, ty, w, th, c);
            }
        }
    }
}
