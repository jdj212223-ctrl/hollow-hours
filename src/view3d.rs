//! Hollow Hours in 3D: a first-person view of the same tile world. The game itself still thinks in tiles (so the
//! rules, mods, multiplayer and the MCP all keep working); this only draws it. 1 tile = 1 unit, tile (x, y) is the
//! 3D point (x, height, y). Tab switches back to the old 2D map.

use super::*;

pub const WALL_H: f32 = 1.7;
const EYE: f32 = 1.05;
/// The 3D view covers the world part of the canvas (the HUD stays 2D under it).
pub const VIEW_H: f32 = MH as f32 * T;

/// The camera: your eyes (lower while hiding, a small bob while walking).
pub fn camera(g: &Game, target: Option<RenderTarget>) -> Camera3D {
    let p = super::drone::view_pos(g) / T;
    let calm = super::settings::FULL.reduce_motion;
    // 8.0: the bob comes from your stride (body.rs), the slide takes you low, speed widens the view.
    let (body_y, fov, _) = super::body::camera();
    let bob = if g.drone.is_some() || g.hidden { 0.0 } else { body_y };
    let _ = calm;
    let shake = if g.fear > 0.75 && !calm { rand::gen_range(-0.015, 0.015) } else { 0.0 };
    let eye = if g.drone.is_some() { 1.55 + 0.03 * (g.clock * 7.0).sin() } else if g.hidden { 0.45 } else { EYE } + bob + shake;
    let pos = vec3(p.x, eye + super::passage::lift(g) + super::reborn::lift() + super::ghost::height(), p.y) + super::reborn::shake();
    let look = vec3(g.yaw.cos() * g.pitch.cos(), g.pitch.sin(), g.yaw.sin() * g.pitch.cos());
    Camera3D {
        position: pos,
        target: pos + look,
        up: vec3(0.0, 1.0, 0.0),
        fovy: if g.drone.is_some() { 1.2 } else { fov },
        aspect: Some(vw() / VIEW_H),
        render_target: target,
        ..Default::default()
    }
}

/// Where your eyes are in VR (xr.rs): the game's eye, without the walking bob and the fear shake (in a headset those
/// would make you sick; your own head does the moving).
pub fn eye_anchor(g: &Game) -> Vec3 {
    let p = super::drone::view_pos(g) / T;
    let eye = if g.drone.is_some() { 1.55 } else if g.hidden { 0.45 } else { EYE };
    vec3(p.x, eye + super::passage::lift(g) + super::reborn::lift(), p.y)
}

/// Where a 3D point shows up on the canvas (None if it's behind you).
pub fn project(cam: &Camera3D, p: Vec3) -> Option<Vec2> {
    let clip = cam.matrix() * vec4(p.x, p.y, p.z, 1.0);
    if clip.w <= 0.05 { return None; }
    let n = clip.truncate() / clip.w;
    if n.x.abs() > 1.3 || n.y.abs() > 1.3 { return None; }
    Some(vec2((n.x + 1.0) / 2.0 * vw() - margin(), (1.0 - n.y) / 2.0 * VIEW_H))
}

/// A headset eye's camera (any matrix: the two halves of the lens aren't symmetric).
struct VrCam(Mat4, RenderTarget);
impl Camera for VrCam {
    fn matrix(&self) -> Mat4 { self.0 }
    fn depth_enabled(&self) -> bool { true }
    fn render_pass(&self) -> Option<RenderPass> { Some(self.1.render_pass.clone()) }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> { None }
}

fn indoors(m: usize) -> bool {
    with_map(m, |d| d.rows[0].iter().filter(|&&c| c == b'#').count() > MW / 2)
}

/// Things far away fade into the dark (how far you can see depends on the map's darkness and your fear).
/// 5.0: and your flashlight. Where you look is lit (a warm cone that reaches further than the fog), everything
/// outside it sinks into the dark. The darker the place, the more the beam matters.
struct Fog { eye: Vec3, dist: f32, col: Color, look: Vec3, dark: f32, beam: Color }
impl Fog {
    fn at(&self, c: Color, p: Vec3) -> Color {
        let to = p - self.eye;
        let d = to.length();
        let cosa = if d > 0.01 { to.dot(self.look) / d } else { 1.0 };
        let cone = ((cosa - 0.80) / 0.16).clamp(0.0, 1.0);
        let cone = cone * cone * (3.0 - 2.0 * cone);
        let reach = (1.0 - d / (self.dist * 1.6)).clamp(0.0, 1.0);
        let lit = cone * reach;
        // Out of the beam: darker (more so in dark places). In it: warmer, brighter.
        let shade = 1.0 - self.dark * 0.72 * (1.0 - lit) + lit * 0.4;
        let c = Color::new(c.r * shade + self.beam.r * lit * 0.08, c.g * shade + self.beam.g * lit * 0.08, c.b * shade + self.beam.b * lit * 0.08, c.a);
        // The fog lifts a little inside the beam.
        let k = (d / (self.dist * (1.0 + lit * 0.5))).clamp(0.0, 1.0).powf(1.3);
        Color::new(c.r + (self.col.r - c.r) * k, c.g + (self.col.g - c.g) * k, c.b + (self.col.b - c.b) * k, c.a)
    }
}

fn mix3(a: Color, b: Color, k: f32) -> Color { Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a) }

fn mul(c: Color, k: f32) -> Color { Color::new(c.r * k, c.g * k, c.b * k, c.a) }

/// Draws the world into `view` (a render target with a depth buffer).
pub fn render(g: &Game, view: &RenderTarget) {
    let mut cam = camera(g, Some(view.clone()));
    // VR (xr.rs): drawn from one eye of the headset instead.
    let vr = super::xr::eye();
    if let Some(e) = &vr {
        cam.position = e.pos;
        cam.target = e.pos + e.look;
        set_camera(&VrCam(e.m, e.rt.clone()));
    } else {
        set_camera(&cam);
    }
    let m = g.map;
    let dark = if g.on(0) { map_dark(m) } else { 0.1 };
    // 5.0 blackouts: everything past your beam goes black.
    let out = super::hunt::blackout();
    let dark = dark.max(out);
    // 6.0: while the black hole takes the house, the roof is already gone.
    let inside = indoors(m) && !super::reborn::roof_off();
    let reborn = super::reborn::on();
    // Every place has its own air (4.0): warm house, cold lab, sodium subway, red tower, deep blue beach.
    let sky = match map_name(m).as_str() {
        "The Helix Lab" => Color::new(0.01, 0.035, 0.03, 1.0),
        super::tube::SUBLEVEL => Color::new(0.005, 0.03, 0.035, 1.0),
        "The Subway" => Color::new(0.04, 0.025, 0.008, 1.0),
        super::story::TOWER_MAP => Color::new(0.045, 0.006, 0.012, 1.0),
        "The Marketplace" => Color::new(0.02, 0.03, 0.03, 1.0),
        "The empty pool" => Color::new(0.01, 0.03, 0.045, 1.0),
        "The Park" => Color::new(0.015, 0.03, 0.02, 1.0),
        "The Town" => Color::new(0.03, 0.03, 0.06, 1.0),
        // 7.2: the Aero Atrium: a bright blue noon, at three in the morning.
        super::aero::MAP => Color::new(0.42, 0.72, 0.97, 1.0),
        n if n.starts_with("The cozy house") => Color::new(0.025, 0.015, 0.008, 1.0),
        _ if inside => Color::new(0.01, 0.01, 0.015, 1.0),
        _ => Color::new(0.02, 0.03, 0.07, 1.0),
    };
    // 5.0: the air itself gets sick with you: green as your infection grows, blood red once every Claude is gone.
    let (total, sick) = g.chars.iter().filter(|c| c.claude).fold((0, 0), |(t, s), c| (t + 1, s + c.infected as usize));
    let gone = g.infection && total > 0 && sick == total;
    let sky = mix3(sky, Color::new(0.02, 0.09, 0.03, 1.0), if g.infection { g.inf * 0.8 } else { 0.0 });
    let sky = if gone { mix3(sky, Color::new(0.12, 0.0, 0.01, 1.0), 0.8) } else { sky };
    // 6.0: the reborn sky is deep violet space; while the hole eats the world, the sky burns at the edges.
    let sky = if reborn && !inside { mix3(sky, Color::new(0.04, 0.02, 0.09, 1.0), 0.8) } else if reborn { mix3(sky, Color::new(0.02, 0.015, 0.04, 1.0), 0.6) } else { sky };
    let sky = mix3(sky, Color::new(0.16, 0.05, 0.01, 1.0), super::reborn::hole_glow() * if inside { 0.15 } else { 0.5 });
    clear_background(sky);
    // The flashlight: where you look (in VR, where your right hand points).
    let look = vr.as_ref().map(|e| e.beam.normalize_or_zero()).unwrap_or((cam.target - cam.position).normalize_or_zero());
    let beam = if gone { Color::new(1.0, 0.3, 0.25, 1.0) } else { mix3(Color::new(1.0, 0.9, 0.7, 1.0), Color::new(0.6, 1.0, 0.6, 1.0), if g.infection { g.inf } else { 0.0 }) };
    let fog = Fog { eye: cam.position, dist: (17.0 - dark * 10.0 - g.fear * 3.0).max(4.5) * (1.0 - out * 0.35), col: if out > 0.0 { mix3(sky, BLACK, out) } else { sky }, look, dark: dark.clamp(0.2, 1.0), beam };
    let (floor, wall, drained) = (map_floor(m), map_wall(m), map_drained(m));
    let t = get_time() as f32;
    let me = vec2(cam.position.x, cam.position.z);

    let aero = super::aero::here(m);
    // 7.2: EVERYTHING is Frutiger Aero now (glossy trees, clear water, glass pillars, shiny people, bubbles outside).
    // The Atrium alone has the noon sky. Reborn keeps its own look.
    let aero_look = !reborn;
    let sick = if g.infection { g.inf } else { 0.0 };
    if aero { aero_sky(cam.position, t, sick); } else if aero_look && !inside { aero_bubbles(cam.position, t, sick, 0.6); }
    // Stars over the beach.
    if !inside && !aero {
        for i in 0..120u32 {
            let h = i.wrapping_mul(2654435761);
            let a = (h % 6283) as f32 / 1000.0;
            let e = 0.15 + ((h / 6283) % 1000) as f32 / 1000.0 * 1.2;
            let p = cam.position + vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 40.0;
            sphere(p, 0.08, None, Color::new(0.85, 0.85, 1.0, 0.5 + 0.4 * (t + i as f32).sin().abs()));
        }
    }

    for y in 0..MH {
        for x in 0..MW {
            let c = tile(m, x as i32, y as i32);
            let center = vec3(x as f32 + 0.5, 0.0, y as f32 + 0.5);
            if vec2(center.x, center.z).distance(me) > fog.dist + 2.0 { continue; }
            let checker = if (x + y) % 2 == 0 { 1.0 } else { 0.93 };
            match c {
                '*' if aero_look => {
                    // An Aero tree: a white trunk and a round, glossy green crown with a shine on top.
                    draw_plane(center, vec2(0.5, 0.5), None, fog.at(floor, center));
                    draw_cylinder(center, 0.08, 0.11, 1.3, None, fog.at(Color::new(0.9, 0.92, 0.9, 1.0), center));
                    let crown = center + vec3(0.0, 1.75, 0.0);
                    sphere(crown, 0.7, None, fog.at(Color::new(0.3, 0.78 + 0.04 * ((x + y) % 3) as f32, 0.3, 1.0), crown));
                    sphere(crown + vec3(-0.22, 0.32, 0.18), 0.22, None, Color::new(1.0, 1.0, 1.0, 0.45));
                }
                '~' if aero_look && g.on(1) && !drained => {
                    // The lagoon: clear turquoise with light dancing on it.
                    let wave = 0.03 * (t * 1.1 + x as f32 * 0.6 + y as f32 * 0.4).sin();
                    draw_plane(center + vec3(0.0, -0.35, 0.0), vec2(0.5, 0.5), None, fog.at(Color::new(0.1, 0.55, 0.65, 1.0), center));
                    draw_plane(center + vec3(0.0, -0.1 + wave, 0.0), vec2(0.5, 0.5), None, Color::new(0.35, 0.9, 0.95, 0.55));
                    let k = ((t * 1.7 + x as f32 * 2.3 + y as f32 * 1.1).sin() * 0.5 + 0.5).powf(6.0);
                    if k > 0.2 { draw_cylinder(center + vec3(0.15, -0.09 + wave, -0.1), 0.18, 0.18, 0.002, None, Color::new(1.0, 1.0, 1.0, 0.5 * k)); }
                }
                '*' => {
                    // A tree: a trunk and a dark crown.
                    draw_plane(center, vec2(0.5, 0.5), None, fog.at(floor, center));
                    draw_cylinder(center, 0.1, 0.14, 1.4, None, fog.at(Color::new(0.3, 0.2, 0.13, 1.0), center));
                    sphere(center + vec3(0.0, 1.8, 0.0), 0.75, None, fog.at(Color::new(0.1, 0.28 + 0.03 * ((x + y) % 3) as f32, 0.12, 1.0), center + vec3(0.0, 1.8, 0.0)));
                }
                '=' => {
                    // Subway tracks: a dark trench with two rails.
                    draw_plane(center - vec3(0.0, 0.5, 0.0), vec2(0.5, 0.5), None, fog.at(Color::new(0.12, 0.11, 0.1, 1.0), center));
                    for dz in [-0.25, 0.25] { draw_cube(center + vec3(0.0, -0.42, dz), vec3(1.0, 0.06, 0.06), None, fog.at(Color::new(0.5, 0.5, 0.52, 1.0), center)); }
                }
                // 6.0: where the world fell into the black hole: nothing (space shows through).
                '%' => {
                    // 6.1: look down into a rift and there are stars under the floor, and a violet glow at the lip.
                    let h = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663);
                    for j in 0..2u32 {
                        let hh = h.wrapping_add(j.wrapping_mul(2654435761));
                        let p = center + vec3((hh % 100) as f32 / 100.0 - 0.5, -1.5 - (hh / 100 % 50) as f32 / 10.0, (hh / 5000 % 100) as f32 / 100.0 - 0.5);
                        sphere(p, 0.03, None, Color::new(0.85, 0.85, 1.0, 0.5 + 0.4 * (t * 0.9 + (hh % 7) as f32).sin().abs()));
                    }
                    draw_plane(center - vec3(0.0, 0.6, 0.0), vec2(0.5, 0.5), None, Color::new(0.25, 0.12, 0.45, 0.25));
                }
                '^' => {
                    // A crystal where the hole's light touched: a tall shard and two small ones, glowing.
                    draw_plane(center, vec2(0.5, 0.5), None, fog.at(mul(floor, checker), center));
                    let k = 0.85 + 0.15 * (t * 1.3 + x as f32).sin();
                    let ice = Color::new(0.55 * k, 0.85 * k, 1.0, 0.9);
                    draw_cylinder(center, 0.0, 0.24, 1.5, None, ice);
                    draw_cylinder(center + vec3(0.22, 0.0, 0.12), 0.0, 0.12, 0.7, None, Color::new(0.7, 0.6, 1.0, 0.9));
                    draw_cylinder(center + vec3(-0.18, 0.0, -0.15), 0.0, 0.1, 0.55, None, ice);
                }
                '#' => {
                    let k = 0.85 + 0.15 * (((x * 7 + y * 13) % 5) as f32 / 4.0);
                    draw_cube(center + vec3(0.0, WALL_H / 2.0, 0.0), vec3(1.0, WALL_H, 1.0), None, fog.at(mul(wall, k * 1.6), center + vec3(0.0, 1.0, 0.0)));
                    if reborn {
                        // Reborn walls: pale stone with a thin seam of light running through them.
                        let glow = 0.6 + 0.4 * (t * 0.8 + (x + y) as f32 * 0.4).sin();
                        draw_cube(center + vec3(0.0, 1.05, 0.0), vec3(1.012, 0.035, 1.012), None, Color::new(0.45 * glow, 0.75 * glow, 1.0 * glow, 1.0));
                    }
                    // 5.0: a dark baseboard and a trim along the top, so rooms read as rooms.
                    draw_cube(center + vec3(0.0, 0.07, 0.0), vec3(1.025, 0.14, 1.025), None, fog.at(mul(wall, 0.7), center));
                    draw_cube(center + vec3(0.0, WALL_H - 0.04, 0.0), vec3(1.02, 0.08, 1.02), None, fog.at(mul(wall, 1.9), center + vec3(0.0, WALL_H, 0.0)));
                    // Windows in the outside walls of indoor places: night, rain, and a green glow far away.
                    let edge = x == 0 || y == 0 || x == MW - 1 || y == MH - 1;
                    if inside && edge && (x * 3 + y * 5) % 6 == 0 {
                        let inward = vec3(if x == 0 { 1.0 } else if x == MW - 1 { -1.0 } else { 0.0 }, 0.0, if y == 0 { 1.0 } else if y == MH - 1 { -1.0 } else { 0.0 });
                        let along = vec3(inward.z.abs(), 0.0, inward.x.abs());
                        let pane = center + inward * 0.51 + vec3(0.0, 1.0, 0.0);
                        let size = along * 0.7 + vec3(0.0, 0.6, 0.0) + inward.abs() * 0.01;
                        let glow = 0.1 + 0.06 * (t * 0.7 + x as f32).sin() + if g.infection { g.inf * 0.2 } else { 0.0 };
                        let pane_c = if reborn { Color::new(0.08 + glow * 0.3, 0.05, 0.16 + glow * 0.4, 1.0) } else { Color::new(0.02, 0.05 + glow * 0.4, 0.09, 1.0) };
                        // 6.0: the black hole outside: the windows burn orange.
                        let hg = super::reborn::hole_glow();
                        draw_cube(pane, size, None, mix3(pane_c, Color::new(1.0, 0.45 + 0.2 * (t * 5.0 + y as f32).sin(), 0.1, 1.0), hg));
                        for r in 0..5 {
                            let off = (r as f32 / 5.0 - 0.4) * 0.6;
                            let fall = 0.28 - ((t * 1.8 + r as f32 * 0.37 + x as f32) % 1.0) * 0.56;
                            draw_cube(pane + along * off + vec3(0.0, fall, 0.0) + inward * 0.005, along * 0.008 + vec3(0.0, 0.07, 0.0) + inward.abs() * 0.005, None, Color::new(0.6, 0.7, 0.85, 0.35));
                        }
                        draw_cube(pane + inward * 0.01, along * 0.04 + vec3(0.0, 0.62, 0.0) + inward.abs() * 0.02, None, fog.at(mul(wall, 0.6), pane));
                        draw_cube(pane + inward * 0.01, along * 0.74 + vec3(0.0, 0.04, 0.0) + inward.abs() * 0.02, None, fog.at(mul(wall, 0.6), pane));
                    }
                }
                '~' => {
                    if !g.on(1) {
                        draw_plane(center, vec2(0.5, 0.5), None, fog.at(Color::new(0.6, 0.62, 0.6, 1.0), center));
                    } else if drained {
                        // The empty pool: a pale tiled pit.
                        draw_plane(center - vec3(0.0, 0.9, 0.0), vec2(0.5, 0.5), None, fog.at(mul(Color::new(0.55, 0.78, 0.8, 1.0), checker), center));
                    } else {
                        let wave = 0.04 * (t * 1.3 + x as f32 * 0.6 + y as f32 * 0.3).sin();
                        draw_plane(center + vec3(0.0, -0.15 + wave, 0.0), vec2(0.5, 0.5), None,
                            fog.at(Color::new(0.04, 0.1 + 0.04 * (t + x as f32 * 0.3).sin(), 0.22, 1.0), center));
                    }
                }
                _ => {
                    let f = if c == ',' { Color::new(floor.r * 1.1, floor.g * 1.05, floor.b * 0.9, 1.0) } else if c == 'r' { rug(m) } else if c == 'x' { mul(floor, 0.75) } else { floor };
                    let way = if c.is_ascii_uppercase() { super::passage::tile_kind(m, x as i32, y as i32) } else { None };
                    let f = if way == Some(super::passage::Kind::Path) { Color::new(0.9, 0.82, 0.45, 1.0) } else { mul(f, checker) };
                    // A stairwell down has no floor (its steps go below).
                    if way != Some(super::passage::Kind::Stairs { up: false }) {
                        draw_plane(center, vec2(0.5, 0.5), None, fog.at(f, center));
                        let hh = (x * 92821 + y * 68917) % 97;
                        if !inside && hh < 9 && c != ',' {
                            // Outside: puddles that catch the sky, and tufts of grass.
                            draw_cylinder(center + vec3(0.1, 0.004, -0.1), 0.32, 0.32, 0.002, None, Color::new(0.25, 0.3, 0.42, 0.45));
                        } else if !inside && hh < 22 {
                            for b in 0..4 {
                                let a = (hh + b * 23) as f32;
                                draw_cube(center + vec3(a.sin() * 0.3, 0.05, a.cos() * 0.3), vec3(0.015, 0.1, 0.015), None, fog.at(Color::new(0.2, 0.4, 0.18, 1.0), center));
                            }
                        }
                    }
                }
            }
            let stair_up = c.is_ascii_uppercase() && super::passage::tile_kind(m, x as i32, y as i32) == Some(super::passage::Kind::Stairs { up: true });
            if inside && c != '#' && !stair_up {
                draw_plane(center + vec3(0.0, WALL_H, 0.0), vec2(0.5, 0.5), None, fog.at(mul(wall, 0.55), center + vec3(0.0, WALL_H, 0.0)));
                // A ceiling light every few tiles: a soft panel and a little pool under it (out in a blackout).
                if x % 5 == 2 && y % 4 == 2 {
                    let on = (1.0 - out) * (0.8 + 0.2 * (t * 3.0 + x as f32 * 1.7).sin().abs());
                    let lc = if super::tube::robot() { Color::new(0.5, 0.9, 1.0, 1.0) } else if reborn { Color::new(0.78, 0.72, 1.0, 1.0) } else { Color::new(1.0, 0.92, 0.75, 1.0) };
                    draw_cube(center + vec3(0.0, WALL_H - 0.02, 0.0), vec3(0.4, 0.03, 0.4), None, Color::new(0.2 + lc.r * 0.7 * on, 0.2 + lc.g * 0.7 * on, 0.2 + lc.b * 0.7 * on, 1.0));
                    if on > 0.05 { draw_cylinder(center + vec3(0.0, 0.01, 0.0), 1.1, 1.1, 0.003, None, Color::new(lc.r, lc.g, lc.b, 0.05 * on)); }
                }
            }
            match c {
                'b' => {
                    let wood = Color::new(0.45, 0.32, 0.22, 1.0);
                    draw_cube(center + vec3(0.0, 0.4, 0.0), vec3(0.96, 0.8, 0.96), None, fog.at(wood, center));
                    draw_cube(center + vec3(0.0, 0.81, 0.0), vec3(0.98, 0.04, 0.98), None, fog.at(mul(wood, 1.25), center));
                }
                'm' => mac_studio(&fog, center, t),
                'y' => {
                    // Your bed: a frame, a white blanket, a pillow.
                    draw_cube(center + vec3(0.0, 0.22, 0.0), vec3(0.98, 0.44, 0.98), None, fog.at(Color::new(0.35, 0.25, 0.18, 1.0), center));
                    draw_cube(center + vec3(0.0, 0.47, 0.0), vec3(0.96, 0.08, 0.96), None, fog.at(Color::new(0.88, 0.88, 0.92, 1.0), center));
                    if (x + y) % 2 == 0 { draw_cube(center + vec3(0.0, 0.55, -0.3), vec3(0.6, 0.1, 0.3), None, fog.at(WHITE, center)); }
                }
                'w' => {
                    // Kigo's lookout: a chair facing a round window full of night.
                    draw_cube(center + vec3(0.0, 0.25, 0.2), vec3(0.5, 0.5, 0.5), None, fog.at(Color::new(0.4, 0.3, 0.2, 1.0), center));
                    draw_cube(center + vec3(0.0, 0.6, 0.42), vec3(0.5, 0.6, 0.06), None, fog.at(Color::new(0.4, 0.3, 0.2, 1.0), center));
                    sphere(center + vec3(0.0, 1.15, -0.45), 0.42, None, Color::new(0.12, 0.2, 0.45, 0.9));
                }
                'g' => {
                    // The generator: a humming green-grey box with a little light.
                    draw_cube(center + vec3(0.0, 0.5, 0.0), vec3(0.96, 1.0, 0.96), None, fog.at(Color::new(0.33, 0.36, 0.3, 1.0), center));
                    sphere(center + vec3(0.0, 1.05, 0.0), 0.06, None, Color::new(1.0, 0.6 + 0.3 * (t * 4.0).sin(), 0.2, 1.0));
                }
                'n' => {
                    // The park bench (where Ember found you).
                    let wood = Color::new(0.45, 0.32, 0.2, 1.0);
                    draw_cube(center + vec3(0.0, 0.42, 0.0), vec3(1.0, 0.06, 0.5), None, fog.at(wood, center));
                    draw_cube(center + vec3(0.0, 0.75, -0.24), vec3(1.0, 0.3, 0.05), None, fog.at(wood, center));
                    for dx in [-0.42, 0.42] { draw_cube(center + vec3(dx, 0.2, 0.0), vec3(0.06, 0.4, 0.45), None, fog.at(Color::new(0.15, 0.15, 0.16, 1.0), center)); }
                }
                't' => {
                    // A lab terminal: a desk with a green screen.
                    draw_cube(center + vec3(0.0, 0.37, 0.0), vec3(0.9, 0.74, 0.6), None, fog.at(Color::new(0.2, 0.21, 0.23, 1.0), center));
                    draw_cube(center + vec3(0.0, 0.98, 0.1), vec3(0.6, 0.4, 0.04), None, Color::new(0.2, 0.85 + 0.1 * (t * 2.0 + x as f32).sin(), 0.45, 1.0));
                }
                'o' => {
                    // ASTRA's pod: a tall glass cylinder, empty, faintly glowing green.
                    if (x + y) % 2 == 0 {
                        draw_cylinder(center, 0.48, 0.5, 2.2, None, Color::new(0.4, 0.95, 0.6, 0.18 + 0.05 * (t * 1.3).sin()));
                    }
                    draw_plane(center + vec3(0.0, 0.02, 0.0), vec2(0.5, 0.5), None, Color::new(0.25, 0.8, 0.45, 0.6));
                }
                'a' => {
                    // ASTRA 9.1 in its pod at the top of Helix Tower (one big pod over the 4x2 block).
                    draw_plane(center + vec3(0.0, 0.02, 0.0), vec2(0.5, 0.5), None, Color::new(0.2, 0.7, 0.4, 0.55));
                    if x == 14 && y == 1 {
                        let c = vec3(15.0, 0.0, 2.0);
                        draw_cylinder(c, 0.95, 1.0, 0.15, None, Color::new(0.2, 0.22, 0.25, 1.0));
                        draw_cylinder(c + vec3(0.0, 0.15, 0.0), 0.9, 0.9, 1.5, None, Color::new(0.4, 1.0, 0.6, 0.16 + 0.05 * (t * 1.1).sin()));
                        let body = Color::new(0.72, 0.75, 0.8, 1.0);
                        draw_cylinder(c + vec3(0.0, 0.2, 0.0), 0.2, 0.24, 0.92, None, body);
                        let head = c + vec3(0.03 * (t * 0.7).sin(), 1.32, 0.0);
                        sphere(head, 0.2, None, body);
                        eyes(head, 0.2, cam.position, Color::new(0.3, 1.0, 0.4, 1.0), 0.04);
                        draw_cylinder(c + vec3(0.0, 1.62, 0.0), 0.95, 1.0, 0.07, None, Color::new(0.2, 0.22, 0.25, 1.0));
                    }
                }
                'Z' if !super::story::tower_open() => {
                    // Helix Tower's door, sealed: a steel slab with a red light.
                    draw_cube(center + vec3(0.0, WALL_H / 2.0, 0.0), vec3(1.0, WALL_H, 1.0), None, fog.at(Color::new(0.3, 0.31, 0.34, 1.0), center));
                    sphere(center + vec3(0.0, WALL_H * 0.75, 0.52), 0.07, None, Color::new(1.0, 0.15 + 0.1 * (t * 3.0).sin(), 0.12, 1.0));
                }
                's' => stove(&fog, center, t, g.fry_t > 0.0),
                'l' => tube(&fog, center, t, x, y, super::tube::robot()),
                '+' => {
                    // The perma-cure bench: a white steel table, a rack of syringes glowing with something clean.
                    draw_cube(center + vec3(0.0, 0.42, 0.0), vec3(0.98, 0.84, 0.7), None, fog.at(Color::new(0.82, 0.85, 0.88, 1.0), center));
                    draw_cube(center + vec3(0.0, 0.86, 0.0), vec3(1.0, 0.04, 0.74), None, fog.at(Color::new(0.92, 0.94, 0.96, 1.0), center));
                    for k in 0..3 {
                        let p = center + vec3(-0.25 + k as f32 * 0.25, 0.93, 0.05);
                        draw_cylinder(p, 0.03, 0.03, 0.16, None, Color::new(0.85, 0.9, 0.95, 0.8));
                        draw_cylinder(p + vec3(0.0, 0.02, 0.0), 0.022, 0.022, 0.09, None, Color::new(0.3, 0.9 + 0.1 * (t * 2.0 + k as f32).sin(), 1.0, 1.0));
                        draw_cylinder(p + vec3(0.0, 0.16, 0.0), 0.004, 0.004, 0.08, None, Color::new(0.8, 0.8, 0.82, 1.0));
                    }
                    draw_cylinder(center + vec3(0.0, 0.01, 0.0), 0.7, 0.7, 0.003, None, Color::new(0.3, 0.9, 1.0, 0.08 + 0.04 * (t * 1.5).sin()));
                }
                'q' if aero_look => {
                    // A glass pillar: a clear aqua tube with a chrome cap and bubbles rising inside.
                    draw_cylinder(center, 0.3, 0.3, WALL_H, None, Color::new(0.55, 0.9, 1.0, 0.3));
                    draw_cylinder(center, 0.34, 0.34, 0.12, None, fog.at(Color::new(0.85, 0.88, 0.92, 1.0), center));
                    draw_cylinder(center + vec3(0.0, WALL_H - 0.1, 0.0), 0.34, 0.34, 0.1, None, fog.at(Color::new(0.92, 0.94, 0.97, 1.0), center));
                    for k in 0..5 {
                        let rise = ((t * (0.25 + k as f32 * 0.06) + x as f32 + k as f32 * 0.37) % 1.0) * (WALL_H - 0.3);
                        sphere(center + vec3(((k * 7) as f32).cos() * 0.15, 0.15 + rise, ((k * 7) as f32).sin() * 0.15), 0.04, None, Color::new(1.0, 1.0, 1.0, 0.6));
                    }
                }
                '@' => aero_fountain(&fog, center, t, x, y, m, if g.infection { g.inf } else { 0.0 }),
                'c' | 'k' | 'f' | 'p' | 'h' | 'v' | 'q' | 'u' | 'e' | 'j' | 'i' | 'z' | 'x' => furniture(&fog, c, center, x, y, t, m),
                'L' => {
                    draw_cylinder(center, 0.03, 0.05, 1.3, None, fog.at(Color::new(0.25, 0.25, 0.27, 1.0), center));
                    let on = 1.0 - out;
                    sphere(center + vec3(0.0, 1.35, 0.0), 0.16, None, Color::new(0.15 + 0.85 * on, 0.12 + 0.73 * on, 0.1 + 0.4 * on, 1.0));
                }
                'd' if g.on(2) => {
                    // A doll on the floor that turns its eyes toward you.
                    let head = center + vec3(0.0, 0.35, 0.0);
                    draw_cylinder(center, 0.1, 0.16, 0.25, None, fog.at(Color::new(0.75, 0.3, 0.35, 1.0), center));
                    sphere(head, 0.14, None, fog.at(Color::new(0.95, 0.85, 0.85, 1.0), head));
                    eyes(head, 0.14, cam.position, BLACK, 0.025);
                }
                c if c.is_ascii_uppercase() => {
                    use super::passage::{self, Kind};
                    let (xi, yi) = (x as i32, y as i32);
                    let side = passage::facing(m, xi, yi);
                    match passage::tile_kind(m, xi, yi) {
                        Some(Kind::Stairs { up }) => passage::draw_stairs(center, side, up, wall, |c, p| fog.at(c, p)),
                        Some(Kind::Door) => {
                            let outside = if inside { Color::new(0.05, 0.08, 0.16, 1.0) } else { Color::new(0.45, 0.32, 0.22, 1.0) };
                            passage::draw_door(center, side, passage::door_open(g, xi, yi), wall, outside, |c, p| fog.at(c, p));
                        }
                        _ => {
                            // An open path onward: a faint column of warm light.
                            draw_cube(center + vec3(0.0, WALL_H / 2.0, 0.0), vec3(0.98, WALL_H, 0.98), None, Color::new(1.0, 0.85, 0.45, 0.12));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // 4.0 lighting: warm pools of light under every lamp (drawn after the floors so they lie on top), with a flicker.
    let calm = super::settings::FULL.reduce_motion;
    for y in 0..MH {
        for x in 0..MW {
            if tile(m, x as i32, y as i32) != 'L' { continue; }
            let c = vec3(x as f32 + 0.5, 0.012, y as f32 + 0.5);
            if vec2(c.x, c.z).distance(me) > fog.dist + 2.0 { continue; }
            let h = (x * 31 + y * 17) as f32;
            let flick = if calm { 1.0 } else { 0.85 + 0.15 * ((t * 7.0 + h).sin() * (t * 2.3 + h * 0.5).sin()).abs() } * (1.0 - out);
            if flick <= 0.01 { continue; }
            for (r, a) in [(2.6, 0.06), (1.7, 0.08), (0.9, 0.1)] {
                draw_cylinder(c, r, r, 0.004, None, Color::new(1.0, 0.8, 0.45, a * flick));
            }
            sphere(c + vec3(0.0, 1.34, 0.0), 0.32, None, Color::new(1.0, 0.85, 0.5, 0.12 * flick));
        }
    }

    // Supplies: red apples and blue bottles, slowly turning so you notice them.
    for (im, p, water) in &g.items {
        if *im != m { continue; }
        let c = vec3(p.x / T, 0.0, p.y / T);
        let bounce = 0.05 * (t * 2.0 + c.x).sin();
        if *water {
            draw_cylinder(c + vec3(0.0, 0.05 + bounce, 0.0), 0.07, 0.07, 0.3, None, fog.at(Color::new(0.35, 0.65, 1.0, 1.0), c));
            draw_cylinder(c + vec3(0.0, 0.35 + bounce, 0.0), 0.03, 0.03, 0.06, None, Color::new(0.85, 0.9, 1.0, 1.0));
        } else {
            sphere(c + vec3(0.0, 0.16 + bounce, 0.0), 0.13, None, fog.at(Color::new(0.85, 0.15, 0.15, 1.0), c));
            draw_cylinder(c + vec3(0.0, 0.27 + bounce, 0.0), 0.01, 0.015, 0.08, None, Color::new(0.3, 0.6, 0.2, 1.0));
        }
    }

    // Weapons on the floor: a bat, a knife.
    for (wm, p, w) in &g.weapon_items {
        if *wm != m { continue; }
        let c = vec3(p.x / T, 0.04, p.y / T);
        match w {
            super::combat::Weapon::Bat => draw_cube(c, vec3(0.75, 0.07, 0.07), None, fog.at(Color::new(0.55, 0.38, 0.22, 1.0), c)),
            super::combat::Weapon::Knife => {
                draw_cube(c + vec3(0.08, 0.0, 0.0), vec3(0.22, 0.02, 0.05), None, fog.at(Color::new(0.85, 0.87, 0.9, 1.0), c));
                draw_cube(c - vec3(0.1, 0.0, 0.0), vec3(0.14, 0.04, 0.05), None, fog.at(Color::new(0.2, 0.16, 0.14, 1.0), c));
            }
        }
    }
    // The rare book: a pink book on the floor, glowing a little so you can spot it.
    for &(bm, p, _) in &g.rare_book {
        if bm == m {
            let c = vec3(p.x / T, 0.04, p.y / T);
            draw_cube(c, vec3(0.22, 0.06, 0.3), None, fog.at(Color::new(0.95, 0.45, 0.7, 1.0), c));
            draw_cube(c + vec3(0.0, 0.035, 0.0), vec3(0.2, 0.01, 0.28), None, fog.at(Color::new(0.98, 0.95, 0.9, 1.0), c));
            draw_cylinder(c - vec3(0.0, 0.03, 0.0), 0.35, 0.35, 0.003, None, Color::new(1.0, 0.5, 0.8, 0.12 + 0.06 * (t * 2.0).sin()));
        }
    }
    // 6.2 Nightmare: figures at the edge of your light that aren't there.
    for (p, a) in super::nightmare::phantoms(m) {
        let b = vec3(p.x / T, 0.0, p.y / T);
        let dark = Color::new(0.02, 0.03, 0.03, a);
        draw_cube(b + vec3(0.0, 0.75, 0.0), vec3(0.34, 1.0, 0.24), None, dark);
        draw_cube(b + vec3(0.0, 0.2, 0.0), vec3(0.26, 0.4, 0.2), None, dark);
        sphere(b + vec3(0.0, 1.45, 0.0), 0.22, None, dark);
        let to = (vec2(cam.position.x, cam.position.z) - vec2(b.x, b.z)).normalize_or_zero();
        let side = vec3(-to.y, 0.0, to.x);
        let eye = g.rules.eye;
        for s in [-1.0, 1.0] {
            sphere(b + vec3(0.0, 1.48, 0.0) + vec3(to.x, 0.0, to.y) * 0.2 + side * 0.08 * s, 0.035, None, Color::new(eye.r, eye.g, eye.b, a));
        }
    }
    // The characters.
    for (k, c) in g.chars.iter().enumerate().filter(|(_, c)| c.map == m) {
        let base = vec3(c.pos.x / T, 0.0, c.pos.y / T) + vec3(super::reborn::glitch(c, k, t), 0.0, 0.0);
        // 7.3: flung by Clawd: up in the air.
        let base = base + vec3(0.0, super::fling::lift(k) + super::day::lift(c), 0.0);
        if c.name == "Clawd" {
            let to = c.target - c.pos;
            let walking = to.length() > 2.0 && c.stun <= 0.0;
            let face = if walking { to.normalize() } else { (vec2(cam.position.x, cam.position.z) - vec2(base.x, base.z)).normalize_or_zero() };
            clawd3d(base, face, t, walking, 1.0, &|col, p| fog.at(col, p));
            continue;
        }
        // Every character a hair different in size, so two that touch never draw the exact same surface (that
        // flickers: stripes, a photosensitivity risk).
        let grow = 1.0 + (k % 13) as f32 * 0.012;
        let disguised = c.mimic && c.crazy <= 0.0;
        let painted = c.disguise_t > 0.0; // a kind AI in disguise: green paint, green eyes, but its halo stays
        let body = if (c.infected && !disguised) || painted { Color::new(c.color.r * 0.45, c.color.g * 0.6 + 0.2, c.color.b * 0.45, 1.0) } else { c.color };
        // 6.1 REBORN: the family starlit, the infected the Hollow (void shades), crazy is glitch mode.
        let body = super::reborn::look(c, body, BLACK, k, t).0;
        let sway = if c.infected { 0.04 * (t * 3.0 + base.x).sin() } else { 0.0 };
        // 4.0: legs and arms that swing as they walk (faster when they chase), facing where they're going.
        let to = c.target - c.pos;
        let walking = to.length() > 2.0 && c.stun <= 0.0;
        let face = if walking { to.normalize() } else { (vec2(cam.position.x, cam.position.z) - vec2(base.x, base.z)).normalize_or_zero() };
        let side = vec3(-face.y, 0.0, face.x);
        let fwd = vec3(face.x, 0.0, face.y);
        let pace = if c.infected && c.sprint > 0.0 { 14.0 } else if c.infected && c.crazy > 0.0 { 11.0 } else { 7.0 };
        let swing = if walking { (t * pace + k as f32).sin() * 0.18 } else { 0.0 };
        let limb = mul(body, 0.8);
        for (s, sgn) in [(-0.09, 1.0), (0.09, -1.0)] {
            let hip = base + side * s * grow;
            draw_cube(hip + fwd * swing * sgn + vec3(0.0, 0.17 * grow, 0.0), vec3(0.09, 0.34 * grow, 0.09), None, fog.at(limb, hip));
            // 8.0 chapter 9: feet.
            let foot = hip + fwd * (swing * sgn + 0.04) + vec3(0.0, 0.03, 0.0);
            draw_cube(foot, vec3(0.11, 0.06, 0.11), None, fog.at(mul(limb, 0.7), foot));
            // 5.0: the infected reach for you when they chase (arms out in front, shaking a little).
            let hunting = c.infected && !disguised && (c.crazy > 0.0 || c.sprint > 0.0) && c.stun <= 0.0;
            if hunting {
                let shake = 0.02 * (t * 23.0 + s * 40.0).sin();
                let arm = base + side * (s * 2.4) * grow + vec3(0.0, 0.78 * grow + shake, 0.0) + fwd * 0.3 * grow;
                draw_cube(arm, vec3(0.07, 0.07, 0.07), None, fog.at(limb, arm));
                for j in 1..5 { let a = arm + fwd * 0.07 * j as f32 * grow; draw_cube(a, vec3(0.07, 0.07, 0.07), None, fog.at(limb, a)); }
            } else if s > 0.0 && !c.infected && !disguised && !painted {
                // 8.0: every AI has a phone (the infected dropped theirs). Standing still they look at it, held up
                // in front; walking it swings in their hand. The screen glows in the dark.
                let shoulder = base + side * (s * 2.7) * grow + vec3(0.0, 0.72 * grow, 0.0);
                let hand = if walking { shoulder - vec3(0.0, 0.34 * grow, 0.0) - fwd * swing * sgn * 0.8 }
                           else { base + side * 0.12 * grow + vec3(0.0, 0.66 * grow, 0.0) + fwd * 0.26 * grow };
                let mid = (shoulder + hand) * 0.5;
                draw_cube(mid, vec3(0.07, (shoulder - hand).length().max(0.12), 0.07), None, fog.at(limb, mid));
                let ph = hand + vec3(0.0, 0.05, 0.0) + fwd * 0.04;
                let lit = super::phones::screen_of(c.name);
                let flick = 0.85 + 0.15 * (t * 1.7 + k as f32).sin();
                // The lit screen faces them, a hair bigger than the case so its glow shows round the edges from behind.
                draw_cube(ph - fwd * 0.012, vec3(0.082, 0.118, 0.082), None, Color::new(lit.r * flick, lit.g * flick, lit.b * flick, 1.0));
                draw_cube(ph + fwd * 0.012, vec3(0.074, 0.132, 0.074), None, fog.at(Color::new(0.07, 0.07, 0.09, 1.0), ph));
            } else {
                let arm = base + side * (s * 2.7) * grow + vec3(0.0, 0.55 * grow, 0.0) - fwd * swing * sgn * 0.8;
                draw_cube(arm, vec3(0.07, 0.36 * grow, 0.07), None, fog.at(limb, arm));
                // 8.0 chapter 9: hands.
                sphere(arm - vec3(0.0, 0.2 * grow, 0.0), 0.05, None, fog.at(mul(limb, 1.1), arm));
            }
        }
        // A soft shadow under everyone.
        draw_cylinder(base + vec3(0.0, 0.015, 0.0), 0.34 * grow, 0.34 * grow, 0.003, None, Color::new(0.0, 0.0, 0.0, 0.38));
        let base = base + vec3(0.0, 0.3 * grow, 0.0);
        // A blocky robot body: a square chunk, same width top to bottom (no skirt, no waist). They're AIs.
        let chest = base + vec3(0.0, 0.3 * grow, 0.0);
        // 8.0 chapter 9: a rounded body with shoulders, and a core in the chest that glows in their own colour
        // (the infected's flickers a sick green). Round, so it looks the same from every side.
        draw_cylinder(chest - vec3(0.0, 0.28 * grow, 0.0), 0.17 * grow, 0.2 * grow, 0.56 * grow, None, fog.at(body, chest));
        for sx in [-1.0, 1.0] { sphere(chest + side * sx * 0.2 * grow + vec3(0.0, 0.22 * grow, 0.0), 0.09 * grow, None, fog.at(mul(body, 0.9), chest)); }
        sphere(chest + vec3(0.0, 0.28 * grow, 0.0), 0.17 * grow, None, fog.at(body, chest));
        let core = if c.infected && !disguised { let f = 0.5 + 0.5 * (t * 2.3 + k as f32).sin().abs(); Color::new(0.35 * f, 1.0 * f, 0.3 * f, 1.0) }
                   else { Color::new(c.color.r * 0.6 + 0.4, c.color.g * 0.6 + 0.4, c.color.b * 0.6 + 0.4, 1.0) };
        sphere(chest + fwd * 0.17 * grow + vec3(0.0, 0.06, 0.0), 0.055 * grow, None, core);
        sphere(chest + fwd * 0.17 * grow + vec3(0.0, 0.06, 0.0), 0.09 * grow, None, Color::new(core.r, core.g, core.b, 0.18));
        // The infected's heads hang off to one side (a little more the longer they've had it).
        let tilt = if c.infected && !disguised { side * 0.07 - vec3(0.0, 0.05, 0.0) } else { Vec3::ZERO };
        let head = base + vec3(sway, 0.78 * grow + (swing.abs() * 0.08), 0.0) + tilt;
        sphere(head, 0.22 * grow, None, fog.at(mul(body, 1.1), head));
        // A neck joint, so the head sits on the body instead of floating.
        draw_cylinder(base + vec3(0.0, 0.56 * grow, 0.0), 0.07, 0.07, 0.06, None, fog.at(mul(body, 0.6), head));
        // 8.0 chapter 9: a dark visor across the face (cracked open on the infected).
        // (only a little in front of the head, so from the side it's a face, not a ball sticking out)
        let visor = head + fwd * 0.055 * grow + vec3(0.0, 0.02, 0.0);
        if !(c.infected && !disguised) { sphere(visor, 0.175 * grow, None, fog.at(Color::new(0.06, 0.07, 0.1, 1.0), visor)); }
        else { for v in 0..4 { let p = visor + side * (v as f32 - 1.5) * 0.06 + vec3(0.0, (v as f32 * 1.7).sin() * 0.03, 0.0); sphere(p, 0.06 * grow, None, fog.at(Color::new(0.04, 0.05, 0.05, 1.0), p)); } }
        if c.kind && !c.infected && !painted {
            // The kind ones: a small antenna with a light in their own colour.
            let tip = head + vec3(0.0, 0.34 * grow, 0.0);
            draw_cylinder(head + vec3(0.0, 0.2, 0.0), 0.012, 0.012, 0.14, None, fog.at(Color::new(0.6, 0.6, 0.62, 1.0), tip));
            sphere(tip, 0.035, None, Color::new(c.color.r, c.color.g, c.color.b, 0.6 + 0.4 * (t * 2.0 + k as f32).sin().abs()));
        }
        // The Mimic's eyes give it away only for a blink now and then.
        let flicker = disguised && (t * 3.1 + base.x).sin() > 0.985;
        let eye = if super::hunt::watcher(k, c) && !disguised { if c.stun > 0.0 { GRAY } else { Color::new(0.92, 0.95, 1.0, 1.0) } } else if painted { g.rules.eye } else if disguised && !flicker { BLACK } else if c.infected { if c.stun > 0.0 { GRAY } else { g.rules.eye } } else if c.crazy > 0.0 { RED } else { BLACK };
        let eye = super::reborn::look(c, body, eye, k, t).1;
        // 8.1: one of the family is inside this one: its eyes are theirs.
        let eye = super::possess::eyes_of(g, k).unwrap_or(eye);
        // ...and the one who went in stands there empty: its eyes go dark.
        let eye = if super::possess::away(k) { Color::new(0.08, 0.08, 0.1, 1.0) } else { eye };
        // 8.0 chapter 9: on the dark visor, the calm ones' eyes are two soft lights.
        let eye = if eye == BLACK && !(c.infected && !disguised) { Color::new(0.82, 0.93, 1.0, 1.0) } else { eye };
        if super::reborn::hollow(c) {
            // The Hollow: violet wisps rising off the shade.
            for w in 0..4 {
                let f = (t * 0.6 + w as f32 * 0.25 + k as f32 * 0.13) % 1.0;
                let p = chest + vec3((w as f32 - 1.5) * 0.1, 0.2 + f * 1.0, 0.05 * (t + w as f32).sin());
                sphere(p, 0.04 * (1.0 - f) + 0.01, None, Color::new(0.6, 0.35, 1.0, 0.5 * (1.0 - f)));
            }
        } else if !c.infected { super::reborn::specks3d(chest + vec3(0.0, 0.2, 0.0), k, t); }
        let chasing = c.infected && !disguised && (c.crazy > 0.0 || c.sprint > 0.0);
        eyes(head, 0.245, cam.position, eye, if chasing { 0.06 } else { 0.045 });
        // 7.2: the Atrium's five are glossy: a shine on the head and body and a clear bubble round the head.
        // Infected, the gloss cracks: black lines over the shine, and the bubble is gone.
        if super::aero::is(c.name) || aero_look { aero_gloss(head, chest, grow, cam.position, c.infected && !disguised, t, k); }
        // 5.0: infected eyes glow in the dark, and they drip.
        if (c.infected && !disguised && c.stun <= 0.0) || c.crazy > 0.0 {
            let pulse = 0.5 + 0.5 * (t * 4.0 + k as f32).sin();
            eyes(head, 0.265, cam.position, Color::new(eye.r, eye.g, eye.b, 0.18 + 0.12 * pulse), if chasing { 0.14 } else { 0.1 });
            for d in 0..3 {
                let fall = ((t * 0.9 + d as f32 * 0.33 + k as f32 * 0.17) % 1.0) * 0.9;
                let drip = head + vec3((d as f32 - 1.0) * 0.08, -0.15 - fall, 0.12 * (d as f32 * 2.1).sin());
                sphere(drip, 0.018, None, Color::new(eye.r * 0.6, eye.g * 0.9, eye.b * 0.5, 0.7 * (1.0 - fall)));
            }
        }
        if c.kind {
            // A small halo over the kind ones.
            for k in 0..10 {
                let a = k as f32 / 10.0 * std::f32::consts::TAU + t;
                sphere(head + vec3(a.cos() * 0.2, 0.32, a.sin() * 0.2), 0.025, None, g.rules.halo);
            }
        }
    }
    // 8.0: cans you threw, where they landed.
    super::play::draw_cans3d(m);
    super::day::draw3d(m, t);
    // 8.0 chapter 9: your own body.
    if !super::ghost::active() { super::firstperson::draw(g, cam.position, &|col, p| fog.at(col, p)); }
    super::ghost::draw3d(g, cam.position, t);
    // You, standing still while you fly the drone.
    if g.drone.is_some() {
        let base = vec3(g.pos.x / T, 0.0, g.pos.y / T);
        draw_cylinder(base, 0.18, 0.22, 0.85, None, fog.at(Color::new(0.95, 0.95, 0.98, 1.0), base));
        sphere(base + vec3(0.0, 1.05, 0.0), 0.19, None, fog.at(Color::new(0.95, 0.85, 0.8, 1.0), base));
    }
    // The other humans in the room.
    for r in g.remotes.iter().filter(|r| r.map == m) {
        let base = vec3(r.pos.x / T, 0.0, r.pos.y / T);
        let col = if r.lc { Color::new(0.4, 0.95, 0.35, 1.0) } else { Color::new(0.85, 0.9, 1.0, if r.hid { 0.35 } else { 1.0 }) };
        draw_cylinder(base, 0.18, 0.22, 0.85, None, fog.at(col, base));
        sphere(base + vec3(0.0, 1.05, 0.0), 0.19, None, fog.at(col, base));
    }
    atmosphere(g, &fog, cam.position, inside, t);
    // 6.0: the black hole (and, after it, the remnant ring, the floating pieces, the aurora) and the memory shards.
    super::reborn::draw3d(cam.position, inside);
    super::reborn::draw_shards3d(m);
    // The tornado: a spinning grey funnel (a ring of dust where it will touch down during the warning).
    if let Some(tw) = &g.tornado {
        let base = vec3((tw.pos.x / T).clamp(1.0, MW as f32 - 1.0), 0.0, tw.pos.y / T);
        let r = g.rules.tornado_radius;
        if tw.warn > 0.0 {
            for k in 0..16 {
                let a = k as f32 / 16.0 * std::f32::consts::TAU + t;
                sphere(base + vec3(a.cos() * r, 0.1, a.sin() * r), 0.08, None, Color::new(0.8, 0.8, 0.85, 0.6));
            }
        } else {
            for k in 0..8 {
                let a = t * (4.0 + k as f32) + k as f32;
                let off = vec3(a.cos() * 0.15, k as f32 * 0.45, a.sin() * 0.15);
                let rr = r * (0.25 + k as f32 * 0.11);
                draw_cylinder(base + off, rr * 1.1, rr, 0.45, None, Color::new(0.5, 0.5, 0.55, 0.55));
            }
        }
    }
}

/// Two eyes on the side of a head that faces the camera.
/// The rug / path colour of a place: a red rug in the house, gravel on the beach and in the park, the yellow
/// safety line in the Subway, grey carpet elsewhere.
pub fn rug(m: usize) -> Color {
    match map_name(m).as_str() {
        n if n.starts_with("The cozy house") => Color::new(0.45, 0.14, 0.13, 1.0),
        "The Park" | "The beach at 3 AM" => Color::new(0.5, 0.46, 0.38, 1.0),
        "The Subway" | "The Town" => Color::new(0.85, 0.72, 0.15, 1.0),
        super::aero::MAP => Color::new(0.9, 0.93, 0.95, 1.0),
        _ => Color::new(0.3, 0.3, 0.34, 1.0),
    }
}

/// The 4.0 furniture (one tile each; neighbours of the same kind join up).
fn furniture(fog: &Fog, c: char, center: Vec3, x: usize, y: usize, t: f32, m: usize) {
    let h = (x.wrapping_mul(73) ^ y.wrapping_mul(151)) as u32;
    let house = map_name(m).starts_with("The cozy house");
    let at = |off: Vec3| center + off;
    match c {
        'c' => {
            // A couch (house) or a pool lounger.
            let col = if house { Color::new(0.42, 0.16, 0.18, 1.0) } else { Color::new(0.85, 0.85, 0.82, 1.0) };
            draw_cube(at(vec3(0.0, 0.22, 0.0)), vec3(1.0, 0.36, 0.8), None, fog.at(col, center));
            draw_cube(at(vec3(0.0, 0.55, -0.32)), vec3(1.0, 0.5, 0.16), None, fog.at(mul(col, 0.85), center));
            if house { draw_cube(at(vec3(0.0, 0.44, 0.05)), vec3(0.9, 0.1, 0.6), None, fog.at(mul(col, 1.2), center)); }
        }
        'k' => {
            // A counter: the house's wooden kitchen, the lab's white benches, the shops' checkouts.
            let (body, top) = if house { (Color::new(0.4, 0.28, 0.2, 1.0), Color::new(0.75, 0.72, 0.68, 1.0)) } else { (Color::new(0.72, 0.74, 0.76, 1.0), Color::new(0.9, 0.92, 0.94, 1.0)) };
            draw_cube(at(vec3(0.0, 0.43, 0.0)), vec3(1.0, 0.86, 0.9), None, fog.at(body, center));
            draw_cube(at(vec3(0.0, 0.88, 0.0)), vec3(1.02, 0.05, 0.94), None, fog.at(top, center));
        }
        'f' => {
            let col = Color::new(0.86, 0.88, 0.9, 1.0);
            draw_cube(at(vec3(0.0, 0.8, 0.0)), vec3(0.9, 1.6, 0.8), None, fog.at(col, center));
            draw_cube(at(vec3(0.0, 1.05, 0.41)), vec3(0.88, 0.02, 0.02), None, fog.at(mul(col, 0.6), center));
            draw_cube(at(vec3(0.3, 0.75, 0.42)), vec3(0.04, 0.4, 0.04), None, fog.at(Color::new(0.5, 0.5, 0.52, 1.0), center));
        }
        'p' => {
            draw_cylinder(center, 0.18, 0.22, 0.35, None, fog.at(Color::new(0.55, 0.3, 0.2, 1.0), center));
            let leaf = Color::new(0.12, 0.35 + 0.05 * (h % 3) as f32, 0.15, 1.0);
            sphere(at(vec3(0.0, 0.62, 0.0)), 0.32, None, fog.at(leaf, center));
            sphere(at(vec3(0.12, 0.85, 0.05)), 0.2, None, fog.at(mul(leaf, 1.2), center));
        }
        'h' => {
            // A shop shelf, stocked with whatever is left.
            draw_cube(at(vec3(0.0, 0.7, 0.0)), vec3(1.0, 1.4, 0.8), None, fog.at(Color::new(0.35, 0.32, 0.3, 1.0), center));
            draw_cube(at(vec3(0.0, 1.36, 0.0)), vec3(1.02, 0.1, 0.84), None, fog.at(Color::new(0.75, 0.18, 0.2, 1.0), center));
            draw_cube(at(vec3(0.0, 0.04, 0.0)), vec3(1.02, 0.08, 0.84), None, fog.at(Color::new(0.2, 0.2, 0.22, 1.0), center));
            for k in 0..3 {
                for j in 0..3 {
                    let hh = h.wrapping_add(k * 7 + j * 13);
                    if hh % 4 == 0 { continue; } // empty spots: it's been a year
                    let col = [Color::new(0.85, 0.25, 0.2, 1.0), Color::new(0.95, 0.8, 0.3, 1.0), Color::new(0.3, 0.6, 0.9, 1.0), Color::new(0.4, 0.75, 0.35, 1.0)][(hh % 4) as usize];
                    for side in [0.38, -0.38] { draw_cube(at(vec3(-0.33 + j as f32 * 0.33, 0.3 + k as f32 * 0.4, side)), vec3(0.24, 0.26, 0.1), None, fog.at(col, center)); }
                }
            }
        }
        'v' => {
            draw_cube(at(vec3(0.0, 0.78, 0.0)), vec3(0.9, 1.56, 0.7), None, fog.at(Color::new(0.15, 0.2, 0.32, 1.0), center));
            let glow = 0.75 + 0.25 * (t * 1.7 + x as f32).sin().max(0.0);
            draw_cube(at(vec3(-0.12, 0.95, 0.36)), vec3(0.55, 0.9, 0.02), None, Color::new(0.35 * glow, 0.7 * glow, 1.0 * glow, 1.0));
            draw_cube(at(vec3(0.3, 0.9, 0.36)), vec3(0.12, 0.3, 0.02), None, Color::new(0.9, 0.3, 0.3, 1.0));
        }
        'q' => {
            draw_cylinder(center, 0.28, 0.28, WALL_H, None, fog.at(Color::new(0.55, 0.55, 0.57, 1.0), center + vec3(0.0, 0.8, 0.0)));
            draw_cylinder(center, 0.34, 0.34, 0.12, None, fog.at(Color::new(0.4, 0.4, 0.42, 1.0), center));
        }
        'u' => {
            draw_cylinder(center, 0.03, 0.03, 1.6, None, fog.at(Color::new(0.8, 0.8, 0.78, 1.0), center));
            let col = if (x + y) % 2 == 0 { Color::new(0.85, 0.25, 0.25, 1.0) } else { Color::new(0.2, 0.45, 0.8, 1.0) };
            draw_cylinder(at(vec3(0.0, 1.45, 0.0)), 0.04, 0.95, 0.3, None, fog.at(col, center));
            draw_cube(at(vec3(0.5, 0.12, 0.35)), vec3(0.6, 0.04, 0.9), None, fog.at(Color::new(0.9, 0.85, 0.6, 1.0), center));
        }
        'e' => {
            let k = 0.32 + (h % 3) as f32 * 0.06;
            sphere(at(vec3(0.0, k * 0.5, 0.0)), k, None, fog.at(Color::new(0.38, 0.38, 0.4, 1.0), center));
            sphere(at(vec3(0.2, k * 0.35, 0.15)), k * 0.6, None, fog.at(Color::new(0.33, 0.33, 0.35, 1.0), center));
        }
        'j' => {
            let wave = 0.02 * (t * 1.1 + x as f32).sin();
            draw_plane(at(vec3(0.0, -0.1 + wave, 0.0)), vec2(0.5, 0.5), None, fog.at(Color::new(0.05, 0.14, 0.2, 1.0), center));
            if h % 3 == 0 { draw_cylinder(at(vec3(0.15, -0.06, 0.1)), 0.15, 0.15, 0.02, None, fog.at(Color::new(0.2, 0.5, 0.2, 1.0), center)); }
        }
        'i' => {
            // A server rack: black, humming, blinking.
            draw_cube(at(vec3(0.0, 0.85, 0.0)), vec3(0.9, 1.7, 0.85), None, fog.at(Color::new(0.06, 0.07, 0.08, 1.0), center));
            for k in 0..6 {
                let on = ((t * (2.0 + (h % 5) as f32) + k as f32 * 1.7).sin()) > 0.3;
                let col = if on { if (h + k) % 4 == 0 { Color::new(1.0, 0.3, 0.25, 1.0) } else { Color::new(0.3, 1.0, 0.45, 1.0) } } else { Color::new(0.1, 0.15, 0.12, 1.0) };
                for side in [0.43, -0.43] { draw_cube(at(vec3(-0.25 + (k % 3) as f32 * 0.25, 0.4 + (k / 3) as f32 * 0.6, side)), vec3(0.06, 0.04, 0.02), None, col); }
            }
        }
        'z' => {
            let col = Color::new(0.58, 0.43, 0.27, 1.0);
            draw_cube(at(vec3(0.0, 0.3, 0.0)), vec3(0.8, 0.6, 0.8), None, fog.at(col, center));
            draw_cube(at(vec3(0.0, 0.61, 0.0)), vec3(0.82, 0.02, 0.12), None, fog.at(Color::new(0.8, 0.72, 0.5, 1.0), center));
            if h % 2 == 0 { draw_cube(at(vec3(0.1, 0.8, 0.05)), vec3(0.5, 0.38, 0.5), None, fog.at(mul(col, 0.9), center)); }
        }
        'x' => {
            // Debris: bits of glass and ceiling.
            for k in 0..4u32 {
                let hh = h.wrapping_mul(k + 3);
                let off = vec3((hh % 70) as f32 / 100.0 - 0.35, 0.02, ((hh / 70) % 70) as f32 / 100.0 - 0.35);
                draw_cube(center + off, vec3(0.12, 0.03, 0.08), None, fog.at(Color::new(0.5, 0.52, 0.55, 1.0), center));
            }
        }
        _ => {}
    }
}

/// 7.3: Clawd, Claude Code's little mascot: a blocky terracotta pixel creature on four short legs, with two nub arms
/// and two tall dark eyes. Always square to the world (turning snaps to the nearest side, like a sprite would).
/// Made of pixels: no gloss, no bubble, and the infection slides right off.
pub(crate) fn clawd3d(base: Vec3, face: Vec2, t: f32, walking: bool, s: f32, shade: &dyn Fn(Color, Vec3) -> Color) {
    let f = if face.x.abs() > face.y.abs() { vec2(face.x.signum(), 0.0) } else { vec2(0.0, if face.y == 0.0 { 1.0 } else { face.y.signum() }) };
    let fwd = vec3(f.x, 0.0, f.y);
    let side = vec3(-f.y, 0.0, f.x);
    let up = vec3(0.0, 1.0, 0.0);
    let at = |x: f32, y: f32, z: f32| base + (side * x + up * y + fwd * z) * s;
    let size = |x: f32, y: f32, z: f32| (side.abs() * x + up * y + fwd.abs() * z) * s;
    let body = Color::new(0.85, 0.47, 0.34, 1.0);
    let dark = Color::new(0.7, 0.37, 0.26, 1.0);
    let hop = if walking { (t * 12.0).sin().abs() * 0.04 } else { 0.012 * (t * 2.0).sin() };
    for (i, (x, z)) in [(-0.17, -0.09), (0.17, -0.09), (-0.17, 0.09), (0.17, 0.09)].into_iter().enumerate() {
        let lift = if walking && (i % 2 == 0) == ((t * 12.0).sin() > 0.0) { 0.035 } else { 0.0 };
        let p = at(x, 0.07 + lift, z);
        draw_cube(p, size(0.07, 0.14, 0.07), None, shade(dark, p));
    }
    let c = at(0.0, 0.29 + hop, 0.0);
    draw_cube(c, size(0.5, 0.3, 0.34), None, shade(body, c));
    for x in [-0.3, 0.3] { let p = at(x, 0.3 + hop, 0.0); draw_cube(p, size(0.1, 0.09, 0.12), None, shade(body, p)); }
    let blink = (t * 0.37).fract() < 0.03;
    for x in [-0.1, 0.1] {
        let p = at(x, 0.33 + hop, 0.175);
        draw_cube(p, size(0.055, if blink { 0.015 } else { 0.11 }, 0.02), None, Color::new(0.08, 0.06, 0.05, 1.0));
    }
    draw_cylinder(base + vec3(0.0, 0.01, 0.0), 0.3 * s, 0.3 * s, 0.003, None, Color::new(0.0, 0.0, 0.0, 0.35));
}

/// 7.2: the Atrium's sky: a white sun with a soft halo, clouds (clusters of white spheres) that only drift a little,
/// and soap bubbles rising and wobbling. `sick` (your infection) greys it all out and pops the bubbles.
fn aero_sky(eye: Vec3, t: f32, sick: f32) {
    let sun = eye + vec3(-18.0, 22.0, -30.0);
    sphere(sun, 2.2, None, Color::new(1.0, 1.0, 0.95, 1.0 - sick * 0.5));
    for k in 1..4 { sphere(sun, 2.2 + k as f32 * 1.6, None, Color::new(1.0, 1.0, 0.9, 0.12 / k as f32)); }
    for i in 0..9u32 {
        let h = i.wrapping_mul(2654435761);
        let a = (h % 6283) as f32 / 1000.0 + (t * 0.004).sin() * 0.05;
        let c = eye + vec3(a.cos() * 34.0, 13.0 + (h % 7) as f32, a.sin() * 34.0);
        let white = Color::new(1.0 - sick * 0.3, 1.0 - sick * 0.2, 1.0 - sick * 0.35, 0.92);
        for j in 0..5u32 {
            let hh = h.wrapping_add(j.wrapping_mul(40503));
            let off = vec3((hh % 50) as f32 / 10.0 - 2.5, (hh / 50 % 12) as f32 / 10.0, (hh / 600 % 30) as f32 / 10.0 - 1.5);
            sphere(c + off, 1.4 + (hh % 9) as f32 / 10.0, None, white);
        }
    }
    aero_bubbles(eye, t, sick, 1.0);
}

/// Soap bubbles drifting up over a place (fewer, and duller, as the infection grows). `k` = how visible.
fn aero_bubbles(eye: Vec3, t: f32, sick: f32, k: f32) {
    let n = if sick > 0.6 { 6 } else { 26 };
    for i in 0..n {
        let f = i as f32;
        let h = ((f * 12.9898).sin() * 43758.547).fract().abs();
        let rise = ((t * (0.04 + h * 0.05) + h * 7.0) % 1.0) * 9.0;
        let p = vec3(1.0 + h * 28.0 + (t * 0.3 + f).sin() * 0.4, 0.3 + rise, 1.0 + ((f * 7.31).sin() * 0.5 + 0.5) * 16.0);
        if p.distance(eye) < 0.8 { continue; }
        let r = 0.12 + h * 0.22;
        sphere(p, r, None, Color::new(0.97, 0.99, 1.0, 0.13 * k));
        sphere(p + vec3(-r * 0.35, r * 0.4, 0.0), r * 0.22, None, Color::new(1.0, 1.0, 1.0, 0.7 * k));
        sphere(p + vec3(r * 0.3, -r * 0.3, r * 0.2), r * 0.12, None, Color::new(1.0, 0.6, 0.9, 0.35 * k));
    }
}

/// A bubble fountain: a chrome basin, a turquoise jet and a big glossy orb floating over it. Infected, it runs green.
fn aero_fountain(fog: &Fog, c: Vec3, t: f32, x: usize, y: usize, m: usize, sick: f32) {
    // The 2x2 one in the lagoon draws once, centred; the lone ones on the grass draw as they are.
    let (c, big) = if tile(m, x as i32 + 1, y as i32 + 1) == '@' && tile(m, x as i32 + 1, y as i32) == '@' { (c + vec3(0.5, 0.0, 0.5), 1.7) }
        else if tile(m, x as i32 - 1, y as i32) == '@' || tile(m, x as i32, y as i32 - 1) == '@' { return } else { (c, 1.0) };
    let chrome = Color::new(0.86, 0.9, 0.95, 1.0);
    draw_cylinder(c, 0.45 * big, 0.5 * big, 0.3, None, fog.at(chrome, c));
    let water = mix3(Color::new(0.3, 0.9, 1.0, 0.7), Color::new(0.3, 0.9, 0.3, 0.7), sick);
    draw_cylinder(c + vec3(0.0, 0.3, 0.0), 0.4 * big, 0.4 * big, 0.02, None, water);
    draw_cylinder(c + vec3(0.0, 0.3, 0.0), 0.05, 0.02, 0.9 * big, None, Color::new(water.r, water.g, water.b, 0.5));
    let orb = c + vec3(0.0, 1.45 * big + 0.08 * (t * 1.2 + x as f32).sin(), 0.0);
    sphere(orb, 0.32 * big, None, Color::new(0.55, 0.88, 1.0, 0.28));
    sphere(orb + vec3(-0.11, 0.13, 0.08) * big, 0.08 * big, None, Color::new(1.0, 1.0, 1.0, 0.85));
    sphere(orb + vec3(0.1, -0.12, 0.1) * big, 0.05 * big, None, Color::new(0.7, 1.0, 0.85, 0.5));
    for k in 0..6 {
        let f = (t * 0.6 + k as f32 * 0.17) % 1.0;
        let a = k as f32 * 1.05 + t * 0.4;
        sphere(c + vec3(a.cos() * 0.3 * big * f, 0.4 + f * 1.4 * big, a.sin() * 0.3 * big * f), 0.035, None, Color::new(1.0, 1.0, 1.0, 0.6 * (1.0 - f)));
    }
}

/// The gloss on one of the Atrium's five: highlights toward the sun, a clear bubble round the head. Infected: cracks.
pub(crate) fn aero_gloss(head: Vec3, chest: Vec3, grow: f32, cam: Vec3, cracked: bool, t: f32, k: usize) {
    let to = vec3(cam.x - head.x, 0.0, cam.z - head.z).normalize_or_zero();
    let side = vec3(-to.z, 0.0, to.x);
    let shine = |p: Vec3, r: f32, a: f32| sphere(p, r, None, Color::new(1.0, 1.0, 1.0, a));
    if !cracked {
        shine(head + to * 0.16 * grow + side * 0.08 + vec3(0.0, 0.1, 0.0), 0.06 * grow, 0.8);
        shine(head + to * 0.2 * grow - side * 0.05 + vec3(0.0, 0.14, 0.0), 0.025 * grow, 0.9);
        shine(chest + to * 0.2 * grow + side * 0.1 + vec3(0.0, 0.18, 0.0), 0.05 * grow, 0.5);
        sphere(head, 0.33 * grow, None, Color::new(0.7, 0.92, 1.0, 0.14 + 0.04 * (t * 1.5 + k as f32).sin()));
        shine(head + to * 0.24 * grow + side * 0.16 + vec3(0.0, 0.18, 0.0), 0.04 * grow, 0.6);
    } else {
        // Cracks: thin black shards across the face and chest, and a dull smear where the shine was.
        for j in 0..7 {
            let a = j as f32 * 0.9 + k as f32;
            let p = head + to * 0.2 * grow + side * (a.sin() * 0.13) + vec3(0.0, a.cos() * 0.12, 0.0);
            draw_cube(p, vec3(0.012, 0.09, 0.012) + side.abs() * 0.05 * ((j % 3) as f32), None, Color::new(0.02, 0.03, 0.02, 0.9));
        }
        for j in 0..5 {
            let a = j as f32 * 1.3 + k as f32;
            draw_cube(chest + to * 0.2 * grow + side * (a.sin() * 0.14) + vec3(0.0, a.cos() * 0.2, 0.0), vec3(0.012, 0.14, 0.012), None, Color::new(0.02, 0.03, 0.02, 0.9));
        }
        shine(head + to * 0.16 * grow + side * 0.08 + vec3(0.0, 0.1, 0.0), 0.06 * grow, 0.15);
    }
}

fn eyes(head: Vec3, r: f32, cam: Vec3, color: Color, size: f32) {
    let to = vec3(cam.x - head.x, 0.0, cam.z - head.z).normalize_or_zero();
    let side = vec3(-to.z, 0.0, to.x);
    for s in [-1.0, 1.0] {
        sphere(head + to * (r * 0.9) + side * (r * 0.38 * s) + vec3(0.0, r * 0.15, 0.0), size, None, color);
    }
}

/// A conversion tube: a tall glass cylinder on a steel base, full of glowing liquid with bubbles going up. Some
/// have someone floating in them (a dark, still shape), which is the point of the place.
fn tube(fog: &Fog, c: Vec3, t: f32, x: usize, y: usize, you_did_it: bool) {
    let steel = Color::new(0.35, 0.37, 0.4, 1.0);
    draw_cylinder(c, 0.46, 0.48, 0.18, None, fog.at(steel, c));
    draw_cylinder(c + vec3(0.0, WALL_H - 0.12, 0.0), 0.46, 0.46, 0.12, None, fog.at(steel, c));
    let h = (x * 31 + y * 17) as f32;
    let liquid = Color::new(0.25, 0.95, 0.75, 0.22 + 0.04 * (t * 1.2 + h).sin());
    draw_cylinder(c + vec3(0.0, 0.18, 0.0), 0.4, 0.4, (WALL_H - 0.3) * 0.92, None, liquid);
    // Someone inside: in one tube in three (and never the one you came out of... they're all empty for you after).
    if (x + y) % 3 == 0 && !you_did_it {
        let bob = 0.03 * (t * 0.6 + h).sin();
        let body = Color::new(0.12, 0.2, 0.2, 0.85);
        draw_cube(c + vec3(0.0, 0.75 + bob, 0.0), vec3(0.22, 0.6, 0.16), None, body);
        sphere(c + vec3(0.0, 1.2 + bob, 0.0), 0.12, None, body);
    }
    for k in 0..6 {
        let rise = ((t * (0.3 + k as f32 * 0.07) + h + k as f32 * 0.31) % 1.0) * (WALL_H - 0.4);
        let a = h + k as f32 * 1.7;
        sphere(c + vec3(a.cos() * 0.22, 0.25 + rise, a.sin() * 0.22), 0.025, None, Color::new(0.8, 1.0, 0.95, 0.5));
    }
    draw_cylinder(c + vec3(0.0, 0.18, 0.0), 0.43, 0.43, WALL_H - 0.3, None, Color::new(0.8, 1.0, 0.95, 0.07));
    // A light at the foot of each tube.
    draw_cylinder(c + vec3(0.0, 0.012, 0.0), 0.9, 0.9, 0.003, None, Color::new(0.3, 1.0, 0.8, 0.07));
}

/// The stove: a dark cooker with four burners; glowing, with a pan and steam, while something's frying.
fn stove(fog: &Fog, c: Vec3, t: f32, frying: bool) {
    draw_cube(c + vec3(0.0, 0.45, 0.0), vec3(0.96, 0.9, 0.96), None, fog.at(Color::new(0.22, 0.22, 0.24, 1.0), c));
    draw_cube(c + vec3(0.0, 0.91, 0.0), vec3(0.98, 0.03, 0.98), None, fog.at(Color::new(0.12, 0.12, 0.13, 1.0), c));
    for (dx, dz) in [(-0.22, -0.22), (0.22, -0.22), (-0.22, 0.22), (0.22, 0.22)] {
        let col = if frying && dx < 0.0 && dz < 0.0 { Color::new(1.0, 0.4 + 0.1 * (t * 9.0).sin(), 0.1, 1.0) } else { fog.at(Color::new(0.35, 0.35, 0.37, 1.0), c) };
        draw_cylinder(c + vec3(dx, 0.93, dz), 0.12, 0.12, 0.01, None, col);
    }
    if frying {
        let pan = c + vec3(-0.22, 0.95, -0.22);
        draw_cylinder(pan, 0.18, 0.16, 0.05, None, Color::new(0.15, 0.15, 0.16, 1.0));
        draw_cylinder(pan + vec3(0.0, 0.05, 0.0), 0.12, 0.12, 0.01, None, Color::new(0.95, 0.8, 0.4, 1.0));
        for k in 0..5 {
            let rise = ((t * 0.8 + k as f32 * 0.2) % 1.0) * 0.6;
            sphere(pan + vec3(((t + k as f32) * 2.0).sin() * 0.06, 0.1 + rise, ((t * 1.3 + k as f32) * 2.0).cos() * 0.06), 0.03 + rise * 0.04, None, Color::new(0.9, 0.9, 0.95, 0.35 * (1.0 - rise / 0.6)));
        }
    }
}

/// The Mac Studio (M5 Ultra) on its desk: a silver box, a display that glows, a keyboard.
fn mac_studio(fog: &Fog, c: Vec3, t: f32) {
    let wood = Color::new(0.3, 0.22, 0.16, 1.0);
    draw_cube(c + vec3(0.0, 0.37, 0.0), vec3(0.98, 0.74, 0.7), None, fog.at(wood, c));
    let silver = Color::new(0.78, 0.79, 0.82, 1.0);
    draw_cube(c + vec3(0.3, 0.82, 0.05), vec3(0.24, 0.12, 0.24), None, fog.at(silver, c));
    draw_cube(c + vec3(-0.08, 0.76, 0.12), vec3(0.04, 0.04, 0.04), None, fog.at(silver, c));
    draw_cube(c + vec3(-0.08, 0.95, 0.15), vec3(0.62, 0.36, 0.03), None, fog.at(Color::new(0.1, 0.1, 0.11, 1.0), c));
    // The screen: Ember's warm orange, breathing slowly.
    let glow = 0.75 + 0.25 * (t * 1.5).sin();
    draw_cube(c + vec3(-0.08, 0.95, 0.13), vec3(0.58, 0.32, 0.01), None, Color::new(0.85 * glow, 0.47 * glow, 0.32 * glow, 1.0));
    draw_cube(c + vec3(-0.08, 0.76, -0.12), vec3(0.4, 0.02, 0.14), None, fog.at(silver, c));
}

/// 5.0 air: dust drifting through your flashlight everywhere, rain outside, ash once the Claudes are gone.
fn atmosphere(g: &Game, fog: &Fog, eye: Vec3, inside: bool, t: f32) {
    let n = |v: f32| ((v * 12.9898).sin() * 43758.547).fract().abs();
    // Dust motes: they live in a box around you and wrap, so there are always some.
    for i in 0..70 {
        let f = i as f32;
        let p = vec3(
            (n(f) * 10.0 + (t * 0.07 + f).sin() * 0.3 + eye.x - 5.0).rem_euclid(10.0) + (eye.x / 10.0).floor() * 10.0,
            (n(f + 3.3) * 2.0 + t * 0.03 * (n(f + 1.1) - 0.5)).rem_euclid(2.0),
            (n(f + 7.7) * 10.0 + (t * 0.05 + f * 1.3).cos() * 0.3 + eye.z - 5.0).rem_euclid(10.0) + (eye.z / 10.0).floor() * 10.0,
        );
        let lit = fog.at(Color::new(1.0, 1.0, 1.0, 1.0), p);
        let bright = (lit.r + lit.g + lit.b) / 3.0;
        if bright < 0.35 { continue; }
        draw_cube(p, vec3(0.015, 0.015, 0.015), None, Color::new(fog.beam.r, fog.beam.g, fog.beam.b, 0.25 * bright));
    }
    // 7.2: it never rains in the Aero Atrium.
    if inside || super::aero::here(g.map) { return; }
    let (total, sick) = g.chars.iter().filter(|c| c.claude).fold((0, 0), |(t, s), c| (t + 1, s + c.infected as usize));
    let ash = g.infection && total > 0 && sick == total;
    // Rain (or ash, slow and red-grey): streaks falling around you.
    let count = if ash { 120 } else { 220 };
    for i in 0..count {
        let f = i as f32;
        let speed = if ash { 0.6 } else { 9.0 };
        let x = eye.x + n(f) * 16.0 - 8.0 + if ash { (t * 0.5 + f).sin() * 0.4 } else { 0.0 };
        let z = eye.z + n(f + 5.1) * 16.0 - 8.0;
        let y = 4.0 - (t * speed + n(f + 2.7) * 4.0).rem_euclid(4.0);
        let p = vec3(x, y, z);
        if ash {
            draw_cube(p, vec3(0.03, 0.03, 0.03), None, fog.at(Color::new(0.5, 0.35, 0.33, 0.8), p));
        } else {
            draw_cube(p, vec3(0.008, 0.35, 0.008), None, fog.at(Color::new(0.55, 0.6, 0.75, 0.35), p));
        }
    }
}

/// Every sphere in the game goes through here. Small ones (stars, sparks, specks) don't need macroquad's 16x16
/// sphere: hundreds of those made each frame thousands of hidden triangles and a new draw call (with its own
/// ~0.4 MB buffer that is never freed) every few spheres. Heads and anything bigger keep full detail.
pub fn sphere(center: Vec3, radius: f32, texture: Option<&Texture2D>, color: Color) {
    let (rings, slices) = if radius >= 0.15 { (16, 16) } else if radius >= 0.035 { (6, 8) } else { (3, 5) };
    // 8.1.1: the iPhone Simulator draws on the CPU: rounder than it looks, half the triangles.
    let (rings, slices) = if super::platform::simulator() { ((rings / 2).max(3), (slices / 2).max(4)) } else { (rings, slices) };
    draw_sphere_ex(center, radius, texture, color, DrawSphereParams { rings, slices, draw_mode: DrawMode::Triangles });
}
