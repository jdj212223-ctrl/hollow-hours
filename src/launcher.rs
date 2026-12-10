//! The launcher. 8.0 chapter 1: HollowOS. The launcher is a little computer now: a wallpaper, desktop icons, one
//! window at a time (drag it by its title bar), a taskbar with a start orb and a clock that always says 3:28 AM.
//!  - Hollow Hours.exe: play.  - What's new / Mods / Shaders / Account / Settings: the 7.1 tabs, now windows.
//!  - notes.txt and the Trash: someone else's files. Nobody remembers putting them there.
//! Keys: arrows pick an icon, Enter opens it, Tab / 1-5 open the windows, Esc closes a window (or quits), P plays.
//! Inside a window: Up/Down choose, Enter does it, Left/Right the shader slider.

use super::*;

pub const TABS: [&str; 5] = ["Play", "Mods", "Shaders", "Account", "Settings"];

#[derive(Default)]
pub struct State {
    pub tab: usize,
    pub sel: usize,
    pub t: f32,
    /// A message under the content (what just happened).
    pub msg: String,
    /// An action that needs Enter a second time (moving the data, resetting the cache).
    pub confirm: Option<String>,
    /// Opened Login or the full Settings from here: come back here, not to the title.
    pub back: bool,
    /// Drives and cache, looked up when their tab opens (not every frame).
    vols: Vec<platform::Volume>,
    cache: Vec<(String, std::path::PathBuf, u64)>,
    data_size: u64,
    mods: Vec<(String, serde_json::Value)>,
    shaders: Vec<String>,
    looked: Option<usize>,
    /// 8.0: the open window (0-4 the tabs, 5 notes.txt, 6 the Trash), where it is, and a drag in progress.
    pub win: Option<usize>,
    win_pos: Option<Vec2>,
    drag: Option<Vec2>,
    /// The highlighted desktop icon, the start menu, the last click (for double-clicks).
    icon_sel: usize,
    start_open: bool,
    last_click: (usize, f64),
    /// Esc closed a window this frame (so it doesn't also quit).
    esc_used: bool,
}

/// The desktop icons: (label, what opening it does). Opening: 0 = play, 1..=5 the tab windows 0..=4, 6 notes, 7 trash.
const ICONS: [&str; 8] = ["Hollow Hours.exe", "What's new", "Mods", "Shaders", "Account", "Settings", "notes.txt", "Trash"];
/// The window titles.
const WINS: [&str; 7] = ["What's new", "Mods", "Shaders", "Account", "Settings", "notes.txt - Notepad", "Trash"];
const WIN_W: f32 = 690.0;
const WIN_H: f32 = 540.0;
const BAR: f32 = 44.0;

/// Opens a window (one at a time), on the tab it shows.
fn open(l: &mut State, w: usize) {
    l.start_open = false;
    if l.win != Some(w) { l.win_pos = None; }
    l.win = Some(w);
    if w < 5 { set_tab(l, w); } else { l.msg.clear(); l.confirm = None; }
}

/// Opening a desktop icon. True = play.
fn open_icon(l: &mut State, i: usize) -> bool {
    match i { 0 => true, 1..=5 => { open(l, i - 1); false } 6 => { open(l, 5); false } _ => { open(l, 6); false } }
}

/// Esc: is it quitting (no window or menu was closed by it this frame)?
pub fn wants_quit(g: &Game) -> bool { pressed(KeyCode::Escape) && !g.launcher.esc_used }

/// The things counted as cache: downloaded copies the game can fetch again. Never saves, worlds, mods you made,
/// settings or your login.
pub fn cache_items() -> Vec<(String, std::path::PathBuf, u64)> {
    let d = platform::data_dir();
    let mut out = vec![];
    // Mods downloaded from servers (mods/<id>.json; your own are in mods/local and stay).
    let mods: Vec<std::path::PathBuf> = std::fs::read_dir(d.join("mods")).map(|rd| rd.filter_map(Result::ok).map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "json")).collect()).unwrap_or_default();
    let ms: u64 = mods.iter().map(|p| platform::size_of(p)).sum();
    out.push((format!("Downloaded server mods ({})", mods.len()), d.join("mods").join("*.json"), ms));
    out.push(("Downloaded update".into(), d.join("update"), platform::size_of(&d.join("update"))));
    out.push(("HH-Link Minecraft mod download".into(), d.join("HH-Link-NeoForge-1.21.1.jar"), platform::size_of(&d.join("HH-Link-NeoForge-1.21.1.jar"))));
    out.push(("Screenshots for Claude (bridge)".into(), d.join("bridge-shot.png"), platform::size_of(&d.join("bridge-shot.png"))));
    out
}

/// Deletes the cache. Returns how much was freed.
pub fn reset_cache() -> u64 {
    let mut freed = 0;
    for (_, p, size) in cache_items() {
        if p.file_name().is_some_and(|n| n == "*.json") {
            if let Some(dir) = p.parent() {
                for e in std::fs::read_dir(dir).into_iter().flatten().filter_map(Result::ok) {
                    let f = e.path();
                    if f.is_file() && f.extension().is_some_and(|x| x == "json") && std::fs::remove_file(&f).is_ok() { }
                }
            }
            freed += size;
        } else if p.is_dir() {
            if std::fs::remove_dir_all(&p).is_ok() { freed += size; }
        } else if p.is_file() && std::fs::remove_file(&p).is_ok() { freed += size; }
    }
    freed
}

fn refresh(l: &mut State) {
    match l.tab {
        1 => l.mods = local_mods_all(),
        2 => l.shaders = shaders::custom(),
        4 => {
            l.vols = platform::volumes();
            l.cache = cache_items();
            l.data_size = platform::size_of(&platform::data_dir());
        }
        _ => {}
    }
    l.looked = Some(l.tab);
}

fn set_tab(l: &mut State, t: usize) {
    if l.tab != t { l.tab = t; l.sel = 0; l.confirm = None; l.msg.clear(); }
    refresh(l);
}

/// Shader choices: "" (none), the built-ins, then yours as "file:NAME".
fn shader_choices(l: &State) -> Vec<String> {
    let mut v = vec![String::new()];
    v.extend(shaders::BUILTIN.iter().map(|(n, _, _)| n.to_string()));
    v.extend(l.shaders.iter().map(|f| format!("file:{f}")));
    v
}

/// How many things you can pick on this tab (for Up/Down).
fn items(g: &Game) -> usize {
    let l = &g.launcher;
    match l.tab {
        0 => 2,                                   // Play, skip-launcher switch
        1 => l.mods.len() + 2,                    // each mod, open folder, get more online
        2 => shader_choices(l).len() + 2,         // each shader, open folder, reload
        3 => if g.account.is_some() { 3 } else { 2 }, // log in/out (+ servers), website
        4 => l.vols.len() + 4,                    // each drive, reset cache, open folder, all settings, find Xcode
        _ => 1,
    }
}

/// What happens this frame: returns true when Play was chosen (go to the title).
pub fn update(g: &mut Game, dt: f32) -> bool {
    g.launcher.t += dt;
    g.launcher.esc_used = false;
    if booting(g.launcher.t) { return false; }
    if pressed(KeyCode::Escape) {
        if g.launcher.start_open { g.launcher.start_open = false; g.launcher.esc_used = true; }
        else if g.launcher.win.is_some() { g.launcher.win = None; g.launcher.esc_used = true; }
    }
    let shift = down(KeyCode::LeftShift) || down(KeyCode::RightShift);
    if pressed(KeyCode::Tab) {
        let cur = g.launcher.win.filter(|&w| w < 5).unwrap_or(if shift { 0 } else { TABS.len() - 1 });
        let t = (cur + if shift { TABS.len() - 1 } else { 1 }) % TABS.len();
        open(&mut g.launcher, t);
    }
    for (k, i) in [(KeyCode::Key1, 0), (KeyCode::Key2, 1), (KeyCode::Key3, 2), (KeyCode::Key4, 3), (KeyCode::Key5, 4)] {
        if pressed(k) { open(&mut g.launcher, i); }
    }
    if pressed(KeyCode::P) { return true; }
    match g.launcher.win {
        Some(w) if w < 5 => {
            if g.launcher.looked != Some(g.launcher.tab) { refresh(&mut g.launcher); }
            let n = items(g).max(1);
            if pressed(KeyCode::Down) { g.launcher.sel = (g.launcher.sel + 1) % n; g.launcher.confirm = None; }
            if pressed(KeyCode::Up) { g.launcher.sel = (g.launcher.sel + n - 1) % n; g.launcher.confirm = None; }
            g.launcher.sel = g.launcher.sel.min(n - 1);
            if g.launcher.tab == 2 {
                let step = if pressed(KeyCode::Right) { 0.1 } else if pressed(KeyCode::Left) { -0.1 } else { 0.0 };
                if step != 0.0 { settings::set(|s| s.shader_strength = (s.shader_strength + step).clamp(0.0, 1.0)); }
            }
            if pressed(KeyCode::Enter) || pressed(KeyCode::KpEnter) { return act(g, g.launcher.sel); }
        }
        Some(_) => {}
        None => {
            let n = ICONS.len();
            let l = &mut g.launcher;
            if pressed(KeyCode::Down) { l.icon_sel = (l.icon_sel + 1) % n; }
            if pressed(KeyCode::Up) { l.icon_sel = (l.icon_sel + n - 1) % n; }
            if pressed(KeyCode::Right) { l.icon_sel = (l.icon_sel + 5).min(n - 1); }
            if pressed(KeyCode::Left) { l.icon_sel = l.icon_sel.saturating_sub(5); }
            if pressed(KeyCode::Enter) || pressed(KeyCode::KpEnter) { let i = l.icon_sel; return open_icon(l, i); }
        }
    }
    false
}

/// The first second and a half: HollowOS starting up (skipped with reduce motion).
fn booting(t: f32) -> bool { t < 1.5 && !settings::FULL.reduce_motion }

/// Does the chosen thing on this tab. True = play.
fn act(g: &mut Game, i: usize) -> bool {
    g.launcher.sel = i;
    let tab = g.launcher.tab;
    match tab {
        0 => {
            if i == 0 { return true; }
            let on = !settings::with(|s| s.skip_launcher);
            settings::set(|s| s.skip_launcher = on);
            g.launcher.msg = if on { "Next time the game opens straight to the title. Esc on the title brings the launcher back.".into() } else { "The launcher opens first again.".into() };
        }
        1 => {
            let l = &mut g.launcher;
            if i < l.mods.len() {
                let f = l.mods[i].0.clone();
                let name = l.mods[i].1["name"].as_str().unwrap_or(&f).to_string();
                let mut now_on = false;
                settings::set(|s| {
                    if let Some(k) = s.mods_off.iter().position(|m| *m == f) { s.mods_off.remove(k); now_on = true; } else { s.mods_off.push(f.clone()); }
                });
                let on_count = l.mods.iter().filter(|(f, _)| !settings::with(|s| s.mods_off.contains(f))).count();
                l.msg = if now_on { format!("{name} is on.{}", if on_count > 8 { " (Only the first 8 that are on are used.)" } else { "" }) } else { format!("{name} is off.") };
            } else if i == l.mods.len() {
                let d = account_file().with_file_name("mods").join("local");
                let _ = std::fs::create_dir_all(&d);
                platform::open_folder(&d);
                l.msg = format!("Opened {}. Put a mod's folder or .hh file there, then come back to this tab.", d.display());
                l.looked = None;
            } else {
                platform::open_url(&format!("{}/mods", site()));
                l.msg = "Opened the mods page on the website.".into();
            }
        }
        2 => {
            let choices = shader_choices(&g.launcher);
            let l = &mut g.launcher;
            if i < choices.len() {
                let name = choices[i].clone();
                l.msg = match shaders::select(&name) {
                    Ok(()) => if name.is_empty() { "No shader: the game looks the way it was made.".into() } else { format!("{} on. Left/Right for how strong.", shaders::label(&name)) },
                    Err(e) => format!("{} didn't compile: {e}", shaders::label(&name)),
                };
            } else if i == choices.len() {
                let d = shaders::dir();
                platform::open_folder(&d);
                l.msg = format!("Opened {}. README.txt says how to write one.", d.display());
                l.looked = None;
            } else {
                l.shaders = shaders::custom();
                let cur = shaders::current();
                l.msg = match shaders::load(&cur) { Ok(()) => format!("Reloaded {}.", shaders::label(&cur)), Err(e) => format!("{} didn't compile: {e}", shaders::label(&cur)) };
            }
        }
        3 => {
            let logged = g.account.is_some();
            match (logged, i) {
                (true, 0) => {
                    g.account = None;
                    forget_account();
                    g.my_name = format!("Human-{}", rand::gen_range(10, 99));
                    g.launcher.msg = "Logged out.".into();
                    g.launcher.sel = 0;
                }
                (true, 1) => { serverlist::refresh(g); refresh_servers(g); g.launcher.back = true; g.screen = Screen::Servers; }
                (false, 0) => {
                    g.login_email.clear(); g.login_pw.clear(); g.login_field = 0; g.status.clear();
                    while get_char_pressed().is_some() {}
                    g.launcher.back = true;
                    g.screen = Screen::Login;
                }
                _ => { platform::open_url(&site()); g.launcher.msg = "Opened the Hollow Hours website.".into(); }
            }
        }
        4 => {
            let nv = g.launcher.vols.len();
            if i < nv {
                let v = g.launcher.vols[i].clone();
                let cur = platform::data_dir();
                if v.folder == cur { g.launcher.msg = format!("Everything's already on {}.", v.name); return false; }
                let key = format!("move:{}", v.folder.display());
                if g.launcher.confirm.as_deref() != Some(&key) {
                    g.launcher.confirm = Some(key);
                    g.launcher.msg = format!("Move {} (saves, worlds, mods, settings, login) to {}? Enter again to move.", platform::human_size(g.launcher.data_size), v.folder.display());
                    return false;
                }
                g.launcher.confirm = None;
                g.launcher.msg = match platform::move_data(&v.folder) {
                    Ok(n) => format!("Moved {n} files to {}. The game keeps everything there now.", v.name),
                    Err(e) => format!("Didn't move anything: {e}"),
                };
                refresh(&mut g.launcher);
            } else if i == nv {
                if g.launcher.confirm.as_deref() != Some("cache") {
                    let total: u64 = g.launcher.cache.iter().map(|c| c.2).sum();
                    g.launcher.confirm = Some("cache".into());
                    g.launcher.msg = format!("Delete {} of downloads (they come back when needed)? Saves stay. Enter again.", platform::human_size(total));
                    return false;
                }
                g.launcher.confirm = None;
                let freed = reset_cache();
                g.launcher.msg = format!("Cache reset: {} freed.", platform::human_size(freed));
                refresh(&mut g.launcher);
            } else if i == nv + 3 {
                g.launcher.msg = if cfg!(target_os = "macos") { crate::phones::pick_xcode(); "Show the game where Xcode is (any drive)...".into() }
                                 else { "Xcode only runs on a Mac.".into() };
            } else if i == nv + 1 {
                platform::open_folder(&platform::data_dir());
                g.launcher.msg = format!("Opened {}.", platform::data_dir().display());
            } else {
                g.launcher.back = true;
                settings::open(g, false);
            }
        }
        _ => {}
    }
    false
}

/// A button: returns true when clicked. `on` = it's the chosen one (keyboard).
fn button(label: &str, x: f32, y: f32, w: f32, h: f32, on: bool, big: bool) -> bool {
    let (over, click) = ui::hit(x, y, w, h);
    let warm = ui::warm();
    if big {
        // 7.2 Aero: a big glossy aqua-to-green candy button.
        let k = if on || over { 1.0 } else { 0.85 };
        let r = h / 2.0;
        ui::rrect(x + 2.0, y + 5.0, w, h, r, Color::new(0.0, 0.02, 0.06, 0.45));
        let top = Color::new(warm.r * k, warm.g * k, warm.b * k, 1.0);
        let bottom = Color::new(0.2 * k, 0.72 * k, 0.35 * k, 1.0);
        for i in 0..12 {
            let f = i as f32 / 12.0;
            let c = ui::mix(top, bottom, f);
            ui::rrect(x, y + h * f, w, h * (1.0 - f), r.min(h * (1.0 - f) / 2.0), c);
        }
        ui::gloss(x, y, w, h, r, 2.4);
        ui::rrect_lines(x, y, w, h, r, 1.0, Color::new(1.0, 1.0, 1.0, 0.6));
        if on { ui::brackets(x - 5.0, y - 5.0, w + 10.0, h + 10.0, r + 5.0, 2.0, ui::ink()); }
        let size = h * 0.5;
        let tw = measure_text(label, None, size as u16, 1.0).width;
        draw_text(label, x + (w - tw) / 2.0, y + h * 0.68, size, Color::new(0.05, 0.05, 0.06, 1.0));
    } else {
        let r = 10.0;
        ui::rrect(x, y, w, h, r, if on { Color::new(warm.r, warm.g, warm.b, 0.25) } else if over { Color::new(1.0, 1.0, 1.0, 0.08) } else { Color::new(0.0, 0.05, 0.12, 0.45) });
        ui::gloss(x, y, w, h, r, 1.0);
        ui::rrect_lines(x, y, w, h, r, 1.0, if on { warm } else { Color::new(1.0, 1.0, 1.0, 0.22) });
        ui::text(label, x + 14.0, y + h * 0.64, 18.0, if on { ui::ink() } else { ui::soft() });
    }
    click
}

/// Word-wraps to a width (in pixels at `size`).
fn wrap(s: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = vec![];
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if measure_text(&next, None, size as u16, 1.0).width > w && !cur.is_empty() { lines.push(std::mem::take(&mut cur)); cur = word.to_string(); } else { cur = next; }
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}

/// Draws HollowOS (and handles the mouse). Returns true when the game was started.
pub fn draw(g: &mut Game, view: &RenderTarget, cam: &Camera2D) -> bool {
    let _ = (view, cam);
    let t = g.launcher.t;
    let (x0, w0) = (-margin(), vw());
    let (ink, soft, dim, warm) = (ui::ink(), ui::soft(), ui::dim(), ui::warm());
    let al = |c: Color, k: f32| Color::new(c.r, c.g, c.b, c.a * k);
    if booting(t) { boot(t); return false; }
    wallpaper(t);
    let mut play = false;
    let (mx, my) = virtual_mouse();
    let click = is_mouse_button_pressed(MouseButton::Left);
    let now = get_time();

    // ---- Desktop icons (two columns) ----
    let mut on_icon = false;
    for (i, name) in ICONS.iter().enumerate() {
        let (ix, iy) = (x0 + 22.0 + platform::safe_left() + (i / 5) as f32 * 104.0, 18.0 + (i % 5) as f32 * 100.0);
        let (over, c) = ui::hit(ix, iy, 92.0, 92.0);
        let chosen = g.launcher.icon_sel == i && g.launcher.win.is_none();
        if chosen || over { ui::rrect(ix, iy, 92.0, 92.0, 8.0, al(warm, if chosen { 0.22 } else { 0.1 })); }
        if chosen { ui::rrect_lines(ix, iy, 92.0, 92.0, 8.0, 1.0, al(warm, 0.7)); }
        desk_icon(i, ix + 46.0, iy + 34.0, t);
        let tw = measure_text(name, None, 14, 1.0).width;
        draw_text(name, ix + 46.0 - tw / 2.0 + 1.0, iy + 82.0, 14.0, Color::new(0.0, 0.0, 0.0, 0.8));
        draw_text(name, ix + 46.0 - tw / 2.0, iy + 81.0, 14.0, WHITE);
        if c && g.launcher.win.is_none() || c && !in_window(g, mx, my) {
            on_icon = true;
            let (last, at) = g.launcher.last_click;
            g.launcher.icon_sel = i;
            g.launcher.start_open = false;
            if last == i && now - at < 0.45 { if open_icon(&mut g.launcher, i) { play = true; } g.launcher.last_click = (99, 0.0); }
            else { g.launcher.last_click = (i, now); }
        }
    }
    // The first time: a balloon by the game's icon.
    if g.launcher.win.is_none() && t < 14.0 {
        let (bx, by) = (x0 + 236.0, 34.0);
        ui::rrect(bx, by, 220.0, 46.0, 10.0, Color::new(0.97, 0.98, 1.0, 0.95));
        draw_triangle(vec2(bx, by + 16.0), vec2(bx, by + 30.0), vec2(bx - 10.0, by + 23.0), Color::new(0.97, 0.98, 1.0, 0.95));
        draw_text("Double-click to play", bx + 14.0, by + 20.0, 16.0, Color::new(0.1, 0.12, 0.16, 1.0));
        draw_text("(or press P)", bx + 14.0, by + 37.0, 13.0, Color::new(0.35, 0.38, 0.45, 1.0));
    }

    // ---- The window ----
    if let Some(w) = g.launcher.win {
        let pos = g.launcher.win_pos.unwrap_or(vec2(x0 + w0 / 2.0 - WIN_W / 2.0 + 90.0, (VH - BAR - WIN_H) / 2.0));
        // Dragging by the title bar.
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(off) = g.launcher.drag {
                let p = vec2(mx, my) - off;
                g.launcher.win_pos = Some(vec2(p.x.clamp(x0 - WIN_W + 120.0, x0 + w0 - 120.0), p.y.clamp(0.0, VH - BAR - 30.0)));
            } else if click && mx >= pos.x && mx <= pos.x + WIN_W - 40.0 && my >= pos.y && my <= pos.y + 30.0 {
                g.launcher.drag = Some(vec2(mx, my) - pos);
            }
        } else { g.launcher.drag = None; }
        let pos = g.launcher.win_pos.unwrap_or(pos);
        if frame(pos, WINS[w], w, t) { g.launcher.win = None; }
        else if w < 5 {
            if g.launcher.looked != Some(g.launcher.tab) { refresh(&mut g.launcher); }
            let (cx, top, cw) = (pos.x + 24.0, pos.y + 44.0, WIN_W - 48.0);
            if let Some(i) = content(g, w, cx, top, cw) { if act(g, i) { play = true; } }
            if !g.launcher.msg.is_empty() {
                let msg = g.launcher.msg.clone();
                let c = if g.launcher.confirm.is_some() { ui::accent() } else { warm };
                let lines = wrap(&msg, 15.0, cw - 30.0);
                let h = 12.0 + lines.len() as f32 * 19.0;
                let y = pos.y + WIN_H - 12.0 - h;
                ui::rrect(cx, y, cw, h, 8.0, Color::new(0.0, 0.0, 0.0, 0.7));
                draw_rectangle(cx, y + 4.0, 3.0, h - 8.0, c);
                for (k, l) in lines.iter().enumerate() { ui::text(l, cx + 14.0, y + 20.0 + k as f32 * 19.0, 15.0, c); }
            }
        } else if w == 5 {
            notes(pos);
        } else {
            trash(g, pos);
        }
    }

    // ---- Taskbar ----
    let ty = VH - BAR;
    for k in 0..8 {
        let f = k as f32 / 8.0;
        draw_rectangle(x0, ty + BAR * f, w0, BAR / 8.0 + 1.0, ui::mix(Color::new(0.08, 0.2, 0.32, 0.92), Color::new(0.02, 0.06, 0.12, 0.96), f));
    }
    ui::gloss(x0, ty, w0, BAR, 0.0, 1.4);
    draw_rectangle(x0, ty, w0, 1.0, Color::new(1.0, 1.0, 1.0, 0.35));
    // The start orb.
    let (ox, oy) = (x0 + 30.0, ty + BAR / 2.0);
    let over_orb = (vec2(mx, my) - vec2(ox, oy)).length() < 19.0;
    draw_circle(ox, oy, 19.0, Color::new(0.1, 0.45, 0.75, 1.0));
    draw_circle(ox, oy, 16.0, if over_orb || g.launcher.start_open { Color::new(0.35, 0.78, 1.0, 1.0) } else { Color::new(0.2, 0.62, 0.95, 1.0) });
    draw_ellipse(ox, oy - 7.0, 12.0, 6.0, 0.0, Color::new(1.0, 1.0, 1.0, 0.4));
    ghost_glyph(ox, oy + 2.0, 0.55, WHITE);
    if click && over_orb { g.launcher.start_open = !g.launcher.start_open; }
    // The open window's button.
    if let Some(w) = g.launcher.win {
        let (bx, bw) = (x0 + 62.0, 190.0);
        ui::rrect(bx, ty + 6.0, bw, BAR - 12.0, 6.0, al(warm, 0.25));
        ui::gloss(bx, ty + 6.0, bw, BAR - 12.0, 6.0, 1.2);
        ui::rrect_lines(bx, ty + 6.0, bw, BAR - 12.0, 6.0, 1.0, al(warm, 0.6));
        ui::text(WINS[w], bx + 12.0, ty + 28.0, 15.0, ink);
    }
    // The tray: who you are, the network, the clock (it is always 3:28).
    let rx = x0 + w0 - 14.0;
    let clock = "3:28 AM";
    let cw = measure_text(clock, None, 16, 1.0).width;
    ui::text(clock, rx - cw, ty + 28.0, 16.0, ink);
    let name = g.account.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| "offline".into());
    let nw = measure_text(&name, None, 14, 1.0).width;
    ui::text(&name, rx - cw - 26.0 - nw, ty + 27.0, 14.0, soft);
    for b in 0..4 {
        let h = 4.0 + b as f32 * 3.0;
        draw_rectangle(rx - cw - 50.0 - nw + b as f32 * 5.0, ty + 30.0 - h, 3.0, h, if g.account.is_some() { warm } else { dim });
    }
    // The start menu.
    if g.launcher.start_open {
        let (sx, sw, sh) = (x0 + 8.0, 250.0, 330.0);
        let sy = ty - sh - 4.0;
        ui::rrect(sx + 3.0, sy + 5.0, sw, sh, 10.0, Color::new(0.0, 0.0, 0.0, 0.4));
        ui::rrect(sx, sy, sw, sh, 10.0, Color::new(0.05, 0.13, 0.22, 0.97));
        ui::gloss(sx, sy, sw, sh, 10.0, 1.0);
        ui::rrect_lines(sx, sy, sw, sh, 10.0, 1.0, al(ink, 0.3));
        ui::text("HollowOS", sx + 16.0, sy + 30.0, 22.0, ink);
        ui::text(&format!("Hollow Hours {}", env!("CARGO_PKG_VERSION")), sx + 16.0, sy + 48.0, 12.0, dim);
        let entries: [(&str, usize); 8] = [("Hollow Hours", 0), ("What's new", 1), ("Mods", 2), ("Shaders", 3), ("Account", 4), ("Settings", 5), ("notes.txt", 6), ("Shut down", 99)];
        for (k, (label, what)) in entries.iter().enumerate() {
            let ey = sy + 62.0 + k as f32 * 32.0;
            let (over, c) = ui::hit(sx + 8.0, ey, sw - 16.0, 28.0);
            if over { ui::rrect(sx + 8.0, ey, sw - 16.0, 28.0, 6.0, al(warm, 0.25)); }
            ui::text(label, sx + 20.0, ey + 20.0, 16.0, if *what == 99 { ui::tint(ui::BAD) } else { ink });
            if c {
                if *what == 99 { g.launcher.start_open = false; g.launcher.esc_used = false; QUIT.with(|q| q.set(true)); }
                else if open_icon(&mut g.launcher, *what) { play = true; }
            }
        }
    } else if click && !on_icon && my < ty && !in_window(g, mx, my) {
        g.launcher.start_open = false;
    }
    if !g.status.is_empty() && g.launcher.msg.is_empty() { ui::status(&g.status); }
    play
}

thread_local! { static QUIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// "Shut down" in the start menu.
pub fn shut_down() -> bool { QUIT.with(|q| q.replace(false)) }

fn in_window(g: &Game, mx: f32, my: f32) -> bool {
    let Some(_) = g.launcher.win else { return false };
    let pos = g.launcher.win_pos.unwrap_or(vec2(-margin() + vw() / 2.0 - WIN_W / 2.0 + 90.0, (VH - BAR - WIN_H) / 2.0));
    mx >= pos.x && mx <= pos.x + WIN_W && my >= pos.y && my <= pos.y + WIN_H
}

/// HollowOS starting: black, the ghost, a row of dots. Then the desktop.
fn boot(t: f32) {
    let (x0, w0) = (-margin(), vw());
    draw_rectangle(x0, 0.0, w0, VH, BLACK);
    let k = (t / 0.4).min(1.0);
    ghost_glyph(VW / 2.0, VH / 2.0 - 30.0, 2.2, Color::new(0.85, 0.95, 1.0, k));
    let title = "HollowOS";
    let tw = measure_text(title, None, 30, 1.0).width;
    draw_text(title, VW / 2.0 - tw / 2.0, VH / 2.0 + 50.0, 30.0, Color::new(1.0, 1.0, 1.0, k));
    for d in 0..5 {
        let lit = ((t * 5.0) as i32 - d) % 5 == 0;
        draw_circle(VW / 2.0 - 40.0 + d as f32 * 20.0, VH / 2.0 + 84.0, 4.0, if lit { Color::new(0.4, 0.85, 1.0, 1.0) } else { Color::new(0.2, 0.25, 0.3, 1.0) });
    }
    draw_text("starting...", VW / 2.0 - 34.0, VH - 40.0, 14.0, Color::new(0.5, 0.55, 0.6, k));
}

/// The wallpaper: the Aero sky and hill, a pale moon, and the family standing on the hill, very far away, very still.
/// Every so often one of them is a little closer than before.
fn wallpaper(t: f32) {
    ui::aurora();
    ui::night(t);
}

/// The game's ghost, as an icon.
fn ghost_glyph(x: f32, y: f32, s: f32, c: Color) {
    draw_circle(x, y - 6.0 * s, 12.0 * s, c);
    draw_rectangle(x - 12.0 * s, y - 6.0 * s, 24.0 * s, 16.0 * s, c);
    for k in 0..3 { draw_circle(x - 8.0 * s + k as f32 * 8.0 * s, y + 10.0 * s, 4.0 * s, c); }
    let e = Color::new(0.05, 0.08, 0.12, c.a);
    draw_ellipse(x - 4.5 * s, y - 7.0 * s, 2.2 * s, 3.4 * s, 0.0, e);
    draw_ellipse(x + 4.5 * s, y - 7.0 * s, 2.2 * s, 3.4 * s, 0.0, e);
}

/// One desktop icon's picture (a glossy tile with a glyph).
fn desk_icon(i: usize, x: f32, y: f32, t: f32) {
    let tile = [Color::new(0.12, 0.5, 0.85, 1.0), Color::new(0.2, 0.62, 0.5, 1.0), Color::new(0.85, 0.65, 0.2, 1.0), Color::new(0.55, 0.35, 0.85, 1.0),
                Color::new(0.25, 0.55, 0.75, 1.0), Color::new(0.45, 0.5, 0.58, 1.0), Color::new(0.92, 0.93, 0.95, 1.0), Color::new(0.6, 0.65, 0.7, 1.0)][i];
    let (w, h) = (48.0, 48.0);
    ui::rrect(x - w / 2.0 + 2.0, y - h / 2.0 + 3.0, w, h, 10.0, Color::new(0.0, 0.0, 0.0, 0.35));
    ui::rrect(x - w / 2.0, y - h / 2.0, w, h, 10.0, tile);
    ui::gloss(x - w / 2.0, y - h / 2.0, w, h, 10.0, 2.0);
    let ink = WHITE;
    match i {
        0 => ghost_glyph(x, y + 2.0, 0.85, ink),
        1 => { for k in 0..3 { draw_rectangle(x - 13.0, y - 10.0 + k as f32 * 8.0, 26.0, 3.0, ink); } draw_circle(x + 13.0, y - 15.0, 5.0, Color::new(1.0, 0.35, 0.3, 1.0)); }
        2 => { draw_rectangle(x - 15.0, y - 8.0, 30.0, 20.0, ink); draw_rectangle(x - 15.0, y - 12.0, 12.0, 5.0, ink); }
        3 => { draw_circle_lines(x, y, 13.0, 2.5, ink); draw_circle(x, y, 5.0, ink); }
        4 => { draw_circle(x, y - 6.0, 7.0, ink); draw_rectangle(x - 12.0, y + 4.0, 24.0, 10.0, ink); }
        5 => { draw_circle_lines(x, y, 10.0, 4.0, ink); for k in 0..8 { let a = k as f32 * 0.785 + t * 0.2; draw_circle(x + a.cos() * 14.0, y + a.sin() * 14.0, 3.0, ink); } }
        6 => { draw_rectangle(x - 12.0, y - 16.0, 24.0, 32.0, Color::new(1.0, 1.0, 1.0, 1.0)); for k in 0..5 { draw_rectangle(x - 8.0, y - 10.0 + k as f32 * 5.5, 16.0, 1.5, Color::new(0.4, 0.45, 0.55, 1.0)); } }
        _ => { draw_rectangle(x - 11.0, y - 10.0, 22.0, 26.0, Color::new(0.9, 0.93, 0.96, 1.0)); draw_rectangle(x - 14.0, y - 14.0, 28.0, 4.0, Color::new(0.9, 0.93, 0.96, 1.0)); for k in 0..3 { draw_rectangle(x - 6.0 + k as f32 * 5.0, y - 6.0, 2.0, 18.0, Color::new(0.45, 0.5, 0.55, 1.0)); } }
    }
}

/// A window's frame: shadow, a glass title bar with the icon and title, a red close button, the body.
/// True when the close button was clicked.
fn frame(pos: Vec2, title: &str, w: usize, t: f32) -> bool {
    let (x, y) = (pos.x, pos.y);
    ui::rrect(x + 4.0, y + 8.0, WIN_W, WIN_H, 10.0, Color::new(0.0, 0.0, 0.0, 0.45));
    ui::rrect(x, y, WIN_W, WIN_H, 10.0, Color::new(0.16, 0.42, 0.62, 0.92));
    ui::gloss(x, y, WIN_W, 60.0, 10.0, 1.6);
    ui::rrect(x + 8.0, y + 32.0, WIN_W - 16.0, WIN_H - 40.0, 6.0, Color::new(0.03, 0.07, 0.12, 0.97));
    ui::rrect_lines(x, y, WIN_W, WIN_H, 10.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.45));
    desk_icon_small(w, x + 22.0, y + 16.0);
    ui::text(title, x + 38.0, y + 22.0, 16.0, WHITE);
    let (bx, by) = (x + WIN_W - 46.0, y + 4.0);
    let (over, c) = ui::hit(bx, by, 38.0, 20.0);
    ui::rrect(bx, by, 38.0, 20.0, 5.0, if over { Color::new(0.95, 0.3, 0.25, 1.0) } else { Color::new(0.78, 0.22, 0.18, 1.0) });
    ui::gloss(bx, by, 38.0, 20.0, 5.0, 1.5);
    draw_line(bx + 14.0, by + 5.0, bx + 24.0, by + 15.0, 2.0, WHITE);
    draw_line(bx + 24.0, by + 5.0, bx + 14.0, by + 15.0, 2.0, WHITE);
    let _ = t;
    c
}

fn desk_icon_small(w: usize, x: f32, y: f32) {
    let i = match w { 0 => 1, 1 => 2, 2 => 3, 3 => 4, 4 => 5, 5 => 6, _ => 7 };
    let c = [Color::new(0.12, 0.5, 0.85, 1.0), Color::new(0.2, 0.62, 0.5, 1.0), Color::new(0.85, 0.65, 0.2, 1.0), Color::new(0.55, 0.35, 0.85, 1.0),
             Color::new(0.25, 0.55, 0.75, 1.0), Color::new(0.45, 0.5, 0.58, 1.0), Color::new(0.92, 0.93, 0.95, 1.0), Color::new(0.6, 0.65, 0.7, 1.0)][i];
    ui::rrect(x - 8.0, y - 8.0, 16.0, 16.0, 4.0, c);
}

/// notes.txt. Nobody wrote it. It's there anyway.
fn notes(pos: Vec2) {
    let lines = [
        "chapter 1.",
        "",
        "the launcher is a computer now.",
        "a computer has files.",
        "files can be left for you.",
        "",
        "i didn't make the trash.",
        "something keeps putting things in it.",
        "",
        "the clock in the corner hasn't moved.",
        "it's always 3:28 here. you get used to it.",
        "",
        "if one of them on the hill looks closer,",
        "don't look at that one for too long.",
        "",
        "                                          - ",
    ];
    for (k, l) in lines.iter().enumerate() {
        draw_text(l, pos.x + 28.0, pos.y + 66.0 + k as f32 * 26.0, 18.0, Color::new(0.85, 0.9, 0.95, 0.95));
    }
    let blink = (get_time() * 2.0) as i32 % 2 == 0;
    if blink { draw_rectangle(pos.x + 28.0 + measure_text(lines[15], None, 18, 1.0).width + 2.0, pos.y + 52.0 + 15.0 * 26.0, 9.0, 18.0, Color::new(0.85, 0.9, 0.95, 0.9)); }
}

/// The Trash: things that were thrown away. Some of them weren't yours.
fn trash(g: &mut Game, pos: Vec2) {
    let items: [(&str, &str, &str); 6] = [
        (".DS_Store", "10 KB", "the most useless file. it came back once. it won't again."),
        ("PLAN-4.0.md", "4 KB", "useless .md"),
        ("ember_backup.mem", "2.1 MB", "It's still warm."),
        ("the_last_human.sav", "?", "Not yet."),
        ("you.png", "0 KB", "There's nothing in it. Yet it took a while to delete."),
        ("README (old).md", "38 KB", "It used to say something else."),
    ];
    let (x, y) = (pos.x + 24.0, pos.y + 48.0);
    ui::text("NAME", x + 10.0, y + 10.0, 12.0, ui::dim());
    ui::text("SIZE", x + 380.0, y + 10.0, 12.0, ui::dim());
    for (k, (name, size, what)) in items.iter().enumerate() {
        let ry = y + 22.0 + k as f32 * 40.0;
        let (over, c) = ui::hit(x, ry, WIN_W - 48.0, 34.0);
        if over { ui::rrect(x, ry, WIN_W - 48.0, 34.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.06)); }
        draw_rectangle(x + 10.0, ry + 8.0, 14.0, 18.0, Color::new(0.85, 0.88, 0.92, 1.0));
        ui::text(name, x + 34.0, ry + 23.0, 17.0, ui::ink());
        ui::text(size, x + 380.0, ry + 23.0, 15.0, ui::soft());
        if c { g.launcher.msg = format!("{name}: {what}"); }
    }
    if !g.launcher.msg.is_empty() {
        let msg = g.launcher.msg.clone();
        ui::rrect(x, pos.y + WIN_H - 56.0, WIN_W - 48.0, 36.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.7));
        ui::text(&msg, x + 14.0, pos.y + WIN_H - 32.0, 15.0, ui::warm());
    }
    ui::text("Empty the Trash", x, pos.y + WIN_H - 70.0, 14.0, ui::dim());
    let (_, c) = ui::hit(x, pos.y + WIN_H - 86.0, 140.0, 22.0);
    if c { g.launcher.msg = "The Trash can't be emptied. It's not yours.".into(); }
}

/// A window's contents (the 7.1 tabs, unchanged inside): returns what was clicked.
fn content(g: &mut Game, tab: usize, cx: f32, top: f32, cw: f32) -> Option<usize> {
    let (ink, soft, dim, warm) = (ui::ink(), ui::soft(), ui::dim(), ui::warm());
    let al = |c: Color, k: f32| Color::new(c.r, c.g, c.b, c.a * k);
    let sel = g.launcher.sel;
    let mut clicked: Option<usize> = None;
    match tab {
        0 => {
            // Hero: the button, then the facts it starts with.
            ui::panel(cx, top, cw, 150.0);
            ui::text("THE HOUSE IS AWAKE", cx + 28.0, top + 42.0, 15.0, warm);
            ui::text("Everyone's home. The lights are on.", cx + 28.0, top + 74.0, 26.0, ink);
            if button("PLAY", cx + 28.0, top + 92.0, 200.0, 44.0, sel == 0, true) { clicked = Some(0); }
            let mods_on = local_mods().len();
            let facts = [
                ("SHADER", shaders::label(&shaders::current())),
                ("MODS", format!("{mods_on} on")),
                ("ACCOUNT", g.account.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| "offline".into())),
                ("DATA", if platform::data_dir() == platform::default_data_dir() { "main drive".into() } else { "moved".to_string() }),
            ];
            let fx = cx + 260.0;
            let fw = ((cx + cw - 24.0 - fx) / 2.0).max(80.0);
            for (k, (label, v)) in facts.iter().enumerate() {
                let (x, y) = (fx + (k % 2) as f32 * fw, top + 100.0 + (k / 2) as f32 * 26.0);
                ui::text(label, x, y, 12.0, dim);
                ui::text(v, x + 70.0, y, 16.0, ink);
            }
            // What's new.
            let ny = top + 176.0;
            ui::text("WHAT'S NEW", cx, ny, 14.0, warm);
            draw_rectangle(cx, ny + 8.0, cw, 1.0, al(ink, 0.12));
            let mut y = ny + 34.0;
            for line in rewrite::NOTES.iter().skip(2).take_while(|l| !l.is_empty()) {
                let (mark, rest) = line.split_at(1);
                ui::text(mark, cx, y, 18.0, if mark == "+" { warm } else { dim });
                ui::text(rest.trim(), cx + 22.0, y, 17.0, soft);
                y += 26.0;
            }
            let skip = settings::with(|s| s.skip_launcher);
            let sy = y + 18.0;
            let (_, c) = ui::hit(cx, sy - 22.0, cw, 30.0);
            if c { clicked = Some(1); }
            if sel == 1 { ui::row(cx - 8.0, sy - 24.0, cw + 16.0, 34.0, true); }
            ui::text("Skip the launcher next time", cx, sy, 18.0, if sel == 1 { ink } else { soft });
            ui::switch(skip, cx + cw - 110.0, sy);
        }
        1 => {
            let mods = g.launcher.mods.clone();
            let off = settings::with(|s| s.mods_off.clone());
            let mut y = top;
            if mods.is_empty() {
                ui::panel(cx, y, cw, 96.0);
                ui::text("No mods yet.", cx + 24.0, y + 38.0, 24.0, ink);
                ui::text("Make one on the website, or drop a mod folder or .hh file in the folder.", cx + 24.0, y + 66.0, 15.0, soft);
                y += 120.0;
            }
            let shown = mods.len().min(6);
            let first = sel.saturating_sub(shown.saturating_sub(1)).min(mods.len().saturating_sub(shown));
            for (i, (file, m)) in mods.iter().enumerate().skip(first).take(shown) {
                let on = !off.contains(file);
                let h = 58.0;
                let (_, c) = ui::hit(cx, y, cw, h);
                if c { clicked = Some(i); }
                ui::row(cx, y, cw, h, sel == i);
                let name = m["name"].as_str().unwrap_or(file);
                ui::text(name, cx + 22.0, y + 25.0, 20.0, if on { ink } else { dim });
                let mut meta = format!("{}  ·  {}", m["version"].as_str().map(|v| format!("v{v}")).unwrap_or_else(|| "mod".into()), file);
                if m["script"].is_string() { meta.push_str("  ·  Python script"); }
                ui::text(&meta, cx + 22.0 + measure_text(name, None, 20, 1.0).width + 14.0, y + 24.0, 13.0, dim);
                let about = m["about"].as_str().unwrap_or("");
                let about = wrap(about, 14.0, cw - 200.0).into_iter().next().unwrap_or_default();
                ui::text(&about, cx + 22.0, y + 46.0, 14.0, soft);
                ui::switch(on, cx + cw - 130.0, y + 36.0);
                y += h + 6.0;
            }
            if mods.len() > shown { ui::text(&format!("{} more: Up/Down to scroll", mods.len() - shown), cx + 22.0, y + 6.0, 13.0, dim); y += 14.0; }
            let by = y + 18.0;
            if button("Open the mods folder", cx, by, 250.0, 40.0, sel == mods.len(), false) { clicked = Some(mods.len()); }
            if button("Get mods on the website", cx + 266.0, by, 270.0, 40.0, sel == mods.len() + 1, false) { clicked = Some(mods.len() + 1); }
            if mods.iter().filter(|(f, _)| !off.contains(f)).count() > 8 { ui::text("More than 8 on: only the first 8 are used.", cx + 560.0, by + 26.0, 14.0, ui::accent()); }
        }
        2 => {
            let choices = shader_choices(&g.launcher);
            let cur = shaders::current();
            // Left: the list. Right: what the chosen one does, the slider, the error if any.
            let lw = (cw * 0.48).min(360.0);
            let shown = choices.len().min(9);
            let first = sel.min(choices.len().saturating_sub(1)).saturating_sub(shown.saturating_sub(1)).min(choices.len().saturating_sub(shown));
            let mut y = top;
            for (i, name) in choices.iter().enumerate().skip(first).take(shown) {
                let h = 34.0;
                let (_, c) = ui::hit(cx, y, lw, h);
                if c { clicked = Some(i); }
                ui::row(cx, y, lw, h, sel == i);
                let active = *name == cur;
                if active { draw_circle(cx + 16.0, y + h / 2.0, 4.0, ui::tint(ui::GOOD)); }
                ui::text(&shaders::label(name), cx + 30.0, y + 23.0, 18.0, if active || sel == i { ink } else { soft });
                if name.starts_with("file:") { ui::text("yours", cx + lw - 70.0, y + 22.0, 12.0, dim); }
                y += h + 4.0;
            }
            let by = y + 10.0;
            if button("Open the shaders folder", cx, by, lw, 36.0, sel == choices.len(), false) { clicked = Some(choices.len()); }
            if button("Reload (after editing yours)", cx, by + 44.0, lw, 36.0, sel == choices.len() + 1, false) { clicked = Some(choices.len() + 1); }
            let rx = cx + lw + 32.0;
            let rw = cx + cw - rx;
            ui::panel(rx, top, rw, 250.0);
            let focus = choices.get(sel).cloned().unwrap_or_else(|| cur.clone());
            ui::text(&shaders::label(&focus), rx + 22.0, top + 44.0, 30.0, ink);
            let about = if focus.is_empty() { "The game the way it was made.".to_string() }
                else if let Some(f) = focus.strip_prefix("file:") { format!("Your shader: {f}, in the shaders folder.") }
                else { shaders::BUILTIN.iter().find(|(n, _, _)| **n == *focus).map(|(_, d, _)| d.to_string()).unwrap_or_default() };
            let mut ty = top + 76.0;
            for line in wrap(&about, 17.0, rw - 44.0) { ui::text(&line, rx + 22.0, ty, 17.0, soft); ty += 24.0; }
            ui::text(if focus == cur { "ON NOW" } else { "ENTER TO TRY IT" }, rx + 22.0, top + 150.0, 13.0, if focus == cur { ui::tint(ui::GOOD) } else { warm });
            ui::text("STRENGTH", rx + 22.0, top + 190.0, 13.0, dim);
            let strength = settings::with(|s| s.shader_strength);
            let sw = (rw - 120.0).max(80.0);
            ui::slider(strength, rx + 22.0, top + 222.0, sw);
            let (_, c) = ui::hit(rx + 22.0, top + 200.0, sw, 30.0);
            if c || (ui::hit(rx + 22.0, top + 200.0, sw, 30.0).0 && is_mouse_button_down(MouseButton::Left)) {
                let v = ((virtual_mouse().0 - rx - 22.0) / sw).clamp(0.0, 1.0);
                settings::set(|s| s.shader_strength = (v * 20.0).round() / 20.0);
            }
            let err = shaders::error();
            if !err.is_empty() {
                let mut ey = top + 280.0;
                ui::text("DIDN'T COMPILE", rx, ey, 13.0, ui::tint(ui::BAD));
                for line in wrap(&err, 14.0, rw).into_iter().take(4) { ey += 20.0; ui::text(&line, rx, ey, 14.0, soft); }
            }
        }
        3 => {
            ui::panel(cx, top, cw, 190.0);
            match g.account.as_ref() {
                Some(a) => {
                    let n = a.name.clone();
                    draw_rectangle(cx + 28.0, top + 30.0, 84.0, 84.0, warm);
                    let ini = n.chars().next().unwrap_or('?').to_ascii_uppercase().to_string();
                    let iw = measure_text(&ini, None, 56, 1.0).width;
                    ui::text(&ini, cx + 70.0 - iw / 2.0, top + 92.0, 56.0, Color::new(0.05, 0.05, 0.06, 1.0));
                    ui::text(&n, cx + 136.0, top + 64.0, 34.0, ink);
                    ui::text("Logged in to the Hollow Hours website", cx + 136.0, top + 92.0, 16.0, soft);
                    ui::text(&format!("In rooms you're {}", g.my_name), cx + 136.0, top + 114.0, 14.0, dim);
                    if button("Log out", cx + 28.0, top + 136.0, 160.0, 38.0, sel == 0, false) { clicked = Some(0); }
                    if button("Servers", cx + 200.0, top + 136.0, 160.0, 38.0, sel == 1, false) { clicked = Some(1); }
                    if button("The website", cx + 372.0, top + 136.0, 180.0, 38.0, sel == 2, false) { clicked = Some(2); }
                }
                None => {
                    draw_rectangle_lines(cx + 28.0, top + 30.0, 84.0, 84.0, 1.5, al(ink, 0.3));
                    ui::text("?", cx + 58.0, top + 92.0, 56.0, dim);
                    ui::text("Not logged in", cx + 136.0, top + 64.0, 34.0, ink);
                    ui::text("Everything offline works. Online rooms, servers and sharing mods need an account.", cx + 136.0, top + 92.0, 15.0, soft);
                    if button("Log in", cx + 28.0, top + 136.0, 160.0, 38.0, sel == 0, false) { clicked = Some(0); }
                    if button("Make an account (website)", cx + 200.0, top + 136.0, 290.0, 38.0, sel == 1, false) { clicked = Some(1); }
                }
            }
            ui::text("Your password is never kept: only a login token, in a file only you can read.", cx, top + 224.0, 14.0, dim);
        }
        _ => {
            let cur = platform::data_dir();
            let nv = g.launcher.vols.len();
            ui::text("DATA LOCATION", cx, top + 6.0, 14.0, warm);
            ui::text(&format!("{}  ·  {}", cur.display(), platform::human_size(g.launcher.data_size)), cx + 150.0, top + 6.0, 14.0, soft);
            if platform::location_missing() { ui::text("The drive the data was moved to isn't plugged in: using the main drive until it's back.", cx, top + 26.0, 14.0, ui::accent()); }
            let mut y = top + 34.0;
            let shown = nv.min(4);
            let first = sel.min(nv.saturating_sub(1)).saturating_sub(shown.saturating_sub(1)).min(nv.saturating_sub(shown));
            for (i, v) in g.launcher.vols.iter().enumerate().skip(first).take(shown) {
                let h = 44.0;
                let (_, c) = ui::hit(cx, y, cw, h);
                if c { clicked = Some(i); }
                ui::row(cx, y, cw, h, sel == i);
                let here = v.folder == cur;
                // a drive glyph
                draw_rectangle_lines(cx + 16.0, y + 14.0, 22.0, 16.0, 1.5, if here { warm } else { soft });
                draw_rectangle(cx + 31.0, y + 24.0, 3.0, 3.0, if here { ui::tint(ui::GOOD) } else { dim });
                ui::text(&v.name, cx + 50.0, y + 21.0, 18.0, ink);
                ui::text(&if v.main { "internal".to_string() } else { "external".to_string() }, cx + 50.0 + measure_text(&v.name, None, 18, 1.0).width + 10.0, y + 20.0, 12.0, dim);
                ui::text(&v.folder.display().to_string(), cx + 50.0, y + 38.0, 13.0, dim);
                if here { ui::text("IN USE", cx + cw - 96.0, y + 27.0, 13.0, ui::tint(ui::GOOD)); }
                y += h + 4.0;
            }
            if nv == 1 { ui::text("No external drives found. Plug one in and open this tab again.", cx + 16.0, y + 16.0, 14.0, dim); y += 24.0; }
            let cy = y + 22.0;
            ui::text("CACHE", cx, cy, 14.0, warm);
            let total: u64 = g.launcher.cache.iter().map(|c| c.2).sum();
            ui::text(&format!("{} of downloads the game can get again", platform::human_size(total)), cx + 70.0, cy, 14.0, soft);
            let mut ly = cy + 22.0;
            for (name, _, size) in g.launcher.cache.iter() {
                ui::text(name, cx + 16.0, ly, 14.0, dim);
                ui::text(&platform::human_size(*size), cx + 330.0, ly, 14.0, soft);
                ly += 19.0;
            }
            let by = ly + 10.0;
            if button("Reset cache", cx, by, 170.0, 38.0, sel == nv, false) { clicked = Some(nv); }
            if button("Open the data folder", cx + 182.0, by, 220.0, 38.0, sel == nv + 1, false) { clicked = Some(nv + 1); }
            if button("All game settings", cx + 414.0, by, 200.0, 38.0, sel == nv + 2, false) { clicked = Some(nv + 2); }
            // 8.0 (chapter 7.1): where Xcode is (for the iPhone simulator), even on an external drive.
            if let Some(p) = crate::phones::take_picked() { settings::set(|s| s.xcode_path = p.clone()); g.launcher.msg = format!("Xcode: {p}"); }
            let xy = by + 62.0;
            ui::text("XCODE", cx, xy, 14.0, warm);
            let found = crate::phones::xcode();
            let where_ = match &found {
                Some(p) => format!("{}  ·  {}", p.display(), if p.starts_with("/Volumes") { "external" } else { "internal" }),
                None => "not found (for the iPhone simulator: Deep meta > Phone emulators)".into(),
            };
            ui::text(&where_, cx + 70.0, xy, 14.0, if found.is_some() { soft } else { dim });
            if button("Find Xcode", cx, xy + 12.0, 170.0, 34.0, sel == nv + 3, false) { clicked = Some(nv + 3); }
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_never_touches_saves() {
        for (_, p, _) in cache_items() {
            let s = p.to_string_lossy();
            for keep in ["worlds", "rooms", "settings.json", "account.json", "story.json", "memories.json", "local"] {
                assert!(!s.ends_with(keep), "{s} is not cache");
            }
        }
        assert_eq!(TABS.len(), 5);
    }
}
