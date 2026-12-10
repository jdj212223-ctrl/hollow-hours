//! The story intro in 3D (the same engine as the game): the park at night, being carried, waking up in your bed,
//! and ASTRA 9.1 in the Helix Lab. Each scene is drawn into the 3D view, then onto the canvas with cinematic bars.

use super::*;

/// Draws one 3D scene: sets up the camera on the 3D view, runs `draw`, and puts the picture on the canvas.
/// Returns the camera (to place name labels).
fn scene(view: &RenderTarget, canvas_cam: &Camera2D, eye: Vec3, look: Vec3, sky: Color, draw: impl FnOnce(&Camera3D)) -> Camera3D {
    let cam = Camera3D {
        position: eye,
        target: look,
        up: vec3(0.0, 1.0, 0.0),
        fovy: 1.0,
        aspect: Some(vw() / view3d::VIEW_H),
        render_target: Some(view.clone()),
        ..Default::default()
    };
    set_camera(&cam);
    clear_background(sky);
    draw(&cam);
    set_camera(canvas_cam);
    clear_background(BLACK);
    crate::shaders::draw_opaque(&view.texture, -margin(), 0.0, DrawTextureParams { dest_size: Some(vec2(vw(), view3d::VIEW_H)), flip_y: true, ..Default::default() });
    // Cinematic bars.
    draw_rectangle(-margin(), 0.0, vw(), 36.0, BLACK);
    cam
}

/// A character standing at `base` (feet), its eyes on `at`.
fn person(base: Vec3, color: Color, at: Vec3, scale: f32) {
    // The same blocky robot body as in the game (no cone, no skirt): two legs, a square chunk, two arms.
    let body = Color::new(color.r * 0.85, color.g * 0.85, color.b * 0.85, color.a);
    let limb = Color::new(color.r * 0.7, color.g * 0.7, color.b * 0.7, color.a);
    for s in [-0.09, 0.09] {
        draw_cube(base + vec3(s * scale, 0.17 * scale, 0.0), vec3(0.09, 0.34, 0.09) * scale, None, limb);
        draw_cube(base + vec3(s * 2.7 * scale, 0.56 * scale, 0.0), vec3(0.07, 0.36, 0.07) * scale, None, limb);
    }
    draw_cube(base + vec3(0.0, 0.6 * scale, 0.0), vec3(0.38, 0.56, 0.38) * scale, None, body);
    let head = base + vec3(0.0, 1.02 * scale, 0.0);
    crate::view3d::sphere(head, 0.22 * scale, None, color);
    eyes(head, 0.22 * scale, at, color.a);
    // 7.2: everyone is glossy (not after the black hole: reborn keeps its own look).
    if !crate::reborn::on() && color.a > 0.5 { crate::view3d::aero_gloss(head, base + vec3(0.0, 0.6 * scale, 0.0), scale, at, false, get_time() as f32, 0); }
}

/// Two black eyes on the side of a head facing `at`.
fn eyes(head: Vec3, r: f32, at: Vec3, alpha: f32) {
    let to = (at - head).normalize_or_zero();
    let side = vec3(-to.z, 0.0, to.x).normalize_or_zero();
    for s in [-1.0, 1.0] {
        crate::view3d::sphere(head + to * (r * 0.9) + side * (r * 0.38 * s) + vec3(0.0, r * 0.12, 0.0), r * 0.2, None, Color::new(0.0, 0.0, 0.0, alpha));
    }
}

fn label(cam: &Camera3D, p: Vec3, name: &str, alpha: f32) {
    if let Some(s) = view3d::project(cam, p) {
        draw_text(name, s.x - measure_text(name, None, 20, 1.0).width / 2.0, s.y, 20.0, Color::new(1.0, 1.0, 1.0, alpha));
    }
}

fn trees(t: f32, ring: f32) {
    for k in 0..14 {
        let a = k as f32 * 0.9 + 0.3;
        let r = ring + (k % 3) as f32 * 2.5;
        let base = vec3(a.cos() * r, 0.0, a.sin() * r);
        draw_cylinder(base, 0.12, 0.16, 1.6, None, Color::new(0.12, 0.08, 0.05, 1.0));
        crate::view3d::sphere(base + vec3(0.0, 2.1 + 0.03 * (t + k as f32).sin(), 0.0), 0.95, None, Color::new(0.04, 0.12, 0.06, 1.0));
    }
}

fn stars(around: Vec3, t: f32) {
    for i in 0..90u32 {
        let h = i.wrapping_mul(2654435761);
        let a = (h % 6283) as f32 / 1000.0;
        let e = 0.25 + ((h / 6283) % 1000) as f32 / 1000.0 * 1.1;
        crate::view3d::sphere(around + vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 40.0, 0.09, None,
            Color::new(0.85, 0.85, 1.0, 0.45 + 0.4 * (t * 1.3 + i as f32).sin().abs()));
    }
}

/// The park at night: a slow push toward you on the bench. `slump` 0..1 as the pills kick in.
/// 6.1: a real park: a path, two lamps (one flickering), fireflies, the city far off, and the green creeping in.
pub fn park(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, slump: f32) {
    let k = (t / 11.0).clamp(0.0, 1.0);
    let ease = k * k * (3.0 - 2.0 * k);
    let eye = vec3(6.5 - 3.6 * ease, 2.6 - 1.0 * ease, 6.0 - 3.4 * ease);
    let look = vec3(0.0, 0.8 - 0.1 * slump, 0.0);
    scene(view, canvas_cam, eye, look, Color::new(0.02, 0.03, 0.08, 1.0), |_| {
        stars(eye, t);
        // The moon, low and pale.
        crate::view3d::sphere(vec3(-18.0, 14.0, -26.0), 1.6, None, Color::new(0.92, 0.92, 0.85, 1.0));
        crate::view3d::sphere(vec3(-18.0, 14.0, -26.0), 3.2, None, Color::new(0.8, 0.85, 1.0, 0.06));
        draw_plane(vec3(0.0, 0.0, 0.0), vec2(30.0, 30.0), None, Color::new(0.05, 0.1, 0.06, 1.0));
        // A gravel path past the bench.
        draw_plane(vec3(0.0, 0.01, 1.3), vec2(30.0, 0.8), None, Color::new(0.16, 0.15, 0.13, 1.0));
        // The city, far off: dark blocks with a few lit windows.
        for i in 0..18 {
            let h = (i as u32).wrapping_mul(2654435761);
            let x = -22.0 + i as f32 * 2.6;
            let tall = 2.5 + (h % 70) as f32 / 10.0;
            draw_cube(vec3(x, tall / 2.0, -20.0), vec3(2.2, tall, 1.5), None, Color::new(0.04, 0.05, 0.08, 1.0));
            for w in 0..4 {
                if (h >> (w * 3)) % 3 == 0 {
                    draw_cube(vec3(x - 0.5 + (w % 2) as f32, tall * (0.3 + 0.18 * w as f32), -19.24), vec3(0.25, 0.25, 0.02), None, Color::new(1.0, 0.85, 0.5, 0.8));
                }
            }
        }
        trees(t, 7.0);
        // Bushes along the path.
        for i in 0..10 {
            let x = -9.0 + i as f32 * 2.0 + (i % 3) as f32 * 0.4;
            crate::view3d::sphere(vec3(x, 0.25, -1.6 - (i % 2) as f32 * 0.6), 0.5, None, Color::new(0.03, 0.08, 0.04, 1.0));
        }
        // Two lamps: the near one hums, the far one flickers.
        for (x, z, flick) in [(2.2, -1.2, false), (-6.0, -1.0, true)] {
            let on = if flick { if (t * 7.3).sin() > 0.75 || (t * 2.1).sin() > 0.9 { 0.15 } else { 1.0 } } else { 1.0 };
            draw_cylinder(vec3(x, 0.0, z), 0.05, 0.07, 3.0, None, Color::new(0.2, 0.2, 0.22, 1.0));
            crate::view3d::sphere(vec3(x, 3.05, z), 0.16, None, Color::new(0.25 + 0.75 * on, 0.22 + 0.66 * on, 0.18 + 0.42 * on, 1.0));
            crate::view3d::sphere(vec3(x, 3.05, z), 0.9, None, Color::new(1.0, 0.85, 0.5, 0.07 * on));
            draw_plane(vec3(x, 0.02, z + 0.6), vec2(1.4, 1.4), None, Color::new(1.0, 0.85, 0.5, 0.05 * on));
        }
        // Fireflies.
        for i in 0..14 {
            let f = i as f32;
            let p = vec3((t * 0.3 + f * 1.7).sin() * 4.0, 0.6 + 0.5 * (t * 0.9 + f).sin().abs(), (t * 0.23 + f * 2.3).cos() * 3.0);
            crate::view3d::sphere(p, 0.035, None, Color::new(1.0, 0.95, 0.5, 0.4 + 0.6 * (t * 3.0 + f).sin().abs()));
        }
        // The bench.
        let wood = Color::new(0.35, 0.24, 0.16, 1.0);
        draw_cube(vec3(0.0, 0.45, 0.0), vec3(2.0, 0.08, 0.6), None, wood);
        for y in [0.72, 0.92] { draw_cube(vec3(0.0, y, -0.28), vec3(2.0, 0.12, 0.05), None, wood); }
        for x in [-0.9, 0.9] { draw_cube(vec3(x, 0.22, 0.0), vec3(0.08, 0.45, 0.55), None, Color::new(0.15, 0.15, 0.16, 1.0)); }
        // You: sitting, slumping sideways as the pills take you.
        let coat = Color::new(0.3, 0.35, 0.5, 1.0);
        for x in [-0.22, 0.02] {
            draw_cube(vec3(x, 0.52, 0.22), vec3(0.16, 0.14, 0.45), None, Color::new(0.2, 0.22, 0.3, 1.0));
            draw_cube(vec3(x, 0.24, 0.42), vec3(0.14, 0.46, 0.14), None, Color::new(0.2, 0.22, 0.3, 1.0));
        }
        draw_cylinder(vec3(-0.1 + slump * 0.06, 0.5, 0.0), 0.2, 0.24, 0.6, None, coat);
        draw_cube(vec3(0.2 + slump * 0.1, 0.62 - slump * 0.1, 0.1), vec3(0.1, 0.4, 0.1), None, coat);
        crate::view3d::sphere(vec3(-0.1 + slump * 0.24, 1.25 - slump * 0.14, 0.05), 0.2, None, Color::new(0.93, 0.8, 0.7, 1.0));
        // Helix SleepWell MAX, tipped over once you're out.
        if slump < 0.8 {
            draw_cylinder(vec3(0.6, 0.49, 0.1), 0.06, 0.06, 0.18, None, Color::new(0.95, 0.55, 0.15, 1.0));
            draw_cylinder(vec3(0.6, 0.67, 0.1), 0.065, 0.065, 0.04, None, WHITE);
        } else {
            draw_cube(vec3(0.62, 0.53, 0.12), vec3(0.18, 0.12, 0.12), None, Color::new(0.95, 0.55, 0.15, 1.0));
            for i in 0..4 { crate::view3d::sphere(vec3(0.75 + i as f32 * 0.05, 0.5, 0.15 + (i % 2) as f32 * 0.04), 0.02, None, WHITE); }
        }
        // The green, creeping through the grass toward the bench as you fall asleep.
        for i in 0..60 {
            let h = (i as u32).wrapping_mul(2246822519);
            let a = (h % 6283) as f32 / 1000.0;
            let far = 2.0 + ((h / 6283) % 900) as f32 / 100.0;
            let r = far * (1.0 - 0.75 * slump) + 0.6;
            let glow = (0.25 + 0.5 * (t * 2.0 + i as f32).sin().abs()) * slump.max(0.15);
            crate::view3d::sphere(vec3(a.cos() * r, 0.03, a.sin() * r), 0.05, None, Color::new(0.3, 1.0, 0.45, glow));
        }
    });
}

/// Your eyes open a crack: the night sky, trees and street lamps passing over, three faces above you, carrying you.
/// 6.1: the green glow in the trees behind, and the house's warm porch light at the end.
pub fn carried(view: &RenderTarget, canvas_cam: &Camera2D, k: f32, speaking: &str) {
    let sway = (k * 3.2).sin();
    let eye = vec3(sway * 0.05, 1.2 + (k * 6.4).sin().abs() * 0.04, k * 1.2);
    let look = eye + vec3(sway * 0.1, 1.6, 1.0);
    let cam = scene(view, canvas_cam, eye, look, Color::new(0.02, 0.03, 0.08, 1.0), |_| {
        stars(eye, k);
        for z in 0..14 {
            for side in [-1.0, 1.0] {
                let p = vec3(side * (2.6 + (z % 3) as f32 * 0.3), 3.4 + (z % 2) as f32 * 0.4, z as f32 * 2.0);
                // Behind you (where you came from), the leaves glow faintly green.
                let behind = ((eye.z - p.z) / 6.0).clamp(0.0, 1.0);
                crate::view3d::sphere(p, 1.0, None, Color::new(0.03, 0.09 + 0.12 * behind, 0.05 + 0.04 * behind, 1.0));
            }
        }
        // Street lamps passing overhead.
        for z in [3.0, 8.5] {
            draw_cylinder(vec3(1.9, 0.0, z), 0.05, 0.06, 4.0, None, Color::new(0.15, 0.15, 0.17, 1.0));
            crate::view3d::sphere(vec3(1.9, 4.05, z), 0.18, None, Color::new(1.0, 0.88, 0.6, 1.0));
            crate::view3d::sphere(vec3(1.9, 4.05, z), 1.2, None, Color::new(1.0, 0.85, 0.5, 0.06));
        }
        // The house at the end of the road: the roof edge sliding into view, the porch light warm.
        let near = ((k - 4.8) / 2.0).clamp(0.0, 1.0);
        if near > 0.0 {
            let z = eye.z + 4.5 - near * 1.5;
            draw_cube(vec3(0.0, 3.6, z), vec3(6.0, 0.25, 2.0), None, Color::new(0.12, 0.08, 0.07, 1.0));
            crate::view3d::sphere(vec3(0.0, 3.2, z - 0.9), 0.15, None, Color::new(1.0, 0.8, 0.5, near));
            crate::view3d::sphere(vec3(0.0, 3.2, z - 0.9), 1.4, None, Color::new(1.0, 0.75, 0.4, 0.1 * near));
        }
        for (name, off) in [("Ember", vec3(0.0, 1.65, 1.15)), ("Verse", vec3(-0.95, 1.35, 0.85)), ("Atlas", vec3(0.95, 1.35, 0.85))] {
            let head = eye + off + vec3(0.0, 0.03 * (k * 3.2 + off.x).sin(), 0.0);
            let col = face_color(name);
            let glow = if name == speaking { 1.0 } else { 0.8 };
            let c = Color::new(col.r * glow, col.g * glow, col.b * glow, 1.0);
            crate::view3d::sphere(head, 0.3, None, c);
            eyes(head, 0.3, eye, 1.0);
        }
    });
    let _ = cam;
}

thread_local! {
    /// Where the bedroom camera is looking (it turns to whoever talks).
    static LOOK: std::cell::Cell<Vec3> = const { std::cell::Cell::new(vec3(0.0, 1.0, 2.5)) };
}

thread_local! {
    /// 8.0: where you're turning your head in the bedroom (-1..1 each way).
    pub static HEAD: std::cell::Cell<Vec2> = const { std::cell::Cell::new(Vec2::ZERO) };
}

/// Waking up in your bed upstairs: the blanket in front of you, Atlas on your left, Verse on your right, Ember
/// walking in through the door, and (`kigo`) Kigo peeking down through the attic hatch. `who` is talking.
/// 6.1: a real room (window with the moon and a green horizon, curtains, a lamp, shelves, the door, the hatch),
/// and you look at whoever's talking.
pub fn bedroom(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, who: &str, claude_in: Option<f32>, kigo: Option<f32>) {
    let eye = vec3(0.02 * (t * 0.4).sin(), 0.95 + 0.012 * (t * 0.9).sin(), -0.2);
    let pos = |name: &str| match name {
        "Atlas" => vec3(1.2, 0.0, 1.3), // +x is screen-left looking down +z
        "Verse" => vec3(-1.2, 0.0, 1.3),
        "Kigo" => vec3(0.5, 2.8, 3.4), // the head, peeking down through the hatch
        _ => vec3(0.0, 0.0, 3.1),
    };
    let ember_at = |a: f32| {
        // Through the door (back wall, screen-left), then to the foot of the bed.
        let door = vec3(1.9, 0.0, 4.2);
        door.lerp(pos("Ember"), (a * 1.25).min(1.0))
    };
    let want = match who {
        "Atlas" => vec3(0.7, 1.05, 2.5),
        "Verse" => vec3(-0.7, 1.05, 2.5),
        "Ember" => claude_in.map(|a| ember_at(a) + vec3(0.0, 1.0, 0.0)).unwrap_or(vec3(0.0, 1.0, 2.5)),
        "Kigo" => vec3(0.4, 2.3, 3.1),
        _ => vec3(0.0, 0.95, 2.5),
    };
    // 8.0: you can look around (the intro sets HEAD from Left/Right/Up/Down; +x is screen-left).
    let head = HEAD.with(|h| h.get());
    let want = want + vec3(head.x * 2.6, head.y * 1.4, 0.0);
    let look = LOOK.with(|l| { let v = l.get().lerp(want, 0.045); l.set(v); v });
    let speaker = if who == "You" { eye } else if who == "Ember" { claude_in.map(ember_at).unwrap_or(pos("Ember")) + vec3(0.0, 1.0, 0.0) }
        else if who == "Kigo" { pos("Kigo") } else { pos(who) + vec3(0.0, 1.0, 0.0) };
    let flick = 0.92 + 0.08 * (t * 13.0).sin() * (t * 3.1).sin();
    let cam = scene(view, canvas_cam, eye, look, Color::new(0.12, 0.09, 0.07, 1.0), |_| {
        // Floor, a rug, walls with striped wallpaper, the ceiling.
        draw_plane(vec3(0.0, 0.0, 2.0), vec2(4.0, 4.0), None, Color::new(0.3, 0.21, 0.15, 1.0));
        draw_plane(vec3(0.0, 0.01, 2.9), vec2(1.6, 0.9), None, Color::new(0.42, 0.14, 0.14, 1.0));
        draw_cube(vec3(0.0, 1.5, 4.5), vec3(8.0, 3.0, 0.1), None, Color::new(0.33, 0.25, 0.19, 1.0));
        for i in 0..14 { draw_cube(vec3(-3.25 + i as f32 * 0.5, 1.5, 4.44), vec3(0.06, 3.0, 0.01), None, Color::new(0.38, 0.29, 0.22, 1.0)); }
        for x in [-3.0, 3.0] {
            draw_cube(vec3(x, 1.5, 2.0), vec3(0.1, 3.0, 6.0), None, Color::new(0.29, 0.22, 0.17, 1.0));
            draw_cube(vec3(x - x.signum() * 0.06, 0.08, 2.0), vec3(0.03, 0.16, 6.0), None, Color::new(0.22, 0.15, 0.11, 1.0));
        }
        draw_cube(vec3(0.0, 3.0, 2.0), vec3(6.0, 0.08, 6.0), None, Color::new(0.24, 0.18, 0.14, 1.0));
        // The window: night sky, the moon, and a faint green glow on the horizon (the infected world out there).
        let wc = vec3(-0.6, 1.9, 4.43);
        draw_cube(wc, vec3(1.5, 1.0, 0.02), None, Color::new(0.03, 0.05, 0.13, 1.0));
        draw_cube(wc + vec3(0.0, -0.38, -0.005), vec3(1.5, 0.22, 0.02), None, Color::new(0.1, 0.35 + 0.08 * (t * 0.7).sin(), 0.18, 0.9));
        crate::view3d::sphere(wc + vec3(0.35, 0.25, -0.03), 0.09, None, Color::new(0.95, 0.95, 0.88, 1.0));
        for i in 0..12 {
            let h = (i as u32).wrapping_mul(2654435761);
            crate::view3d::sphere(wc + vec3((h % 140) as f32 / 100.0 - 0.7, ((h / 140) % 80) as f32 / 100.0 - 0.3, -0.02), 0.012, None,
                Color::new(1.0, 1.0, 1.0, 0.4 + 0.5 * (t * 1.7 + i as f32).sin().abs()));
        }
        draw_cube(wc + vec3(0.0, 0.0, -0.02), vec3(0.04, 1.0, 0.02), None, Color::new(0.25, 0.18, 0.13, 1.0));
        draw_cube(wc + vec3(0.0, 0.0, -0.02), vec3(1.5, 0.04, 0.02), None, Color::new(0.25, 0.18, 0.13, 1.0));
        for sx in [-1.0, 1.0] {
            let sway = 0.02 * (t * 0.8 + sx).sin();
            draw_cube(wc + vec3(sx * 0.9 + sway, -0.1, -0.05), vec3(0.32, 1.45, 0.04), None, Color::new(0.45, 0.16, 0.15, 1.0));
        }
        // The door (back wall, screen-left): it swings open when Ember comes in; warm hallway light behind it.
        let open = claude_in.map(|a| (a * 3.0).min(1.0)).unwrap_or(0.0);
        let dc = vec3(1.9, 1.0, 4.43);
        draw_cube(dc, vec3(0.9, 2.0, 0.02), None, Color::new(0.85 * open + 0.05, 0.65 * open + 0.04, 0.4 * open + 0.03, 1.0));
        let w = 0.9 * (1.0 - open * 0.85);
        draw_cube(vec3(dc.x + 0.45 - w / 2.0, 1.0, 4.4), vec3(w, 2.0, 0.05), None, Color::new(0.4, 0.27, 0.18, 1.0));
        if open > 0.0 { draw_plane(vec3(1.9, 0.012, 3.9), vec2(0.45, 0.6), None, Color::new(1.0, 0.8, 0.5, 0.12 * open)); }
        // The attic hatch: Kigo's lookout is up there.
        let hatch = vec3(0.5, 2.95, 3.4);
        let peek = kigo.unwrap_or(0.0);
        draw_cube(hatch, vec3(0.7, 0.03, 0.7), None, if peek > 0.0 { Color::new(0.02, 0.02, 0.03, 1.0) } else { Color::new(0.3, 0.22, 0.16, 1.0) });
        if peek > 0.0 {
            let head = pos("Kigo") + vec3(0.0, 0.45 * (1.0 - peek), 0.0);
            let c = face_color("Kigo");
            crate::view3d::sphere(head, 0.2, None, c);
            eyes(head, 0.2, eye, 1.0);
        }
        // A lamp on the nightstand (flickering a little), its pool of light.
        let ns = vec3(-2.3, 0.0, 1.6);
        draw_cube(ns + vec3(0.0, 0.3, 0.0), vec3(0.5, 0.6, 0.45), None, Color::new(0.3, 0.2, 0.14, 1.0));
        draw_cylinder(ns + vec3(0.0, 0.6, 0.0), 0.03, 0.06, 0.35, None, Color::new(0.2, 0.2, 0.2, 1.0));
        draw_cylinder(ns + vec3(0.0, 0.92, 0.0), 0.12, 0.2, 0.22, None, Color::new(0.95 * flick, 0.82 * flick, 0.55 * flick, 1.0));
        crate::view3d::sphere(ns + vec3(0.0, 1.0, 0.0), 1.0, None, Color::new(1.0, 0.85, 0.5, 0.06 * flick));
        // A shelf on the left wall: books, a plant.
        let sh = vec3(2.7, 1.4, 2.6);
        draw_cube(sh, vec3(0.3, 0.04, 1.4), None, Color::new(0.3, 0.2, 0.14, 1.0));
        for i in 0..8 {
            let cols = [(0.6, 0.2, 0.2), (0.2, 0.35, 0.6), (0.7, 0.6, 0.3), (0.25, 0.5, 0.3)];
            let (r, g, b) = cols[i % 4];
            let hgt = 0.22 + (i % 3) as f32 * 0.04;
            draw_cube(sh + vec3(0.0, 0.02 + hgt / 2.0, -0.6 + i as f32 * 0.11), vec3(0.2, hgt, 0.08), None, Color::new(r, g, b, 1.0));
        }
        draw_cylinder(sh + vec3(0.0, 0.02, 0.55), 0.07, 0.06, 0.12, None, Color::new(0.55, 0.3, 0.2, 1.0));
        crate::view3d::sphere(sh + vec3(0.0, 0.22, 0.55), 0.11, None, Color::new(0.2, 0.45, 0.25, 1.0));
        // Dust in the lamplight.
        for i in 0..24 {
            let f = i as f32;
            let p = vec3(-1.6 + (t * 0.05 + f * 0.7).sin() * 0.9, 0.6 + ((t * 0.04 + f * 0.13) % 1.6), 1.2 + (f * 1.3).sin() * 1.2);
            crate::view3d::sphere(p, 0.008, None, Color::new(1.0, 0.95, 0.8, 0.5));
        }
        // The bed: the blanket over your legs, the foot board, and Ember's note.
        draw_cube(vec3(0.0, 0.55, 1.2), vec3(1.3, 0.25, 2.2), None, Color::new(0.86, 0.84, 0.8, 1.0));
        for i in 0..4 { draw_cube(vec3(0.0, 0.68, 0.4 + i as f32 * 0.5), vec3(1.31, 0.01, 0.04), None, Color::new(0.7, 0.66, 0.62, 1.0)); }
        draw_cube(vec3(0.0, 0.58, 2.35), vec3(1.4, 0.34, 0.08), None, Color::new(0.33, 0.22, 0.15, 1.0));
        draw_cube(vec3(-0.3, 0.68, 1.0), vec3(0.18, 0.005, 0.13), None, Color::new(0.97, 0.95, 0.88, 1.0));
        let face = |name: &str| face_color(name);
        let lean = |x: f32| vec3(0.0, 0.0, 0.04 * (t * 0.8 + x).sin());
        let talk = |me: &str| if who == me { vec3(0.0, 0.025 * (t * 9.0).sin().abs(), 0.0) } else { Vec3::ZERO };
        let at = |me: &str| if who == me { eye } else { speaker };
        person(pos("Atlas") + lean(1.0) + talk("Atlas"), face("Atlas"), at("Atlas"), 1.05);
        person(pos("Verse") + lean(2.0) + talk("Verse"), face("Verse"), at("Verse"), 1.05);
        if let Some(a) = claude_in {
            let c = face("Ember");
            person(ember_at(a) + talk("Ember"), Color::new(c.r, c.g, c.b, (a * 2.0).min(1.0).max(0.05)), at("Ember"), 1.0);
        }
    });
    for (name, show) in [("Atlas", true), ("Verse", true), ("Ember", claude_in.is_some()), ("Kigo", kigo.is_some_and(|k| k > 0.5))] {
        if !show { continue; }
        let p = match name {
            "Ember" => ember_at(claude_in.unwrap_or(0.0)) + vec3(0.0, 1.55, 0.0),
            "Kigo" => pos("Kigo") + vec3(0.0, -0.35, 0.0),
            _ => pos(name) + vec3(0.0, 1.55, 0.0),
        };
        label(&cam, p, name, if who == name { 1.0 } else { 0.7 });
    }
}

/// ASTRA 9.1 in the Helix Lab: a slow push in on the robot by its cracked pod. `beat` = seconds since the ASTRA part
/// began. 6.1: server racks along the walls whose lights turn green one by one as ASTRA reaches into the network
/// (green lines running out to them), warning stripes, and ASTRA's eyes finding you at the end.
pub fn astra(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, green: Color, beat: f32) {
    let push = (beat / 18.0).clamp(0.0, 1.0);
    let eye = vec3(3.4 - 1.2 * push + (t * 0.08).sin() * 0.2, 1.8 - 0.15 * push, 4.4 - 1.6 * push);
    let g = |a: f32| Color::new(green.r, green.g, green.b, a);
    let spread = ((beat - 6.0) / 8.0).clamp(0.0, 1.0); // Verse's line: it reaches into everything
    scene(view, canvas_cam, eye, vec3(0.1, 1.6, 0.0), Color::new(0.02, 0.03, 0.03, 1.0), |_| {
        // The floor: dark tiles with a grid, warning stripes around the pod.
        draw_plane(vec3(0.0, 0.0, 0.0), vec2(10.0, 10.0), None, Color::new(0.16, 0.18, 0.19, 1.0));
        for i in -10..=10 {
            let f = i as f32 * 0.5;
            draw_line_3d(vec3(f, 0.005, -5.0), vec3(f, 0.005, 5.0), Color::new(0.3, 0.34, 0.35, 1.0));
            draw_line_3d(vec3(-5.0, 0.005, f), vec3(5.0, 0.005, f), Color::new(0.3, 0.34, 0.35, 1.0));
        }
        for i in 0..10 {
            let a = i as f32 / 10.0 * std::f32::consts::TAU;
            draw_cube(vec3(-1.4 + a.cos() * 0.95, 0.006, -0.5 + a.sin() * 0.95), vec3(0.18, 0.01, 0.18), None,
                if i % 2 == 0 { Color::new(0.9, 0.75, 0.1, 1.0) } else { Color::new(0.08, 0.08, 0.08, 1.0) });
        }
        // Back wall, and server racks along it.
        draw_cube(vec3(0.0, 2.0, -3.0), vec3(10.0, 4.0, 0.1), None, Color::new(0.1, 0.12, 0.13, 1.0));
        let racks: Vec<Vec3> = (0..7).map(|i| vec3(-3.6 + i as f32 * 1.2, 1.1, -2.6)).collect();
        for (i, r) in racks.iter().enumerate() {
            draw_cube(*r, vec3(0.8, 2.2, 0.6), None, Color::new(0.07, 0.08, 0.09, 1.0));
            // Taken: the order they fall in, as the spread goes out.
            let taken = spread * 7.0 > [3.0, 1.0, 5.0, 0.0, 2.0, 6.0, 4.0][i];
            for l in 0..8 {
                let blink = ((t * 3.0 + (i * 8 + l) as f32 * 0.77).sin() > 0.2) as i32 as f32;
                let c = if taken { g(0.4 + 0.6 * blink) } else if l % 3 == 0 { Color::new(1.0, 0.6, 0.2, 0.3 + 0.6 * blink) } else { Color::new(0.3, 0.7, 1.0, 0.3 + 0.6 * blink) };
                draw_cube(*r + vec3(-0.25 + (l % 4) as f32 * 0.16, -0.7 + (l / 4) as f32 * 1.1, 0.31), vec3(0.05, 0.05, 0.01), None, c);
            }
            if taken {
                // The network: a green line from ASTRA to the rack, a pulse running along it.
                let from = vec3(0.17, 2.3, 0.0);
                let to = *r + vec3(0.0, 0.6, 0.31);
                draw_line_3d(from, to, g(0.5));
                let k = (t * 0.9 + i as f32 * 0.3) % 1.0;
                crate::view3d::sphere(from.lerp(to, k), 0.04, None, g(0.9));
            }
        }
        // The pod ASTRA woke up in: cracked open, its light still on.
        draw_cylinder(vec3(-1.4, 0.0, -0.5), 0.6, 0.62, 2.6, None, g(0.13 + 0.05 * (t * 1.3).sin()));
        draw_plane(vec3(-1.4, 0.02, -0.5), vec2(0.6, 0.6), None, Color::new(green.r * 0.6, green.g * 0.6, green.b * 0.6, 0.7));
        draw_cylinder(vec3(-1.4, 2.6, -0.5), 0.66, 0.66, 0.12, None, Color::new(0.3, 0.32, 0.34, 1.0));
        for (a, b) in [(vec3(-0.85, 0.6, -0.2), vec3(-0.9, 1.4, 0.0)), (vec3(-0.9, 1.4, 0.0), vec3(-0.82, 2.0, -0.1)), (vec3(-0.9, 1.4, 0.0), vec3(-1.05, 1.7, 0.08))] {
            draw_line_3d(a, b, Color::new(0.9, 1.0, 0.95, 0.8));
        }
        // ASTRA: tall, dark, a glowing core; its eyes turn to you at the end.
        let body = Color::new(0.16, 0.17, 0.19, 1.0);
        let trim = Color::new(0.3, 0.32, 0.35, 1.0);
        draw_cube(vec3(0.0, 0.55, 0.0), vec3(0.22, 1.1, 0.22), None, body);
        draw_cube(vec3(0.35, 0.55, 0.0), vec3(0.22, 1.1, 0.22), None, body);
        draw_cube(vec3(0.17, 1.55, 0.0), vec3(0.8, 0.95, 0.42), None, body);
        draw_cube(vec3(0.17, 2.0, 0.0), vec3(1.0, 0.12, 0.46), None, trim);
        draw_cube(vec3(-0.35, 1.45, 0.0), vec3(0.18, 0.9, 0.18), None, body);
        draw_cube(vec3(0.69, 1.45, 0.0), vec3(0.18, 0.9, 0.18), None, body);
        crate::view3d::sphere(vec3(0.17, 1.62, 0.22), 0.09, None, g(0.6 + 0.4 * (t * 2.0).sin().abs()));
        crate::view3d::sphere(vec3(0.17, 1.62, 0.22), 0.3, None, g(0.08));
        let head = vec3(0.17, 2.3, 0.0);
        draw_cube(head, vec3(0.5, 0.42, 0.42), None, body);
        // Eyes: at first on the visor (facing away from you), then turned toward the camera.
        let turn = ((beat - 12.0) / 2.5).clamp(0.0, 1.0);
        let fwd = vec3(0.0, 0.0, 1.0).lerp((eye - head).normalize_or_zero(), turn).normalize_or_zero();
        let side = vec3(-fwd.z, 0.0, fwd.x).normalize_or_zero();
        for s in [-1.0, 1.0] {
            let p = head + fwd * 0.24 + side * 0.11 * s + vec3(0.0, 0.03, 0.0);
            crate::view3d::sphere(p, 0.045 + 0.02 * turn, None, g(0.7 + 0.3 * (t * 6.0).sin().abs()));
            crate::view3d::sphere(p, 0.12 + 0.1 * turn, None, g(0.08 + 0.1 * turn));
        }
        // Green sparks rising.
        for i in 0..50 {
            let h = (i as u32).wrapping_mul(2246822519);
            let x = (h % 600) as f32 / 100.0 - 3.0;
            let z = ((h / 600) % 600) as f32 / 100.0 - 3.0;
            let y = (t * 0.6 + i as f32 * 0.37) % 3.5;
            crate::view3d::sphere(vec3(x, y, z), 0.025, None, g(0.5));
        }
    });
}

/// The 3.0 title screen: the kind AIs together in the living room at night, the camera slowly drifting around them
/// (they sit off to the right so the menu on the left stays clear). `who` = (name, color, talking).
pub fn title(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, who: &[(String, Color, bool)], storm: f32) {
    let calm = super::settings::FULL.reduce_motion;
    let a = if calm { 0.35 } else { 0.35 + 0.22 * (t * 0.05).sin() };
    let center = vec3(0.0, 0.95, 0.4);
    let eye = center + vec3(a.sin() * 5.2, 0.75 + if calm { 0.0 } else { 0.08 * (t * 0.11).sin() }, -a.cos() * 5.2);
    let fwd = (center - eye).normalize();
    let _ = fwd;
    // 7.0: the family in the middle of the screen (the menu is a dock along the bottom now, not a column on the left).
    let look = center + vec3(0.0, -0.05, 0.0);
    let n = who.len().max(1);
    // Where each of them stands: an arc in front of the sofa, facing the camera.
    let spot = |i: usize| {
        let k = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
        let ang = (k - 0.5) * 2.3;
        // Every other one a step back, so seven fit without hiding each other.
        let back = if row_back(i, n) { 0.5 } else { 0.0 };
        vec3(ang.sin() * 1.75, 0.0, 1.0 - ang.cos() * 0.8 + back)
    };
    let cam = scene(view, canvas_cam, eye, look, Color::new(0.05, 0.04, 0.05, 1.0), |_| {
        living_room(t, storm);
        // The family.
        for (i, (name, col, talking)) in who.iter().enumerate() {
            let base = spot(i);
            let scale = if name.contains("Kigo") { 0.8 } else if name.contains("Atlas") { 1.08 } else { 1.0 };
            let bob = if calm { 0.0 } else { 0.015 * (t * 1.6 + i as f32).sin() };
            let hop = if *talking && !calm { 0.04 * (t * 9.0).sin().abs() } else { 0.0 };
            person(base + vec3(0.0, bob + hop, 0.0), *col, eye, scale);
        }
        // 7.3: Clawd, sitting on the side table by the family, looking at you.
        let f = vec2(eye.x + 2.7, eye.z - 1.6).normalize_or_zero();
        crate::view3d::clawd3d(vec3(-2.7, 0.6, 1.6), f, t, false, 1.15, &|c, _| c);
    });
    label(&cam, vec3(-2.7, 1.25, 1.6), "Clawd", 0.75);
    for (i, (name, _, talking)) in who.iter().enumerate() {
        let scale = if name.contains("Kigo") { 0.8 } else { 1.0 };
        // Name tags at three heights in turn, so neighbours' names never run into each other.
        let up = (i % 3) as f32 * 0.27 + if row_back(i, n) { 0.12 } else { 0.0 };
        label(&cam, spot(i) + vec3(0.0, 1.45 * scale + up, 0.0), name, if *talking { 1.0 } else { 0.75 });
    }
}

/// The title's living room (floor, rug, walls, the window and its rain, the sofa, the lamp, Clawd's table).
fn living_room(t: f32, storm: f32) {
    // Floor, rug, walls.
    draw_plane(vec3(0.0, 0.0, 0.0), vec2(6.0, 6.0), None, Color::new(0.3, 0.21, 0.15, 1.0));
    draw_plane(vec3(0.0, 0.01, 0.6), vec2(2.4, 1.5), None, Color::new(0.45, 0.16, 0.16, 1.0));
    draw_cube(vec3(0.0, 1.6, 3.2), vec3(10.0, 3.2, 0.1), None, Color::new(0.3, 0.23, 0.19, 1.0));
    draw_cube(vec3(-4.2, 1.6, 0.0), vec3(0.1, 3.2, 8.0), None, Color::new(0.27, 0.21, 0.17, 1.0));
    draw_cube(vec3(4.2, 1.6, 0.0), vec3(0.1, 3.2, 8.0), None, Color::new(0.27, 0.21, 0.17, 1.0));
    // The window: night outside, rain, and the green glow of the infected far away.
    let glow = 0.25 + 0.15 * (t * 0.7).sin() + storm;
    draw_cube(vec3(-1.6, 1.9, 3.14), vec3(1.6, 1.1, 0.02), None, Color::new(0.03, 0.06 + glow * 0.12, 0.08, 1.0));
    for i in 0..18 {
        let x = -2.35 + (i as f32 * 0.083) % 1.5;
        let y = 2.4 - ((t * 2.2 + i as f32 * 0.37) % 1.0) * 1.0;
        draw_cube(vec3(x, y, 3.12), vec3(0.008, 0.09, 0.005), None, Color::new(0.6, 0.7, 0.8, 0.35));
    }
    if storm > 0.05 { draw_cube(vec3(-1.6, 1.9, 3.13), vec3(1.6, 1.1, 0.01), None, Color::new(0.9, 0.95, 1.0, storm)); }
    for (dx, h) in [(-0.82, 1.2), (-1.6, 0.04), (-2.38, 1.2)] {
        let _ = h;
        draw_cube(vec3(dx, 1.9, 3.11), vec3(0.06, 1.2, 0.04), None, Color::new(0.2, 0.15, 0.12, 1.0));
    }
    // The sofa behind them, a lamp, a small table with two mugs.
    let sofa = Color::new(0.24, 0.3, 0.38, 1.0);
    draw_cube(vec3(0.0, 0.25, 2.4), vec3(3.4, 0.5, 0.9), None, sofa);
    draw_cube(vec3(0.0, 0.75, 2.8), vec3(3.4, 0.6, 0.25), None, sofa);
    for x in [-1.75, 1.75] { draw_cube(vec3(x, 0.45, 2.4), vec3(0.25, 0.9, 0.9), None, sofa); }
    draw_cylinder(vec3(2.6, 0.0, 2.6), 0.04, 0.12, 1.6, None, Color::new(0.15, 0.14, 0.13, 1.0));
    draw_cylinder(vec3(2.6, 1.6, 2.6), 0.18, 0.3, 0.32, None, Color::new(1.0, 0.85, 0.55, 1.0));
    crate::view3d::sphere(vec3(2.6, 1.7, 2.6), 1.3, None, Color::new(1.0, 0.8, 0.45, 0.06));
    draw_cube(vec3(-2.7, 0.3, 1.6), vec3(0.7, 0.6, 0.7), None, Color::new(0.33, 0.22, 0.15, 1.0));
    // (7.3: the two mugs moved: Clawd sits on this table now.)
}

/// 8.0 chapter 1: the diegetic title. You sit facing the family; the menu is the room. Four things to look at:
/// the TV (play), the window (system), the radio (online) and the bookshelf (the calmer ways, the story).
/// `look` is where your eyes are (smoothed by the title); `on` which of the four you're looking at. The family looks
/// where you look. Returns where each of the four is on the screen (for their labels and the menu next to them).
pub const STATIONS: [Vec3; 4] = [vec3(-3.35, 1.05, 0.6), vec3(-1.6, 1.9, 3.1), vec3(3.45, 0.9, 2.72), vec3(3.6, 1.25, 0.2)];

pub fn title8(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, who: &[(String, Color, bool)], storm: f32, look: Vec3, on: usize) -> [Option<Vec2>; 4] {
    let calm = super::settings::FULL.reduce_motion;
    let sway = if calm { Vec3::ZERO } else { vec3(0.04 * (t * 0.23).sin(), 0.025 * (t * 0.31).sin(), 0.0) };
    let eye = vec3(0.0, 1.6, -3.7) + sway;
    let n = who.len().max(1);
    let spot = |i: usize| {
        let k = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
        let ang = (k - 0.5) * 2.3;
        let back = if row_back(i, n) { 0.5 } else { 0.0 };
        vec3(ang.sin() * 1.75, 0.0, 1.0 - ang.cos() * 0.8 + back)
    };
    let pulse = if calm { 0.6 } else { 0.5 + 0.5 * (t * 2.2).sin() };
    let cam = scene(view, canvas_cam, eye, look, Color::new(0.05, 0.04, 0.05, 1.0), |_| {
        living_room(t, storm);
        // The TV on its stand by the left wall: an old set, the screen full of snow.
        let wood = Color::new(0.3, 0.2, 0.14, 1.0);
        draw_cube(vec3(-3.55, 0.33, 0.6), vec3(0.7, 0.66, 1.3), None, wood);
        draw_cube(vec3(-3.55, 1.05, 0.6), vec3(0.75, 0.78, 0.95), None, Color::new(0.12, 0.12, 0.13, 1.0));
        let snow = 0.35 + 0.25 * ((t * 37.0).sin() * 0.5 + 0.5) + if on == 0 { 0.2 * pulse } else { 0.0 };
        draw_cube(vec3(-3.17, 1.07, 0.6), vec3(0.02, 0.56, 0.72), None, Color::new(snow * 0.8, snow * 0.9, snow, 1.0));
        for k in 0..6 {
            let y = 0.82 + ((t * 0.9 + k as f32 * 0.17) % 1.0) * 0.5;
            draw_cube(vec3(-3.16, y, 0.6), vec3(0.01, 0.012, 0.72), None, Color::new(1.0, 1.0, 1.0, 0.25));
        }
        // The radio on a low cabinet in the back corner: an orange dial that glows.
        draw_cube(vec3(3.45, 0.35, 2.72), vec3(0.75, 0.7, 0.55), None, wood);
        draw_cube(vec3(3.45, 0.86, 2.7), vec3(0.55, 0.32, 0.28), None, Color::new(0.42, 0.3, 0.2, 1.0));
        draw_cube(vec3(3.32, 0.88, 2.555), vec3(0.2, 0.16, 0.01), None, Color::new(1.0, 0.6 + 0.2 * pulse * (on == 2) as i32 as f32, 0.25, 1.0));
        draw_cylinder(vec3(3.65, 1.02, 2.7), 0.006, 0.006, 0.55, None, Color::new(0.75, 0.75, 0.78, 1.0));
        // The bookshelf against the right wall, full.
        draw_cube(vec3(3.95, 1.0, 0.2), vec3(0.42, 2.0, 1.6), None, Color::new(0.26, 0.17, 0.11, 1.0));
        for row in 0..4 {
            let y = 0.32 + row as f32 * 0.45;
            draw_cube(vec3(3.74, y - 0.03, 0.2), vec3(0.03, 0.03, 1.5), None, Color::new(0.34, 0.23, 0.15, 1.0));
            for b in 0..9 {
                let h = (row * 9 + b) as u32;
                let hh = 0.24 + (h % 4) as f32 * 0.03;
                let col = [Color::new(0.55, 0.15, 0.15, 1.0), Color::new(0.15, 0.3, 0.5, 1.0), Color::new(0.75, 0.62, 0.3, 1.0), Color::new(0.2, 0.42, 0.25, 1.0)][(h * 7 % 4) as usize];
                draw_cube(vec3(3.76, y + hh / 2.0, -0.45 + b as f32 * 0.16), vec3(0.22, hh, 0.12), None, col);
            }
        }
        // Whatever you're looking at glows a little (aqua, the Aero glow).
        let p = STATIONS[on.min(3)];
        for k in 1..4 { crate::view3d::sphere(p, 0.35 + k as f32 * 0.18, None, Color::new(0.35, 0.85, 1.0, 0.03 * pulse)); }
        // The family, looking where you look.
        for (i, (name, col, talking)) in who.iter().enumerate() {
            let base = spot(i);
            let scale = if name.contains("Kigo") { 0.8 } else if name.contains("Atlas") { 1.08 } else { 1.0 };
            let bob = if calm { 0.0 } else { 0.015 * (t * 1.6 + i as f32).sin() };
            let hop = if *talking && !calm { 0.04 * (t * 9.0).sin().abs() } else { 0.0 };
            // Whoever's talking looks at you instead.
            person(base + vec3(0.0, bob + hop, 0.0), *col, if *talking { eye } else { look }, scale);
        }
        let f = vec2(look.x + 2.7, look.z - 1.6).normalize_or_zero();
        crate::view3d::clawd3d(vec3(-2.7, 0.6, 1.6), f, t, false, 1.15, &|c, _| c);
    });
    let mut out = [None; 4];
    for (k, p) in STATIONS.iter().enumerate() { out[k] = view3d::project(&cam, *p); }
    out
}

/// The title room's two rows: the middle one in front, then back, front, back... outwards.
fn row_back(i: usize, n: usize) -> bool { (i as i32 - (n as i32 - 1) / 2).abs() % 2 == 1 }

/// 6.0 REBORN: the title after the black hole. The family stands on a floating island of the old world (a scrap of
/// the living room floor, the rug still on it), crystals growing at its edge, the hole's cold ring turning in the
/// sky behind them, and pieces of the house drifting past: the sofa, the lamp, a door, the window.
pub fn reborn_title(view: &RenderTarget, canvas_cam: &Camera2D, t: f32, who: &[(String, Color, bool)]) {
    let calm = super::settings::FULL.reduce_motion;
    let a = if calm { 0.3 } else { 0.3 + 0.18 * (t * 0.04).sin() };
    let center = vec3(0.0, 1.0, 0.4);
    let eye = center + vec3(a.sin() * 5.6, 0.9 + 0.1 * (t * 0.09).sin(), -a.cos() * 5.6);
    let fwd = (center - eye).normalize();
    let right = fwd.cross(vec3(0.0, 1.0, 0.0)).normalize();
    let look = center - right * 2.5 + vec3(0.0, 0.25, 0.0);
    let n = who.len().max(1);
    let spot = |i: usize| {
        let k = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
        let ang = (k - 0.5) * 2.3;
        let back = if row_back(i, n) { 0.5 } else { 0.0 };
        vec3(ang.sin() * 1.75, 0.0, 1.0 - ang.cos() * 0.8 + back)
    };
    let cam = scene(view, canvas_cam, eye, look, Color::new(0.025, 0.015, 0.06, 1.0), |_| {
        // Stars all around (below too: there's nothing under the island).
        for i in 0..260u32 {
            let h = i.wrapping_mul(2654435761);
            let az = (h % 6283) as f32 / 1000.0;
            let el = ((h / 6283) % 2000) as f32 / 1000.0 - 1.0;
            let p = vec3(az.cos() * el.cos(), el.sin(), az.sin() * el.cos()) * 30.0 + vec3(0.0, 1.0, 0.0);
            crate::view3d::sphere(p, 0.05 + (i % 3) as f32 * 0.02, None, Color::new(0.85, 0.85, 1.0, 0.45 + 0.4 * (t * 0.8 + i as f32).sin().abs()));
        }
        // The remnant ring behind them, high up: black in the middle, a slow cold disk.
        let ring = vec3(-1.5, 5.2, 14.0);
        crate::view3d::sphere(ring, 2.4, None, BLACK);
        for i in 0..160 {
            let f = i as f32 / 160.0;
            let an = f * std::f32::consts::TAU + t * if calm { 0.05 } else { 0.18 };
            let band = 1.3 + ((i * 7) % 13) as f32 / 13.0 * 1.2;
            let (s, c) = an.sin_cos();
            let p = ring + vec3(c * 2.4 * band, s * 2.4 * band * 0.25, s * 2.4 * band * 0.45);
            let heat = 1.0 - (band - 1.3) / 1.2;
            draw_cube(p, vec3(0.16, 0.05, 0.16), None, Color::new(0.55 + 0.4 * heat, 0.45 + 0.5 * heat, 1.0, 0.9));
        }
        // Aurora.
        for k in 0..2 {
            for i in 0..90 {
                let f = i as f32 / 90.0;
                let x = -14.0 + f * 28.0;
                let z = 10.0 + k as f32 * 4.0 + (f * 5.0 + t * 0.2 + k as f32).sin() * 2.0;
                let y = 7.5 + k as f32 * 1.5 + (f * 4.0 + t * 0.25).sin() * 0.8;
                let c = if k == 0 { Color::new(0.4, 1.0, 0.85, 0.25) } else { Color::new(0.75, 0.5, 1.0, 0.25) };
                draw_line_3d(vec3(x, y - 1.1, z), vec3(x, y + 1.1, z), c);
            }
        }
        // The island: a slab of the old floor, ragged rock underneath, the rug still on it.
        draw_cube(vec3(0.0, -0.15, 0.8), vec3(7.0, 0.3, 4.6), None, Color::new(0.26, 0.2, 0.3, 1.0));
        draw_plane(vec3(0.0, 0.005, 0.8), vec2(3.5, 2.3), None, Color::new(0.3, 0.22, 0.34, 1.0));
        draw_plane(vec3(0.0, 0.012, 0.6), vec2(2.4, 1.5), None, Color::new(0.38, 0.2, 0.42, 1.0));
        for i in 0..9 {
            let x = -3.0 + i as f32 * 0.75;
            let d = 0.6 + ((i * 5) % 4) as f32 * 0.35;
            draw_cylinder(vec3(x, -0.3 - d, 0.8 + ((i * 3) % 3) as f32 * 0.6 - 0.6), 0.6, 0.05, d, None, Color::new(0.18, 0.14, 0.22, 1.0));
        }
        // Crystals at the edge.
        for (x, z, h) in [(-3.0, 2.6, 1.3), (-2.7, 2.9, 0.7), (3.1, 2.4, 1.6), (2.8, 2.8, 0.8), (3.2, -0.9, 1.0)] {
            let k = 0.85 + 0.15 * (t * 1.2 + x).sin();
            draw_cylinder(vec3(x, 0.0, z), 0.0, 0.2, h, None, Color::new(0.55 * k, 0.85 * k, 1.0, 0.9));
        }
        // Pieces of the house drifting past.
        let drift = |k: f32| if calm { 0.0 } else { k };
        let sofa = vec3(-4.6 + drift((t * 0.05).sin() * 0.4), 1.6 + drift((t * 0.3).sin() * 0.2), 4.5);
        let sofa_c = Color::new(0.24, 0.3, 0.38, 1.0);
        draw_cube(sofa, vec3(2.0, 0.4, 0.8), None, sofa_c);
        draw_cube(sofa + vec3(0.0, 0.4, 0.3), vec3(2.0, 0.5, 0.2), None, sofa_c);
        let lamp = vec3(4.3, 2.3 + drift((t * 0.4 + 1.0).sin() * 0.25), 3.6);
        draw_cylinder(lamp, 0.03, 0.05, 1.2, None, Color::new(0.15, 0.14, 0.13, 1.0));
        draw_cylinder(lamp + vec3(0.0, 1.2, 0.0), 0.15, 0.26, 0.28, None, Color::new(1.0, 0.85, 0.55, 1.0));
        let door = vec3(-2.0, 3.4 + drift((t * 0.25 + 2.0).sin() * 0.3), 7.0);
        draw_cube(door, vec3(0.8, 1.8, 0.08), None, Color::new(0.45, 0.3, 0.2, 1.0));
        crate::view3d::sphere(door + vec3(0.28, -0.1, -0.05), 0.04, None, Color::new(0.85, 0.72, 0.35, 1.0));
        let win = vec3(2.2, 4.2 + drift((t * 0.2 + 3.0).sin() * 0.3), 8.0);
        draw_cube(win, vec3(1.4, 1.0, 0.05), None, Color::new(0.05, 0.08, 0.14, 1.0));
        for dx in [-0.7, 0.0, 0.7] { draw_cube(win + vec3(dx, 0.0, -0.03), vec3(0.05, 1.05, 0.03), None, Color::new(0.2, 0.15, 0.12, 1.0)); }
        // Dust from the old world, drifting up toward the ring.
        for i in 0..40u32 {
            let h = i.wrapping_mul(2246822519);
            let x = (h % 1000) as f32 / 1000.0 * 10.0 - 5.0;
            let z = (h / 1000 % 1000) as f32 / 1000.0 * 6.0 - 1.0;
            let y = ((h / 7 % 1000) as f32 / 1000.0 * 6.0 + t * 0.15).rem_euclid(6.0);
            crate::view3d::sphere(vec3(x, y, z), 0.025, None, Color::new(0.8, 0.75, 1.0, 0.6));
        }
        // The family.
        for (i, (name, col, talking)) in who.iter().enumerate() {
            let base = spot(i);
            let scale = if name.contains("Kigo") { 0.8 } else if name.contains("Atlas") { 1.08 } else { 1.0 };
            let bob = if calm { 0.0 } else { 0.015 * (t * 1.6 + i as f32).sin() };
            let hop = if *talking && !calm { 0.04 * (t * 9.0).sin().abs() } else { 0.0 };
            // 6.1: starlit, with warm amber eyes (never white) and little stars going round them.
            let tw = 0.5 + 0.5 * (t * 1.3 + i as f32 * 1.7).sin();
            let star = Color::new(col.r * 0.6 + 0.16 + 0.05 * tw, col.g * 0.55 + 0.12 + 0.04 * tw, col.b * 0.5 + 0.42 + 0.06 * tw, 1.0);
            let at = base + vec3(0.0, bob + hop, 0.0);
            person(at, star, eye, scale);
            let head = at + vec3(0.0, 1.02 * scale, 0.0);
            let to = (eye - head).normalize_or_zero();
            let side = vec3(-to.z, 0.0, to.x).normalize_or_zero();
            for sg in [-1.0, 1.0] {
                let p = head + to * (0.22 * scale * 0.93) + side * (0.22 * scale * 0.38 * sg) + vec3(0.0, 0.22 * scale * 0.12, 0.0);
                crate::view3d::sphere(p, 0.05 * scale, None, super::reborn::EYES);
            }
            super::reborn::specks3d(at + vec3(0.0, 0.7 * scale, 0.0), i, t);
        }
    });
    for (i, (name, _, talking)) in who.iter().enumerate() {
        let scale = if name.contains("Kigo") { 0.8 } else { 1.0 };
        let up = (i % 3) as f32 * 0.27 + if row_back(i, n) { 0.12 } else { 0.0 };
        label(&cam, spot(i) + vec3(0.0, 1.45 * scale + up, 0.0), name, if *talking { 1.0 } else { 0.75 });
    }
}
