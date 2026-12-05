//! VR (6.1): Hollow Hours in a headset, through OpenXR. Meta Quest (the Quest .apk starts straight in VR) and PC
//! headsets (SteamVR, Quest Link / Air Link, Windows Mixed Reality, Monado on Linux: Settings → Web & meta → VR, or
//! start the game with `--vr` / HOLLOW_VR=1).
//!
//! How it works: the game keeps drawing exactly as it does on a screen (the 2D canvas, the 3D view). In the headset:
//!   - Playing in 3D: the world is drawn again for each eye, from where your head really is, at your real height.
//!     Your right hand holds the flashlight (the beam follows it). The HUD (meters, chat, subtitles, prompts) floats in
//!     front of you and follows your gaze lazily.
//!   - Everywhere else (title, menus, the 2D map, the Mac, settings): the game's screen hangs in a dark room in front
//!     of you, like a cinema screen.
//!
//! Controllers count as a gamepad (pad.rs), so every screen works:
//!   left stick = walk (where you look) / move in menus   right stick = snap turn (30°)
//!   A = talk / use / OK   B = back / Esc   X = hide   Y = 2D/3D map   ☰ (left menu) = pause
//!   left grip = sneak   right grip = voice   left stick click = sprint   right stick click = PANIC
//!   right trigger = OK in menus, radio while playing   left trigger = sneak
//! The controllers rumble with the scares (the same moments as the bHaptics vest).
//!
//! The rest of the game is untouched: where there's no headset (or no OpenXR at all, like on a Mac or iPhone), none
//! of this runs.

use super::*;

/// Is the game showing in a headset right now?
pub fn active() -> bool { imp::active() }

/// Is VR started (maybe still waiting for the headset)?
pub fn on() -> bool { imp::on() }

/// Start VR (Quest: at launch; PCs: when asked). Returns why it couldn't, if it couldn't.
pub fn start() -> Result<(), String> { imp::start() }

/// Stop VR (back to the screen only).
pub fn stop() { imp::stop() }

/// Is the 3D world drawn in the headset itself (so the canvas only carries the HUD, on a see-through background)?
pub fn world_mode(g: &Game) -> bool {
    (active() || sim_on())
        && g.view3d
        && matches!(g.screen, Screen::Play | Screen::Typing(_) | Screen::Paused)
        && !super::reborn::blacked()
        && !super::tube::blacked()
        && !super::rewrite::crashing()
}

/// Rumble both controllers (amplitude 0..1, seconds).
pub fn buzz(amp: f32, secs: f32) { imp::buzz(amp, secs) }

/// Once a frame, after the canvas is drawn: draw both eyes and hand them to the headset, read the controllers.
pub fn frame(g: &mut Game, canvas: &RenderTarget) { imp::frame(g, canvas) }

/// Should the game try VR on its own at launch? (Quest: yes. PCs: only when asked, since starting VR wakes up SteamVR.)
pub fn wanted_at_launch() -> bool {
    cfg!(target_os = "android") || std::env::var("HOLLOW_VR").is_ok() || std::env::args().any(|a| a == "--vr")
}

/// The eye the 3D view is drawn from right now (VR), instead of the game's own camera.
#[derive(Clone)]
pub struct Eye {
    /// projection × view
    pub m: Mat4,
    /// where the eye is (game units)
    pub pos: Vec3,
    /// where the eye looks
    pub look: Vec3,
    /// where the flashlight points (the right hand)
    pub beam: Vec3,
    pub rt: RenderTarget,
}

thread_local! {
    static EYE: std::cell::RefCell<Option<Eye>> = const { std::cell::RefCell::new(None) };
}

/// The eye being drawn (view3d.rs asks).
pub fn eye() -> Option<Eye> { EYE.with(|e| e.borrow().clone()) }

/// A camera with any matrix (OpenXR's eyes look a little sideways: the two halves of the lens aren't symmetric).
struct EyeCam { m: Mat4, rt: RenderTarget, depth: bool }

impl Camera for EyeCam {
    fn matrix(&self) -> Mat4 { self.m }
    fn depth_enabled(&self) -> bool { self.depth }
    fn render_pass(&self) -> Option<RenderPass> { Some(self.rt.render_pass.clone()) }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> { None }
}

/// The projection for an OpenXR field of view (four angles from the middle; left and down are negative).
pub fn projection(l: f32, r: f32, u: f32, d: f32, near: f32, far: f32) -> Mat4 {
    let (tl, tr, tu, td) = (l.tan(), r.tan(), u.tan(), d.tan());
    let (w, h) = (tr - tl, tu - td);
    Mat4::from_cols(
        vec4(2.0 / w, 0.0, 0.0, 0.0),
        vec4(0.0, 2.0 / h, 0.0, 0.0),
        vec4((tr + tl) / w, (tu + td) / h, -(far + near) / (far - near), -1.0),
        vec4(0.0, 0.0, -2.0 * far * near / (far - near), 0.0),
    )
}

/// OpenXR's room (x right, y up, -z ahead) turned to face `body` (the game's yaw: 0 = east, turning right adds).
pub fn room_to_game(body: f32) -> Mat3 {
    let (s, c) = body.sin_cos();
    Mat3::from_cols(vec3(-s, 0.0, c), vec3(0.0, 1.0, 0.0), vec3(-c, 0.0, -s))
}

/// Game units per real metre: the game's eye height (1.05) is a grown-up's (about 1.6 m).
pub const SCALE: f32 = 1.05 / 1.6;

/// Head yaw and pitch from a direction in the room (yaw: turning right adds, like the game's).
pub fn yaw_pitch(fwd: Vec3) -> (f32, f32) {
    (fwd.x.atan2(-fwd.z), fwd.y.clamp(-1.0, 1.0).asin())
}

/// Lazily follows `target`: stays put until you look more than `slack` away, then glides over.
fn follow(cur: f32, target: f32, slack: f32, dt: f32) -> f32 {
    let mut d = (target - cur) % std::f32::consts::TAU;
    if d > std::f32::consts::PI { d -= std::f32::consts::TAU; }
    if d < -std::f32::consts::PI { d += std::f32::consts::TAU; }
    if d.abs() <= slack { return cur; }
    cur + (d - slack * d.signum()) * (1.0 - (-dt * 4.0).exp())
}

/// A flat picture (the canvas) in 3D: centre, facing yaw, width, height. Its texture is upside down, as render
/// targets are in OpenGL.
fn panel(tex: &Texture2D, centre: Vec3, yaw: f32, w: f32, h: f32, uv: Rect, tint: Color) {
    let right = vec3(-yaw.sin(), 0.0, yaw.cos()) * (w / 2.0);
    let up = vec3(0.0, h / 2.0, 0.0);
    let (u0, u1, v0, v1) = (uv.x, uv.x + uv.w, 1.0 - uv.y, 1.0 - uv.y - uv.h);
    let mesh = Mesh {
        vertices: vec![
            Vertex::new2(centre - right + up, vec2(u0, v0), tint),
            Vertex::new2(centre + right + up, vec2(u1, v0), tint),
            Vertex::new2(centre + right - up, vec2(u1, v1), tint),
            Vertex::new2(centre - right - up, vec2(u0, v1), tint),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(tex.clone()),
    };
    draw_mesh(&mesh);
}

/// A controller in your hand (and in the right one, the flashlight).
fn hand(at: Vec3, rot: Mat3, flashlight: bool, lit: bool) {
    let fwd = rot * vec3(0.0, 0.0, -1.0);
    // the controller in your fist: a grip, and a ring over it
    obox(at, rot * Mat3::from_rotation_x(-0.35), vec3(0.018, 0.022, 0.05), Color::new(0.14, 0.14, 0.17, 1.0));
    obox(at + fwd * 0.045 + rot * vec3(0.0, 0.02, 0.0), rot, vec3(0.035, 0.008, 0.03), Color::new(0.2, 0.2, 0.24, 1.0));
    if flashlight {
        // the flashlight: a long body, a wider head, and the lens (lit while the world is on)
        obox(at + fwd * 0.07, rot, vec3(0.014, 0.014, 0.06), Color::new(0.3, 0.29, 0.27, 1.0));
        obox(at + fwd * 0.135, rot, vec3(0.022, 0.022, 0.014), Color::new(0.4, 0.38, 0.35, 1.0));
        crate::view3d::sphere(at + fwd * 0.15, 0.017, None, if lit { Color::new(1.0, 0.93, 0.72, 1.0) } else { Color::new(0.35, 0.35, 0.35, 1.0) });
    } else {
        crate::view3d::sphere(at + fwd * 0.06 + rot * vec3(0.0, 0.03, 0.0), 0.01, None, Color::new(0.55, 0.45, 0.9, 1.0));
    }
}

/// A box turned any way (the game's own cubes only sit square to the world). Lit from above.
fn obox(c: Vec3, rot: Mat3, half: Vec3, col: Color) {
    let (x, y, z) = (rot * vec3(half.x, 0.0, 0.0), rot * vec3(0.0, half.y, 0.0), rot * vec3(0.0, 0.0, half.z));
    let shade = |k: f32| Color::new(col.r * k, col.g * k, col.b * k, col.a);
    let mut vertices = vec![];
    let mut indices: Vec<u16> = vec![];
    // each face: its centre direction, the two edges across it, how bright
    for (n, u, v) in [(y, x, z), (-y, z, x), (x, z, y), (-x, y, z), (z, y, x), (-z, x, y)] {
        let up = n.normalize_or_zero().y;
        let k = 0.62 + 0.38 * (up * 0.5 + 0.5);
        let base = vertices.len() as u16;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            vertices.push(Vertex::new2(c + n + u * a + v * b, Vec2::ZERO, shade(k)));
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The dark room the screen hangs in (menus, the title, the 2D map).
/// 6.2: the menus in VR are a place, not a cinema: the cozy living room in 3D all around you (or the other side's
/// starlit void after REBORN), the game's screen floating in it, and the family standing around you on both sides
/// of it, turned toward you, breathing, looking at you.
fn theater(g: &Game, eye: Vec3, dir: Vec3, t: f32) {
    let reb = super::reborn::on();
    clear_background(if reb { Color::new(0.02, 0.01, 0.05, 1.0) } else { Color::new(0.03, 0.02, 0.015, 1.0) });
    let floor = eye.y - 1.05;
    let c = vec3(eye.x, floor, eye.z);
    let side = vec3(-dir.z, 0.0, dir.x);
    if reb {
        // The other side: a floating island of floor in the stars.
        draw_cylinder(c - vec3(0.0, 0.25, 0.0), 4.0, 3.2, 0.25, None, Color::new(0.16, 0.12, 0.26, 1.0));
        draw_cylinder(c - vec3(0.0, 0.005, 0.0), 4.0, 4.0, 0.01, None, Color::new(0.3, 0.22, 0.45, 1.0));
        for i in 0..200u32 {
            let h = i.wrapping_mul(2654435761);
            let a = (h % 6283) as f32 / 1000.0;
            let e = -0.9 + ((h / 6283) % 1000) as f32 / 1000.0 * 1.8;
            let p = eye + vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 25.0;
            crate::view3d::sphere(p, 0.06, None, Color::new(0.85, 0.8, 1.0, 0.4 + 0.4 * (t * 0.7 + i as f32).sin().abs()));
        }
    } else {
        // The cozy house's living room: wooden floor, a rug, walls, a lamp, a window with the night outside.
        draw_plane(c, vec2(5.0, 5.0), None, Color::new(0.3, 0.2, 0.14, 1.0));
        draw_plane(c + vec3(0.0, 0.005, 0.0) + dir * 0.9, vec2(0.9, 0.7), None, Color::new(0.38, 0.11, 0.11, 1.0));
        let wall = Color::new(0.33, 0.24, 0.18, 1.0);
        for (n, w) in [(dir, 5.0f32), (-dir, 5.0), (side, 5.0), (-side, 5.0)] {
            let centre = c + n * w + vec3(0.0, 1.6, 0.0);
            let size = if n.x.abs() > n.z.abs() { vec3(0.1, 3.2, 10.0) } else { vec3(10.0, 3.2, 0.1) };
            draw_cube(centre, size, None, wall);
        }
        draw_cube(c + vec3(0.0, 3.2, 0.0), vec3(10.0, 0.05, 10.0), None, Color::new(0.2, 0.15, 0.11, 1.0));
        // The window behind the screen, high up: night sky.
        let win = c + dir * 4.94 + side * 2.6 + vec3(0.0, 2.0, 0.0);
        draw_cube(win, vec3(1.2, 0.9, 1.2) * 0.9, None, Color::new(0.04, 0.06, 0.14, 1.0));
        // A floor lamp, warm, flickering a little.
        let lamp = c + dir * 1.8 - side * 2.4;
        let fl = 0.9 + 0.1 * (t * 11.0).sin() * (t * 2.3).sin();
        draw_cylinder(lamp, 0.04, 0.05, 1.6, None, Color::new(0.15, 0.15, 0.15, 1.0));
        draw_cylinder(lamp + vec3(0.0, 1.55, 0.0), 0.16, 0.26, 0.3, None, Color::new(0.95 * fl, 0.8 * fl, 0.55 * fl, 1.0));
        crate::view3d::sphere(lamp + vec3(0.0, 1.6, 0.0), 1.3, None, Color::new(1.0, 0.85, 0.5, 0.05 * fl));
    }
    // The family, around you on both sides of the screen, turned to you.
    let fam = super::kind_characters();
    for (i, f) in fam.iter().enumerate() {
        // Alternating left and right of the screen, further round each time (never in front of it).
        let ang = if i % 2 == 0 { -1.0 } else { 1.0 } * (0.95 + (i / 2) as f32 * 0.45);
        let toward = dir * ang.cos() + side * ang.sin();
        let base = c + toward * 2.1;
        let col = if reb {
            Color::new(f.color.r * 0.6 + 0.16, f.color.g * 0.55 + 0.12, f.color.b * 0.5 + 0.42, 1.0)
        } else { f.color };
        let breathe = 0.015 * (t * 1.4 + i as f32).sin();
        let scale = if f.name == "Kigo" { 0.8 } else if f.name == "Atlas" { 1.08 } else { 1.0 };
        let body = Color::new(col.r * 0.85, col.g * 0.85, col.b * 0.85, 1.0);
        draw_cube(base + vec3(0.0, 0.62 * scale + breathe, 0.0), vec3(0.36, 0.56, 0.36) * scale, None, body);
        for s in [-0.09, 0.09] {
            draw_cube(base + side * s * scale + vec3(0.0, 0.17 * scale, 0.0), vec3(0.09, 0.34, 0.09) * scale, None, Color::new(col.r * 0.7, col.g * 0.7, col.b * 0.7, 1.0));
        }
        let head = base + vec3(0.0, 1.05 * scale + breathe, 0.0);
        crate::view3d::sphere(head, 0.22 * scale, None, col);
        // Eyes on the side of the head that faces you.
        let to = (eye - head).normalize_or_zero();
        let across = vec3(-to.z, 0.0, to.x).normalize_or_zero();
        let eye_col = if reb { super::reborn::EYES } else { BLACK };
        for sg in [-1.0, 1.0] {
            crate::view3d::sphere(head + to * 0.2 * scale + across * 0.08 * sg * scale + vec3(0.0, 0.03, 0.0), 0.045 * scale, None, eye_col);
        }
    }
    let _ = g;
}

/// What one eye sees (the headset and the emulator draw exactly the same thing).
struct Scene<'a> {
    canvas: &'a RenderTarget,
    /// your eyes' resting place in the game
    anchor: Vec3,
    /// which way the floating screen faces
    panel_yaw: f32,
    /// the 3D world (true) or the cinema room (false)
    world: bool,
    /// (0 = left / 1 = right, where, grip rotation, pointing rotation)
    hands: &'a [(usize, Vec3, Mat3, Mat3)],
    beam: Option<Vec3>,
    t: f32,
}

fn draw_eye(g: &Game, s: &Scene, rt: &RenderTarget, mat: Mat4, pos: Vec3, look: Vec3) {
    let cam = EyeCam { m: mat, rt: rt.clone(), depth: true };
    let dir = vec3(s.panel_yaw.cos(), 0.0, s.panel_yaw.sin());
    let shape = VH / vw();
    if s.world {
        EYE.with(|e| *e.borrow_mut() = Some(Eye { m: mat, pos, look, beam: s.beam.unwrap_or(look), rt: rt.clone() }));
        view3d::render(g, rt);
        EYE.with(|e| *e.borrow_mut() = None);
        set_camera(&cam);
        for h in s.hands { hand(h.1, h.3, h.0 == 1, true); }
        // The HUD floats in front of you, always on top.
        set_camera(&EyeCam { m: mat, rt: rt.clone(), depth: false });
        let w = 1.45;
        panel(&s.canvas.texture, s.anchor + dir * 1.1 + vec3(0.0, -0.05, 0.0), s.panel_yaw, w, w * shape, Rect::new(0.0, 0.0, 1.0, 1.0), WHITE);
    } else {
        set_camera(&cam);
        theater(g, pos, dir, s.t);
        let c = s.anchor + dir * 2.2;
        let w = 2.7;
        // a soft glow behind the screen, and an opaque back so it never looks washed out
        panel(&s.canvas.texture, c + dir * 0.05, s.panel_yaw, w * 1.04, w * shape * 1.06, Rect::new(0.0, 0.0, 0.01, 0.01), Color::new(0.4, 0.3, 0.7, 0.35));
        panel(&s.canvas.texture, c + dir * 0.01, s.panel_yaw, w, w * shape, Rect::new(0.0, 0.0, 0.0, 0.0), BLACK);
        panel(&s.canvas.texture, c, s.panel_yaw, w, w * shape, Rect::new(0.0, 0.0, 1.0, 1.0), WHITE);
        for h in s.hands { hand(h.1, h.3, false, false); }
    }
    unsafe { get_internal_gl().flush(); }
}

/// The inside of a headset lens: clear in the middle, fading to black at the round edge (stretched over one eye).
fn lens_texture() -> Texture2D {
    let n = 256u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let (u, v) = (x as f32 / (n - 1) as f32 * 2.0 - 1.0, y as f32 / (n - 1) as f32 * 2.0 - 1.0);
            let r = (u * u + v * v).sqrt();
            let k = ((r - 0.9) / 0.22).clamp(0.0, 1.0);
            img.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.0, k * k * (3.0 - 2.0 * k)));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

// ---------------- the VR emulator ----------------
//
// No headset? F8 (or Settings → Web & meta → VR emulator, or HOLLOW_VR_SIM=1) shows what VR mode looks like in the
// game's own window: one picture per eye, side by side, exactly as a headset would get them (the same drawing code).
// The mouse is your head, the keys are the controllers, your "hands" hold still in front of you. Works on any
// computer, Macs too.

struct Sim { eyes: Option<(RenderTarget, RenderTarget, u32, u32)>, panel_yaw: f32, last: f64, lens: Option<Texture2D> }

thread_local! {
    static SIM: std::cell::RefCell<Option<Sim>> = const { std::cell::RefCell::new(None) };
    static SIM_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Is the VR emulator showing?
pub fn sim_on() -> bool { SIM_ON.with(|s| s.get()) }

/// Turn the VR emulator on or off.
pub fn sim_toggle() {
    let on = !sim_on();
    SIM_ON.with(|s| s.set(on));
    SIM.with(|s| *s.borrow_mut() = on.then(|| Sim { eyes: None, panel_yaw: f32::NAN, last: get_time(), lens: None }));
}

/// Should the emulator start with the game (HOLLOW_VR_SIM=1 or --vr-sim)?
pub fn sim_wanted_at_launch() -> bool {
    std::env::var("HOLLOW_VR_SIM").is_ok() || std::env::args().any(|a| a == "--vr-sim")
}

/// One emulated headset frame, drawn over the window (after the canvas).
pub fn sim_frame(g: &Game, canvas: &RenderTarget) {
    SIM.with(|s| {
        let mut s = s.borrow_mut();
        let Some(sim) = s.as_mut() else { return };
        let now = get_time();
        let dt = ((now - sim.last) as f32).clamp(0.0, 0.1);
        sim.last = now;
        let (sw, sh) = (screen_width(), screen_height());
        // Each eye: half the window, at the window's real pixels.
        let (ew, eh) = (((sw / 2.0) * screen_dpi_scale()).max(64.0) as u32, (sh * screen_dpi_scale()).max(64.0) as u32);
        if sim.eyes.as_ref().is_none_or(|e| e.2 != ew || e.3 != eh) {
            let rt = || render_target_ex(ew, eh, RenderTargetParams { sample_count: 1, depth: true });
            sim.eyes = Some((rt(), rt(), ew, eh));
        }
        let world = world_mode(g);
        // Your head: in the world, where the mouse looks; in menus, straight at the screen.
        let pitch = if world { g.pitch } else { 0.0 };
        let head = Mat3::from_rotation_x(pitch);
        let m = room_to_game(g.yaw);
        if sim.panel_yaw.is_nan() { sim.panel_yaw = g.yaw; }
        sim.panel_yaw = follow(sim.panel_yaw, g.yaw, if world { 0.5 } else { 0.0 }, dt);
        let anchor = view3d::eye_anchor(g);
        let to_game = |p: Vec3| anchor + m * (p * SCALE);
        // Hands held in front of you, a little below the eyes; the right one points the flashlight where you look.
        let flat = Mat3::from_rotation_x(pitch * 0.6 - 0.15);
        let hands = [
            (0usize, to_game(vec3(-0.2, -0.33, -0.3)), m * flat, m * flat),
            (1usize, to_game(head * vec3(0.18, -0.3, -0.33)), m * head, m * head * Mat3::from_rotation_x(-0.05)),
        ];
        let beam = Some(m * head * vec3(0.0, 0.0, -1.0));
        let scene = Scene { canvas, anchor, panel_yaw: sim.panel_yaw, world, hands: &hands, beam, t: now as f32 };
        let (l, r) = (sim.eyes.as_ref().unwrap().0.clone(), sim.eyes.as_ref().unwrap().1.clone());
        // A headset-like lens: about 100° across, a little taller than wide.
        let tan_h = 50f32.to_radians().tan();
        let tan_v = tan_h * eh as f32 / ew as f32;
        let proj = projection(-tan_h.atan(), tan_h.atan(), tan_v.atan(), -tan_v.atan(), 0.03, 120.0);
        for (side, rt) in [(-1.0f32, &l), (1.0, &r)] {
            let eye_room = head * vec3(side * 0.032, 0.0, 0.0);
            let pos = to_game(eye_room);
            let rot = m * head;
            let mat = proj * Mat4::from_mat3(rot.transpose()) * Mat4::from_translation(-pos);
            draw_eye(g, &scene, rt, mat, pos, rot * vec3(0.0, 0.0, -1.0));
        }
        // Into the window: left eye, right eye, like the inside of a headset.
        set_default_camera();
        clear_background(BLACK);
        let half = sw / 2.0;
        for (i, rt) in [&l, &r].into_iter().enumerate() {
            draw_texture_ex(&rt.texture, half * i as f32, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(half, sh)), flip_y: true, ..Default::default() });
            // the lens's round edge
            let lens = sim.lens.get_or_insert_with(lens_texture);
            draw_texture_ex(lens, half * i as f32, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(half, sh)), ..Default::default() });
        }
        draw_line(half, 0.0, half, sh, 3.0, BLACK);
        // The lens edges are see-through black: keep the window itself fully opaque (screenshots, see-through windows).
        unsafe {
            use miniquad::gl::*;
            get_internal_gl().flush();
            glColorMask(0, 0, 0, 1);
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT);
            glColorMask(1, 1, 1, 1);
        }
        let tip = "VR EMULATOR  ·  what a headset sees, one picture per eye  ·  mouse = your head  ·  F8 = off";
        let tw = measure_text(tip, None, 16, 1.0).width;
        draw_rectangle(sw / 2.0 - tw / 2.0 - 10.0, sh - 30.0, tw + 20.0, 24.0, Color::new(0.0, 0.0, 0.0, 0.75));
        draw_text(tip, sw / 2.0 - tw / 2.0, sh - 13.0, 16.0, Color::new(0.75, 0.65, 1.0, 1.0));
    });
}

#[cfg(any(target_os = "android", target_os = "windows", target_os = "linux"))]
mod imp {
    use super::*;
    use openxr as xr;
    use std::cell::RefCell;
    use std::collections::HashSet;

    #[cfg(target_os = "android")]
    type G = xr::OpenGlEs;
    #[cfg(not(target_os = "android"))]
    type G = xr::OpenGL;

    const VIEW: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;
    const GL_RGBA8: u32 = 0x8058;
    const GL_SRGB8_ALPHA8: u32 = 0x8C43;
    const GL_READ_FRAMEBUFFER_BINDING: u32 = 0x8CAA;

    struct Hand { grip: xr::Space, aim: xr::Space, path: xr::Path }

    struct Actions {
        set: xr::ActionSet,
        mv: xr::Action<xr::Vector2f>,
        turn: xr::Action<xr::Vector2f>,
        a: xr::Action<bool>,
        b: xr::Action<bool>,
        x: xr::Action<bool>,
        y: xr::Action<bool>,
        menu: xr::Action<bool>,
        panic: xr::Action<bool>,
        sprint: xr::Action<bool>,
        trig_l: xr::Action<f32>,
        trig_r: xr::Action<f32>,
        grip_l: xr::Action<f32>,
        grip_r: xr::Action<f32>,
        buzz: xr::Action<xr::Haptic>,
        hands: [Hand; 2],
    }

    struct Eyes { chain: xr::Swapchain<G>, images: Vec<u32>, rt: RenderTarget, w: u32, h: u32 }

    struct Vr {
        _instance: xr::Instance,
        session: xr::Session<G>,
        waiter: xr::FrameWaiter,
        stream: xr::FrameStream<G>,
        space: xr::Space,
        blend: xr::EnvironmentBlendMode,
        actions: Actions,
        eyes: Vec<Eyes>,
        running: bool,
        fbo: [u32; 2],
        // where you face in the game (snap turns, and the game turning you) and the yaw last given to the game
        body: f32,
        given: Option<f32>,
        panel_yaw: f32,
        turned: bool,
        menu_dir: i32,
        menu_t: f32,
        events: xr::EventDataBuffer,
        last: f64,
    }

    thread_local! {
        static VR: RefCell<Option<Vr>> = const { RefCell::new(None) };
        static TRIED_FAIL: RefCell<Option<String>> = const { RefCell::new(None) };
        // (kept outside VR so the game can ask while a frame is being drawn)
        static RUNNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static BUZZ: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
    }

    pub fn active() -> bool { RUNNING.with(|r| r.get()) }
    pub fn on() -> bool { ON.with(|r| r.get()) }

    pub fn stop() {
        RUNNING.with(|r| r.set(false));
        ON.with(|r| r.set(false));
        VR.with(|v| {
            if let Some(vr) = v.borrow_mut().take() {
                let _ = vr.session.request_exit();
                let fbo = vr.fbo;
                drop(vr);
                unsafe { miniquad::gl::glDeleteFramebuffers(2, fbo.as_ptr()); }
            }
        });
    }

    pub fn buzz(amp: f32, secs: f32) {
        if !active() { return; }
        BUZZ.with(|b| {
            let (a, s) = b.get().unwrap_or((0.0, 0.0));
            b.set(Some((a.max(amp), s.max(secs))));
        });
    }

    pub fn start() -> Result<(), String> {
        if VR.with(|v| v.borrow().is_some()) { return Ok(()); }
        match unsafe { open() } {
            Ok(vr) => {
                VR.with(|v| *v.borrow_mut() = Some(vr));
                ON.with(|r| r.set(true));
                TRIED_FAIL.with(|t| *t.borrow_mut() = None);
                Ok(())
            }
            Err(e) => {
                eprintln!("VR: {e}");
                TRIED_FAIL.with(|t| *t.borrow_mut() = Some(e.clone()));
                Err(e)
            }
        }
    }

    // ---------------- the graphics context the game already has (OpenXR draws with it) ----------------

    #[cfg(target_os = "linux")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_int, c_ulong, c_void};
        type P = *mut c_void;
        let gl = libloading::Library::new("libGL.so.1").map_err(|e| format!("libGL: {e}"))?;
        let cur_dpy: libloading::Symbol<unsafe extern "C" fn() -> P> = gl.get(b"glXGetCurrentDisplay\0").map_err(|e| e.to_string())?;
        let cur_ctx: libloading::Symbol<unsafe extern "C" fn() -> P> = gl.get(b"glXGetCurrentContext\0").map_err(|e| e.to_string())?;
        let cur_draw: libloading::Symbol<unsafe extern "C" fn() -> c_ulong> = gl.get(b"glXGetCurrentDrawable\0").map_err(|e| e.to_string())?;
        let query: libloading::Symbol<unsafe extern "C" fn(P, P, c_int, *mut c_int) -> c_int> = gl.get(b"glXQueryContext\0").map_err(|e| e.to_string())?;
        let choose: libloading::Symbol<unsafe extern "C" fn(P, c_int, *const c_int, *mut c_int) -> *mut P> = gl.get(b"glXChooseFBConfig\0").map_err(|e| e.to_string())?;
        let visual: libloading::Symbol<unsafe extern "C" fn(P, P) -> *mut c_void> = gl.get(b"glXGetVisualFromFBConfig\0").map_err(|e| e.to_string())?;
        let (dpy, ctx, draw) = (cur_dpy(), cur_ctx(), cur_draw());
        if dpy.is_null() || ctx.is_null() { return Err("the game isn't drawing with GLX (VR on Linux needs X11)".into()); }
        let (mut id, mut screen) = (0, 0);
        query(dpy, ctx, 0x8013, &mut id); // GLX_FBCONFIG_ID
        query(dpy, ctx, 0x800C, &mut screen); // GLX_SCREEN
        let attrs = [0x8013, id, 0];
        let mut n = 0;
        let cfgs = choose(dpy, screen, attrs.as_ptr(), &mut n);
        if cfgs.is_null() || n < 1 { return Err("no GLX framebuffer config".into()); }
        let cfg = *cfgs;
        let vi = visual(dpy, cfg);
        // XVisualInfo { Visual *visual; VisualID visualid; ... }
        let visualid = if vi.is_null() { 0 } else { *(vi as *const c_ulong).add(1) as u32 };
        // No waiting for the monitor: the headset sets the pace.
        if let Ok(swap) = gl.get::<unsafe extern "C" fn(P, c_ulong, c_int)>(b"glXSwapIntervalEXT\0") { swap(dpy, draw, 0); }
        std::mem::forget(gl);
        Ok(xr::opengl::SessionCreateInfo::Xlib { x_display: dpy, visualid, glx_fb_config: cfg, glx_drawable: draw, glx_context: ctx })
    }

    #[cfg(target_os = "windows")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_char, c_int, c_void};
        type P = *mut c_void;
        let gl = libloading::Library::new("opengl32.dll").map_err(|e| format!("opengl32: {e}"))?;
        let dc: libloading::Symbol<unsafe extern "system" fn() -> P> = gl.get(b"wglGetCurrentDC\0").map_err(|e| e.to_string())?;
        let ctx: libloading::Symbol<unsafe extern "system" fn() -> P> = gl.get(b"wglGetCurrentContext\0").map_err(|e| e.to_string())?;
        let proc_addr: libloading::Symbol<unsafe extern "system" fn(*const c_char) -> P> = gl.get(b"wglGetProcAddress\0").map_err(|e| e.to_string())?;
        let (h_dc, h_glrc) = (dc(), ctx());
        if h_dc.is_null() || h_glrc.is_null() { return Err("no OpenGL context".into()); }
        let swap = proc_addr(b"wglSwapIntervalEXT\0".as_ptr() as _);
        if !swap.is_null() {
            let swap: unsafe extern "system" fn(c_int) -> c_int = std::mem::transmute(swap);
            swap(0);
        }
        std::mem::forget(gl);
        Ok(xr::opengl::SessionCreateInfo::Windows { h_dc: h_dc as _, h_glrc: h_glrc as _ })
    }

    #[cfg(target_os = "android")]
    unsafe fn binding() -> Result<<G as xr::Graphics>::SessionCreateInfo, String> {
        use std::os::raw::{c_int, c_void};
        type P = *mut c_void;
        let egl = libloading::Library::new("libEGL.so").map_err(|e| format!("libEGL: {e}"))?;
        let cur_dpy: libloading::Symbol<unsafe extern "C" fn() -> P> = egl.get(b"eglGetCurrentDisplay\0").map_err(|e| e.to_string())?;
        let cur_ctx: libloading::Symbol<unsafe extern "C" fn() -> P> = egl.get(b"eglGetCurrentContext\0").map_err(|e| e.to_string())?;
        let query: libloading::Symbol<unsafe extern "C" fn(P, P, c_int, *mut c_int) -> u32> = egl.get(b"eglQueryContext\0").map_err(|e| e.to_string())?;
        let choose: libloading::Symbol<unsafe extern "C" fn(P, *const c_int, *mut P, c_int, *mut c_int) -> u32> = egl.get(b"eglChooseConfig\0").map_err(|e| e.to_string())?;
        let interval: libloading::Symbol<unsafe extern "C" fn(P, c_int) -> u32> = egl.get(b"eglSwapInterval\0").map_err(|e| e.to_string())?;
        let (dpy, ctx) = (cur_dpy(), cur_ctx());
        if dpy.is_null() || ctx.is_null() { return Err("no EGL context".into()); }
        let mut id = 0;
        query(dpy, ctx, 0x3028, &mut id); // EGL_CONFIG_ID
        let attrs = [0x3028, id, 0x3038]; // EGL_CONFIG_ID, id, EGL_NONE
        let (mut cfg, mut n): (P, c_int) = (std::ptr::null_mut(), 0);
        choose(dpy, attrs.as_ptr(), &mut cfg, 1, &mut n);
        if n < 1 { return Err("no EGL config".into()); }
        interval(dpy, 0);
        std::mem::forget(egl);
        Ok(xr::opengles::SessionCreateInfo::Android { display: dpy as _, config: cfg as _, context: ctx as _ })
    }

    #[cfg(target_os = "android")]
    unsafe fn platform() -> xr::AndroidPlatformInfo {
        // The JavaVM, from the thread's JNIEnv (JNINativeInterface entry 219 is GetJavaVM).
        let env = miniquad::native::android::attach_jni_env() as *mut *const *const std::os::raw::c_void;
        let get_vm: unsafe extern "C" fn(*mut *const *const std::os::raw::c_void, *mut *mut std::os::raw::c_void) -> i32 =
            std::mem::transmute(*(*env).add(219));
        let mut vm = std::ptr::null_mut();
        get_vm(env, &mut vm);
        xr::AndroidPlatformInfo::new(vm, miniquad::native::android::ACTIVITY as _)
    }

    unsafe fn open() -> Result<Vr, String> {
        #[cfg(target_os = "android")]
        let pi = platform();
        #[cfg(not(target_os = "android"))]
        let pi = ();
        let entry = xr::Entry::load(&pi).map_err(|e| format!("no OpenXR here ({e})"))?;
        let have = entry.enumerate_extensions().map_err(|e| format!("OpenXR extensions: {e}"))?;
        let mut ext = xr::ExtensionSet::default();
        #[cfg(target_os = "android")]
        {
            if !have.khr_opengl_es_enable { return Err("this headset can't draw with OpenGL ES".into()); }
            ext.khr_opengl_es_enable = true;
            ext.khr_android_create_instance = true;
        }
        #[cfg(not(target_os = "android"))]
        {
            if !have.khr_opengl_enable { return Err("this VR runtime can't draw with OpenGL".into()); }
            ext.khr_opengl_enable = true;
        }
        let instance = entry
            .create_instance(
                &xr::ApplicationInfo { application_name: "Hollow Hours", application_version: 61, engine_name: "Hollow Hours", engine_version: 61, api_version: xr::Version::new(1, 0, 0) },
                &ext, &[], &pi,
            )
            .map_err(|e| format!("couldn't start OpenXR: {e}"))?;
        let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY).map_err(|e| format!("no headset found ({e})"))?;
        let _ = instance.graphics_requirements::<G>(system).map_err(|e| format!("graphics requirements: {e}"))?;
        let blend = instance.enumerate_environment_blend_modes(system, VIEW).ok().and_then(|b| b.first().copied()).unwrap_or(xr::EnvironmentBlendMode::OPAQUE);
        let info = binding()?;
        let (session, waiter, stream) = instance.create_session::<G>(system, &info).map_err(|e| format!("couldn't open the headset ({e})"))?;
        let actions = make_actions(&instance, &session)?;
        let space = session.create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY).map_err(|e| e.to_string())?;

        // One swapchain per eye, a little under the recommended size on a Quest (it draws every cube twice).
        let formats = session.enumerate_swapchain_formats().map_err(|e| e.to_string())?;
        let format = [GL_RGBA8, GL_SRGB8_ALPHA8].into_iter().find(|f| formats.contains(f)).or(formats.first().copied()).ok_or("no swapchain formats")?;
        let k = if cfg!(target_os = "android") { 0.8 } else { 1.0 };
        let mut eyes = vec![];
        for v in instance.enumerate_view_configuration_views(system, VIEW).map_err(|e| e.to_string())? {
            let (w, h) = (((v.recommended_image_rect_width as f32 * k) as u32).max(64), ((v.recommended_image_rect_height as f32 * k) as u32).max(64));
            let chain = session
                .create_swapchain(&xr::SwapchainCreateInfo {
                    create_flags: xr::SwapchainCreateFlags::EMPTY,
                    usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT | xr::SwapchainUsageFlags::TRANSFER_DST,
                    format, sample_count: 1, width: w, height: h, face_count: 1, array_size: 1, mip_count: 1,
                })
                .map_err(|e| format!("swapchain: {e}"))?;
            let images = chain.enumerate_images().map_err(|e| e.to_string())?;
            let rt = render_target_ex(w, h, RenderTargetParams { sample_count: 1, depth: true });
            eyes.push(Eyes { chain, images, rt, w, h });
        }
        let mut fbo = [0u32; 2];
        miniquad::gl::glGenFramebuffers(2, fbo.as_mut_ptr());
        if let Ok(p) = instance.properties() { eprintln!("VR: {} {}", p.runtime_name, p.runtime_version); }
        Ok(Vr {
            _instance: instance, session, waiter, stream, space, blend, actions, eyes, running: false, fbo,
            body: 0.0, given: None, panel_yaw: 0.0, turned: false, menu_dir: 0, menu_t: 0.0,
            events: xr::EventDataBuffer::new(), last: get_time(),
        })
    }

    fn make_actions(instance: &xr::Instance, session: &xr::Session<G>) -> Result<Actions, String> {
        let e = |e: xr::sys::Result| e.to_string();
        let set = instance.create_action_set("play", "Play", 0).map_err(e)?;
        let lr = [instance.string_to_path("/user/hand/left").map_err(e)?, instance.string_to_path("/user/hand/right").map_err(e)?];
        let mv = set.create_action::<xr::Vector2f>("move", "Walk", &[]).map_err(e)?;
        let turn = set.create_action::<xr::Vector2f>("turn", "Turn", &[]).map_err(e)?;
        let a = set.create_action::<bool>("a", "Talk / use / OK", &[]).map_err(e)?;
        let b = set.create_action::<bool>("b", "Back", &[]).map_err(e)?;
        let x = set.create_action::<bool>("x", "Hide", &[]).map_err(e)?;
        let y = set.create_action::<bool>("y", "2D / 3D map", &[]).map_err(e)?;
        let menu = set.create_action::<bool>("menu", "Pause", &[]).map_err(e)?;
        let panic = set.create_action::<bool>("panic", "PANIC", &[]).map_err(e)?;
        let sprint = set.create_action::<bool>("sprint", "Sprint", &[]).map_err(e)?;
        let trig_l = set.create_action::<f32>("trigger_left", "Sneak", &[]).map_err(e)?;
        let trig_r = set.create_action::<f32>("trigger_right", "OK / radio", &[]).map_err(e)?;
        let grip_l = set.create_action::<f32>("grip_left", "Sneak (grip)", &[]).map_err(e)?;
        let grip_r = set.create_action::<f32>("grip_right", "Voice", &[]).map_err(e)?;
        let grip = set.create_action::<xr::Posef>("grip", "Hand", &lr).map_err(e)?;
        let aim = set.create_action::<xr::Posef>("aim", "Pointing", &lr).map_err(e)?;
        let buzz = set.create_action::<xr::Haptic>("buzz", "Rumble", &lr).map_err(e)?;

        let p = |s: &str| instance.string_to_path(s).unwrap_or(xr::Path::NULL);
        // Quest (Touch), Valve Index, HTC Vive, and the simplest controllers of all (every runtime has those).
        let touch = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/thumbstick")),
            xr::Binding::new(&turn, p("/user/hand/right/input/thumbstick")),
            xr::Binding::new(&a, p("/user/hand/right/input/a/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/b/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/x/click")),
            xr::Binding::new(&y, p("/user/hand/left/input/y/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&panic, p("/user/hand/right/input/thumbstick/click")),
            xr::Binding::new(&sprint, p("/user/hand/left/input/thumbstick/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&grip_l, p("/user/hand/left/input/squeeze/value")),
            xr::Binding::new(&grip_r, p("/user/hand/right/input/squeeze/value")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let index = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/thumbstick")),
            xr::Binding::new(&turn, p("/user/hand/right/input/thumbstick")),
            xr::Binding::new(&a, p("/user/hand/right/input/a/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/b/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/a/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/b/click")),
            xr::Binding::new(&y, p("/user/hand/right/input/thumbstick/click")),
            xr::Binding::new(&sprint, p("/user/hand/left/input/thumbstick/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&grip_l, p("/user/hand/left/input/squeeze/value")),
            xr::Binding::new(&grip_r, p("/user/hand/right/input/squeeze/value")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let vive = vec![
            xr::Binding::new(&mv, p("/user/hand/left/input/trackpad")),
            xr::Binding::new(&turn, p("/user/hand/right/input/trackpad")),
            xr::Binding::new(&a, p("/user/hand/right/input/trackpad/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/menu/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/trackpad/click")),
            xr::Binding::new(&trig_l, p("/user/hand/left/input/trigger/value")),
            xr::Binding::new(&trig_r, p("/user/hand/right/input/trigger/value")),
            xr::Binding::new(&y, p("/user/hand/left/input/squeeze/click")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        let simple = vec![
            xr::Binding::new(&a, p("/user/hand/right/input/select/click")),
            xr::Binding::new(&x, p("/user/hand/left/input/select/click")),
            xr::Binding::new(&menu, p("/user/hand/left/input/menu/click")),
            xr::Binding::new(&b, p("/user/hand/right/input/menu/click")),
            xr::Binding::new(&grip, p("/user/hand/left/input/grip/pose")),
            xr::Binding::new(&grip, p("/user/hand/right/input/grip/pose")),
            xr::Binding::new(&aim, p("/user/hand/left/input/aim/pose")),
            xr::Binding::new(&aim, p("/user/hand/right/input/aim/pose")),
            xr::Binding::new(&buzz, p("/user/hand/left/output/haptic")),
            xr::Binding::new(&buzz, p("/user/hand/right/output/haptic")),
        ];
        for (profile, b) in [
            ("/interaction_profiles/oculus/touch_controller", touch),
            ("/interaction_profiles/valve/index_controller", index),
            ("/interaction_profiles/htc/vive_controller", vive),
            ("/interaction_profiles/khr/simple_controller", simple),
        ] {
            if let Err(err) = instance.suggest_interaction_profile_bindings(p(profile), &b) { eprintln!("VR: {profile}: {err}"); }
        }
        session.attach_action_sets(&[&set]).map_err(e)?;
        let hand = |i: usize| -> Result<Hand, String> {
            Ok(Hand {
                grip: grip.create_space(session, lr[i], xr::Posef::IDENTITY).map_err(e)?,
                aim: aim.create_space(session, lr[i], xr::Posef::IDENTITY).map_err(e)?,
                path: lr[i],
            })
        };
        let hands = [hand(0)?, hand(1)?];
        Ok(Actions { set, mv, turn, a, b, x, y, menu, panic, sprint, trig_l, trig_r, grip_l, grip_r, buzz, hands })
    }

    fn v3(v: xr::Vector3f) -> Vec3 { vec3(v.x, v.y, v.z) }
    fn rot(q: xr::Quaternionf) -> Mat3 { Mat3::from_quat(Quat::from_xyzw(q.x, q.y, q.z, q.w).normalize()) }

    pub fn frame(g: &mut Game, canvas: &RenderTarget) {
        let gone = VR.with(|v| {
            let mut v = v.borrow_mut();
            let Some(vr) = v.as_mut() else { return false };
            match unsafe { vr.frame(g, canvas) } {
                Ok(keep) => !keep,
                Err(e) => { eprintln!("VR: {e}"); g.log.push(format!("VR stopped: {e}")); true }
            }
        });
        if gone {
            stop();
            g.status = "VR is off (the headset went away).".into();
        }
        set_default_camera();
    }

    impl Vr {
        /// Returns false once the headset is done with us.
        unsafe fn frame(&mut self, g: &mut Game, canvas: &RenderTarget) -> Result<bool, String> {
            let now = get_time();
            let dt = ((now - self.last) as f32).clamp(0.0, 0.1);
            self.last = now;
            while let Some(ev) = self._instance.poll_event(&mut self.events).map_err(|e| e.to_string())? {
                match ev {
                    xr::Event::SessionStateChanged(s) => match { eprintln!("VR: {:?}", s.state()); s.state() } {
                        xr::SessionState::READY => { self.session.begin(VIEW).map_err(|e| e.to_string())?; self.running = true; RUNNING.with(|r| r.set(true)); }
                        xr::SessionState::STOPPING => { self.session.end().map_err(|e| e.to_string())?; self.running = false; RUNNING.with(|r| r.set(false)); }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => { self.running = false; RUNNING.with(|r| r.set(false)); return Ok(false); }
                        _ => {}
                    },
                    xr::Event::InstanceLossPending(_) => return Ok(false),
                    _ => {}
                }
            }
            if !self.running { return Ok(true); }
            let fs = self.waiter.wait().map_err(|e| e.to_string())?;
            self.stream.begin().map_err(|e| e.to_string())?;
            if !fs.should_render {
                self.stream.end(fs.predicted_display_time, self.blend, &[]).map_err(|e| e.to_string())?;
                return Ok(true);
            }
            let time = fs.predicted_display_time;
            let ac = &self.actions;
            self.session.sync_actions(&[(&ac.set).into()]).map_err(|e| e.to_string())?;
            let world = world_mode(g);

            // ---- the controllers: a gamepad for the game ----
            let s = &self.session;
            let on = |a: &xr::Action<bool>| a.state(s, xr::Path::NULL).map(|x| x.current_state).unwrap_or(false);
            let val = |a: &xr::Action<f32>| a.state(s, xr::Path::NULL).map(|x| x.current_state).unwrap_or(0.0);
            let stick = |a: &xr::Action<xr::Vector2f>| a.state(s, xr::Path::NULL).map(|x| vec2(x.current_state.x, x.current_state.y)).unwrap_or(Vec2::ZERO);
            let dead = |v: Vec2| if v.length() < 0.2 { Vec2::ZERO } else { v * ((v.length() - 0.2) / 0.8 / v.length()) };
            let (mv, turn) = (dead(stick(&ac.mv)), dead(stick(&ac.turn)));
            let mut b: HashSet<pad::Vb> = HashSet::new();
            let mut add = |c: bool, v: pad::Vb| if c { b.insert(v); };
            add(on(&ac.a), pad::Vb::South);
            add(on(&ac.b), pad::Vb::East);
            add(on(&ac.x), pad::Vb::West);
            add(on(&ac.y), pad::Vb::North);
            add(on(&ac.menu), pad::Vb::Start);
            add(on(&ac.panic), pad::Vb::Select);
            add(on(&ac.sprint), pad::Vb::LeftThumb);
            add(val(&ac.trig_l) > 0.5, pad::Vb::LeftTrigger2);
            add(val(&ac.grip_l) > 0.5, pad::Vb::LeftTrigger);
            add(val(&ac.grip_r) > 0.5, pad::Vb::RightTrigger);
            add(val(&ac.trig_r) > 0.5, if world { pad::Vb::RightTrigger2 } else { pad::Vb::South });
            let mut left = Vec2::ZERO;
            if world {
                left = mv;
                // Snap turns: 30° a flick, so nobody gets sick.
                if turn.x.abs() > 0.7 && !self.turned { self.body += 30f32.to_radians() * turn.x.signum(); self.turned = true; }
                if turn.x.abs() < 0.3 { self.turned = false; }
            } else {
                // In menus a stick is the arrow keys (held: it repeats).
                let s = if mv != Vec2::ZERO { mv } else { turn };
                let dir = if s.y > 0.6 { 1 } else if s.y < -0.6 { 2 } else if s.x < -0.6 { 3 } else if s.x > 0.6 { 4 } else { 0 };
                if dir != self.menu_dir { self.menu_dir = dir; self.menu_t = 0.0; } else { self.menu_t += dt; }
                let fire = dir != 0 && (self.menu_t == 0.0 || self.menu_t > 0.4 && ((self.menu_t * 8.0) as i32 % 2 == 0));
                let held = [pad::Vb::DPadUp, pad::Vb::DPadDown, pad::Vb::DPadLeft, pad::Vb::DPadRight];
                if fire { b.insert(held[dir as usize - 1]); }
                // The 2D map still walks with the stick.
                if g.screen == Screen::Play { left = mv; }
            }
            pad::feed_vr(b, left, Vec2::ZERO);

            // Rumble.
            if let Some((amp, secs)) = BUZZ.with(|b| b.take()) {
                for h in &ac.hands {
                    let v = xr::HapticVibration::new().amplitude(amp.clamp(0.0, 1.0)).duration(xr::Duration::from_nanos((secs * 1e9) as i64)).frequency(xr::FREQUENCY_UNSPECIFIED);
                    let _ = ac.buzz.apply_feedback(&self.session, h.path, &v);
                }
            }

            // ---- where your head and hands are ----
            let (_, views) = self.session.locate_views(VIEW, time, &self.space).map_err(|e| e.to_string())?;
            if views.len() < self.eyes.len() { return Err("the headset lost its eyes".into()); }
            let head_pos = views.iter().map(|v| v3(v.pose.position)).sum::<Vec3>() / views.len() as f32;
            let head_rot = rot(views[0].pose.orientation);
            let (hy, hp) = yaw_pitch(head_rot * vec3(0.0, 0.0, -1.0));
            // The game turned you (a cutscene, a spot, the bridge): your body turns with it.
            if let Some(given) = self.given { if (g.yaw - given).abs() > 1e-4 { self.body += g.yaw - given; } }
            if world || g.screen == Screen::Play {
                g.yaw = self.body + hy;
                g.pitch = hp.clamp(-1.1, 1.1);
                self.given = Some(g.yaw);
            } else {
                self.given = None;
            }
            let m = room_to_game(self.body);
            // Leaning is real; walking around the room isn't (it would take you through walls): 0.4 m at most.
            let off = head_pos;
            let clamp = vec3(off.x.clamp(-0.4, 0.4), off.y.clamp(-0.6, 0.4), off.z.clamp(-0.4, 0.4)) - off;
            let anchor = view3d::eye_anchor(g);
            let to_game = |p: Vec3| anchor + m * ((p + clamp) * SCALE);
            let mut hands = vec![];
            for (i, h) in ac.hands.iter().enumerate() {
                let l = h.grip.locate(&self.space, time).map_err(|e| e.to_string())?;
                let a = h.aim.locate(&self.space, time).map_err(|e| e.to_string())?;
                if l.location_flags.contains(xr::SpaceLocationFlags::POSITION_VALID) {
                    let aim = if a.location_flags.contains(xr::SpaceLocationFlags::ORIENTATION_VALID) { m * rot(a.pose.orientation) } else { m * rot(l.pose.orientation) };
                    hands.push((i, to_game(v3(l.pose.position)), m * rot(l.pose.orientation), aim));
                }
            }
            let beam = hands.iter().find(|h| h.0 == 1).map(|h| h.3 * vec3(0.0, 0.0, -1.0));
            let game_yaw = self.body + hy;
            let slack = if world { 0.5 } else { 0.6 };
            self.panel_yaw = follow(self.panel_yaw, game_yaw, slack, dt);
            let t = get_time() as f32;

            // ---- both eyes ----
            let mut layer_views = vec![];
            for (i, view) in views.iter().enumerate().take(self.eyes.len()) {
                let eye = &mut self.eyes[i];
                let pos = to_game(v3(view.pose.position));
                let r = m * rot(view.pose.orientation);
                let fov = view.fov;
                let proj = projection(fov.angle_left, fov.angle_right, fov.angle_up, fov.angle_down, 0.03, 120.0);
                let mat = proj * Mat4::from_mat3(r.transpose()) * Mat4::from_translation(-pos);
                let look = r * vec3(0.0, 0.0, -1.0);
                let scene = Scene { canvas, anchor, panel_yaw: self.panel_yaw, world, hands: &hands, beam, t };
                draw_eye(g, &scene, &eye.rt, mat, pos, look);
                get_internal_gl().flush();
                // Hand the picture over.
                let idx = eye.chain.acquire_image().map_err(|e| e.to_string())?;
                eye.chain.wait_image(xr::Duration::INFINITE).map_err(|e| e.to_string())?;
                let src = match get_internal_gl().quad_context.texture_raw_id(eye.rt.texture.raw_miniquad_id()) {
                    miniquad::RawId::OpenGl(id) => id,
                    #[allow(unreachable_patterns)]
                    _ => 0,
                };
                blit(self.fbo, src, eye.images[idx as usize], eye.w as i32, eye.h as i32);
                eye.chain.release_image().map_err(|e| e.to_string())?;
            }
            for (view, eye) in views.iter().zip(self.eyes.iter()) {
                layer_views.push(
                    xr::CompositionLayerProjectionView::new().pose(view.pose).fov(view.fov).sub_image(
                        xr::SwapchainSubImage::new().swapchain(&eye.chain).image_array_index(0).image_rect(xr::Rect2Di {
                            offset: xr::Offset2Di { x: 0, y: 0 },
                            extent: xr::Extent2Di { width: eye.w as i32, height: eye.h as i32 },
                        }),
                    ),
                );
            }
            let layer = xr::CompositionLayerProjection::new().space(&self.space).views(&layer_views);
            self.stream.end(time, self.blend, &[&layer]).map_err(|e| e.to_string())?;
            Ok(true)
        }
    }

    /// Copies an eye's picture into the headset's image.
    unsafe fn blit(fbo: [u32; 2], src: u32, dst: u32, w: i32, h: i32) {
        use miniquad::gl::*;
        let (mut read, mut draw) = (0, 0);
        glGetIntegerv(GL_READ_FRAMEBUFFER_BINDING, &mut read);
        glGetIntegerv(GL_DRAW_FRAMEBUFFER_BINDING, &mut draw);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, fbo[0]);
        glFramebufferTexture2D(GL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, src, 0);
        glBindFramebuffer(GL_DRAW_FRAMEBUFFER, fbo[1]);
        glFramebufferTexture2D(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, dst, 0);
        glDisable(GL_SCISSOR_TEST);
        glBlitFramebuffer(0, 0, w, h, 0, 0, w, h, GL_COLOR_BUFFER_BIT, GL_LINEAR);
        glFramebufferTexture2D(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, 0, 0);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, read as u32);
        glBindFramebuffer(GL_DRAW_FRAMEBUFFER, draw as u32);
    }
}

#[cfg(not(any(target_os = "android", target_os = "windows", target_os = "linux")))]
mod imp {
    use super::*;
    pub fn active() -> bool { false }
    pub fn on() -> bool { false }
    pub fn start() -> Result<(), String> { Err("VR needs OpenXR, which this system doesn't have (try Windows, Linux or a Meta Quest)".into()) }
    pub fn stop() {}
    pub fn buzz(_: f32, _: f32) {}
    pub fn frame(_: &mut Game, _: &RenderTarget) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_turns_the_way_the_game_does() {
        // Facing east (yaw 0): ahead in the room (-z) is east (+x), the right hand (+x) is south (+z).
        let m = room_to_game(0.0);
        assert!((m * vec3(0.0, 0.0, -1.0) - vec3(1.0, 0.0, 0.0)).length() < 1e-5);
        assert!((m * vec3(1.0, 0.0, 0.0) - vec3(0.0, 0.0, 1.0)).length() < 1e-5);
        // Turning your head right adds to the game's yaw, like the mouse does.
        let (yaw, pitch) = yaw_pitch(vec3(0.5f32.sin(), 0.0, -0.5f32.cos()));
        assert!((yaw - 0.5).abs() < 1e-5 && pitch.abs() < 1e-5);
        // And where the head looks in the game is the body's yaw plus the head's.
        let body = 1.0;
        let f = room_to_game(body) * vec3(0.5f32.sin(), 0.0, -0.5f32.cos());
        assert!((f - vec3((body + 0.5).cos(), 0.0, (body + 0.5).sin())).length() < 1e-5);
    }

    #[test]
    fn a_symmetric_fov_is_an_ordinary_projection() {
        let p = projection(-0.7, 0.7, 0.7, -0.7, 0.1, 100.0);
        let q = Mat4::perspective_rh_gl(1.4, 1.0, 0.1, 100.0);
        for (a, b) in p.to_cols_array().iter().zip(q.to_cols_array()) { assert!((a - b).abs() < 1e-4); }
    }

    #[test]
    fn the_screen_waits_then_follows() {
        assert_eq!(follow(0.0, 0.3, 0.5, 0.016), 0.0);
        let f = follow(0.0, 1.5, 0.5, 0.1);
        assert!(f > 0.0 && f < 1.0);
    }
}
