//! 8.0 chapter 9: you have a body. Look down and there's your chest, your legs; your arms swing as you walk and
//! reach forward when you sprint. Built from round pieces (cylinders and spheres), so it looks right whichever way
//! you face. Not while hiding, flying the drone, in VR (your real body is there) or as a ghost.

use super::*;

const SHIRT: Color = Color::new(0.18, 0.22, 0.32, 1.0);
const PANTS: Color = Color::new(0.24, 0.24, 0.27, 1.0);
const SKIN: Color = Color::new(0.93, 0.78, 0.66, 1.0);
const SHOES: Color = Color::new(0.1, 0.1, 0.11, 1.0);

/// A limb from `a` to `b`: a row of spheres (round, so it's the same from every side).
fn limb(a: Vec3, b: Vec3, r: f32, c: Color) {
    let n = ((b - a).length() / (r * 0.9)).ceil().max(2.0) as usize;
    for i in 0..=n { view3d::sphere(a.lerp(b, i as f32 / n as f32), r, None, c); }
}

/// Draws you. `eye` is the camera position (the bob included, so your body moves with your stride).
pub fn draw(g: &Game, eye: Vec3, shade: &dyn Fn(Color, Vec3) -> Color) {
    if g.hidden || g.drone.is_some() || !g.view3d || crate::xr::world_mode(g) || g.screen != Screen::Play { return; }
    let b = body::get();
    let fwd = vec3(g.yaw.cos(), 0.0, g.yaw.sin());
    let side = vec3(-fwd.z, 0.0, fwd.x);
    let speed = b.vel.length() / T;
    let moving = speed > 0.3;
    let sprint = speed > 2.6;
    let swing = if moving { (b.stride * 2.0).sin() * if sprint { 0.32 } else { 0.2 } } else { 0.0 };
    let sliding = b.slide > 0.0;
    // Where your feet are: under you, the body a little behind the eyes (so you see down past your chest).
    let base = vec3(eye.x, 0.0, eye.z) - fwd * 0.16;
    let feet = vec3(eye.x, 0.0, eye.z) + fwd * 0.04;
    let hip = if sliding { 0.18 } else { 0.34 };
    // Legs (shoes at the bottom). Sliding: out in front of you.
    for (s, sgn) in [(-0.09, 1.0), (0.09, -1.0)] {
        let top = base + side * s + vec3(0.0, hip, 0.0);
        let foot = if sliding { feet + side * s + fwd * 0.55 + vec3(0.0, 0.06, 0.0) }
                   else { feet + side * s + fwd * (swing * sgn * 0.6) + vec3(0.0, 0.05, 0.0) };
        limb(top, foot, 0.065, shade(PANTS, top));
        view3d::sphere(foot + fwd * 0.05 - vec3(0.0, 0.02, 0.0), 0.07, None, shade(SHOES, foot));
    }
    // The torso: a round chest from the hips to the shoulders.
    let chest_top = base + vec3(0.0, if sliding { 0.55 } else { 0.74 }, 0.0);
    draw_cylinder(base + vec3(0.0, hip, 0.0), 0.15, 0.17, chest_top.y - hip, None, shade(SHIRT, chest_top));
    // Arms: hanging and swinging; reaching forward when you sprint (hands in view).
    for (s, sgn) in [(-0.23, -1.0), (0.23, 1.0)] {
        let shoulder = chest_top + side * s + fwd * 0.06 - vec3(0.0, 0.02, 0.0);
        let hand = if sprint { shoulder + fwd * (0.34 + swing * sgn * 0.6) - vec3(0.0, 0.14, 0.0) + side * (-s * 0.3) }
                   else { shoulder + fwd * (0.06 - swing * sgn * 0.7) - vec3(0.0, 0.36, 0.0) };
        let elbow = shoulder.lerp(hand, 0.5) - fwd * 0.03;
        limb(shoulder, elbow, 0.05, shade(SHIRT, shoulder));
        limb(elbow, hand, 0.045, shade(SKIN, elbow));
        view3d::sphere(hand, 0.055, None, shade(SKIN, hand));
    }
}
