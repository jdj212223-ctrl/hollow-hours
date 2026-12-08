//! The launcher (7.1): what opens first. A client with a sidebar of tabs over the dimmed living room:
//!  - Play: the big button, what's new, and what the game will start with (shader, mods, account, drive).
//!  - Mods: your local mods, each switched on or off.
//!  - Shaders: a look over the whole game (built-in, or your own GLSL files), live, with a strength slider.
//!  - Account: who you're logged in as; log in or out.
//!  - Settings: where the game keeps its files (move them to another drive, the main one or an external one),
//!    reset the cache, and the game's full settings.
//! Keys: Tab / Shift+Tab or 1-5 change tab, Up/Down choose, Enter does it, Left/Right the slider, P plays, Esc quits.

use super::*;

pub const TABS: [&str; 5] = ["Play", "Mods", "Shaders", "Account", "Settings"];
const SIDE: f32 = 236.0;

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
}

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
        4 => l.vols.len() + 3,                    // each drive, reset cache, open folder, all settings
        _ => 1,
    }
}

/// What happens this frame: returns true when Play was chosen (go to the title).
pub fn update(g: &mut Game, dt: f32) -> bool {
    g.launcher.t += dt;
    if g.launcher.looked != Some(g.launcher.tab) { refresh(&mut g.launcher); }
    let shift = down(KeyCode::LeftShift) || down(KeyCode::RightShift);
    if pressed(KeyCode::Tab) { let t = (g.launcher.tab + if shift { TABS.len() - 1 } else { 1 }) % TABS.len(); set_tab(&mut g.launcher, t); }
    for (k, i) in [(KeyCode::Key1, 0), (KeyCode::Key2, 1), (KeyCode::Key3, 2), (KeyCode::Key4, 3), (KeyCode::Key5, 4)] {
        if pressed(k) { set_tab(&mut g.launcher, i); }
    }
    let n = items(g).max(1);
    if pressed(KeyCode::Down) { g.launcher.sel = (g.launcher.sel + 1) % n; g.launcher.confirm = None; }
    if pressed(KeyCode::Up) { g.launcher.sel = (g.launcher.sel + n - 1) % n; g.launcher.confirm = None; }
    g.launcher.sel = g.launcher.sel.min(n - 1);
    if g.launcher.tab == 2 {
        let step = if pressed(KeyCode::Right) { 0.1 } else if pressed(KeyCode::Left) { -0.1 } else { 0.0 };
        if step != 0.0 { settings::set(|s| s.shader_strength = (s.shader_strength + step).clamp(0.0, 1.0)); }
    }
    if pressed(KeyCode::P) { return true; }
    if pressed(KeyCode::Enter) || pressed(KeyCode::KpEnter) { return act(g, g.launcher.sel); }
    false
}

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

/// A small line icon for each tab, drawn (no font needed).
fn icon(k: usize, x: f32, y: f32, c: Color) {
    match k {
        0 => draw_triangle(vec2(x, y - 8.0), vec2(x, y + 8.0), vec2(x + 13.0, y), c),
        1 => { for (dx, dy) in [(0.0, -7.0), (7.0, -7.0), (0.0, 0.0), (7.0, 0.0)] { draw_rectangle_lines(x + dx, y + dy, 6.0, 6.0, 1.5, c); } }
        2 => { draw_circle_lines(x + 6.0, y, 7.5, 1.5, c); draw_circle(x + 6.0, y, 3.0, c); }
        3 => { draw_circle_lines(x + 6.0, y - 4.0, 4.0, 1.5, c); draw_rectangle_lines(x - 1.0, y + 3.0, 14.0, 6.0, 1.5, c); }
        _ => { for i in 0..3 { let yy = y - 6.0 + i as f32 * 6.0; draw_line(x, yy, x + 14.0, yy, 1.5, c); draw_rectangle(x + [3.0, 9.0, 5.0][i], yy - 2.0, 3.0, 4.0, c); } }
    }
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

/// Draws the launcher (and handles the mouse). Returns true when Play was clicked.
pub fn draw(g: &mut Game, view: &RenderTarget, cam: &Camera2D) -> bool {
    let t = g.launcher.t;
    // The living room behind it all, dimmed: the game is right there, waiting.
    if reborn::on() { cutscene3d::reborn_title(view, cam, t, &[]); } else { cutscene3d::title(view, cam, t, &[], 0.0); }
    let (x0, w0) = (-margin(), vw());
    let sh = ui::shade();
    let (ink, soft, dim, warm) = (ui::ink(), ui::soft(), ui::dim(), ui::warm());
    let al = |c: Color, k: f32| Color::new(c.r, c.g, c.b, c.a * k);
    draw_rectangle(x0, 0.0, w0, VH, al(sh, 0.72));
    for k in 0..12 {
        let f = k as f32 / 12.0;
        draw_rectangle(x0 + SIDE, 0.0, 30.0 * (1.0 - f) + 1.0, VH, al(BLACK, 0.04));
        draw_rectangle(x0, VH - 140.0 + f * 140.0, w0, 140.0 / 12.0 + 1.0, al(sh, 0.6 * f));
    }
    let mut play = false;

    // ---- The sidebar ----
    // 7.2 Aero: a glass sidebar, deep blue going teal, with a shine down its left and a light edge.
    for k in 0..20 {
        let f = k as f32 / 20.0;
        draw_rectangle(x0, VH * f, SIDE, VH / 20.0 + 1.0, al(ui::mix(Color::new(0.04, 0.12, 0.24, 1.0), Color::new(0.03, 0.22, 0.28, 1.0), f), 0.94));
    }
    draw_rectangle(x0, 0.0, SIDE * 0.45, VH, Color::new(1.0, 1.0, 1.0, 0.035));
    draw_rectangle(x0 + SIDE - 1.0, 0.0, 1.0, VH, al(ink, 0.3));
    let blink = if (t * 1.2).fract() < 0.7 || settings::FULL.reduce_motion { 1.0 } else { 0.25 };
    draw_circle(x0 + 28.0, 36.0, 6.0, al(ui::accent(), blink));
    draw_circle(x0 + 26.5, 34.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.8 * blink));
    ui::text("HOLLOW", x0 + 40.0, 42.0, 30.0, ink);
    ui::text("HOURS", x0 + 40.0, 70.0, 30.0, ink);
    ui::rrect(x0 + 40.0, 79.0, 44.0, 4.0, 2.0, warm);
    ui::text(&format!("LAUNCHER  {}", ui::short_version()), x0 + 40.0, 100.0, 13.0, dim);
    for (i, name) in TABS.iter().enumerate() {
        let y = 136.0 + i as f32 * 50.0;
        let on = g.launcher.tab == i;
        let (over, click) = ui::hit(x0 + 12.0, y, SIDE - 24.0, 42.0);
        if click { set_tab(&mut g.launcher, i); }
        if on {
            ui::rrect(x0 + 12.0, y, SIDE - 24.0, 42.0, 12.0, al(warm, 0.28));
            ui::gloss(x0 + 12.0, y, SIDE - 24.0, 42.0, 12.0, 1.3);
            ui::rrect_lines(x0 + 12.0, y, SIDE - 24.0, 42.0, 12.0, 1.0, al(warm, 0.8));
        } else if over { ui::rrect(x0 + 12.0, y, SIDE - 24.0, 42.0, 12.0, al(ink, 0.06)); }
        let c = if on { warm } else if over { ink } else { soft };
        icon(i, x0 + 32.0, y + 21.0, c);
        ui::text(name, x0 + 60.0, y + 28.0, 20.0, if on { ink } else { c });
        ui::text(&format!("{}", i + 1), x0 + SIDE - 38.0, y + 27.0, 13.0, dim);
    }
    // Who you are, and the play button, at the bottom of the sidebar.
    let ay = VH - 150.0;
    draw_rectangle(x0 + 20.0, ay - 12.0, SIDE - 40.0, 1.0, al(ink, 0.1));
    let name = g.account.as_ref().map(|a| a.name.clone());
    let initial = name.as_deref().and_then(|n| n.chars().next()).unwrap_or('?').to_ascii_uppercase();
    draw_rectangle(x0 + 24.0, ay, 34.0, 34.0, if name.is_some() { al(warm, 0.85) } else { al(ink, 0.12) });
    ui::text(&initial.to_string(), x0 + 33.0, ay + 25.0, 22.0, if name.is_some() { Color::new(0.05, 0.05, 0.06, 1.0) } else { soft });
    ui::text(&name.clone().unwrap_or_else(|| "Not logged in".into()), x0 + 68.0, ay + 15.0, 17.0, ink);
    ui::text(if name.is_some() { "Online ready" } else { "Offline: Account tab" }, x0 + 68.0, ay + 32.0, 13.0, dim);
    if button("PLAY", x0 + 20.0, VH - 92.0, SIDE - 40.0, 54.0, g.launcher.tab == 0 && g.launcher.sel == 0, true) { play = true; }

    // ---- The content ----
    let cx = x0 + SIDE + 44.0;
    let cw = (VW + margin()) - cx - 44.0;
    let tab = g.launcher.tab;
    let sel = g.launcher.sel;
    ui::text(&TABS[tab].to_uppercase(), cx, 52.0, 38.0, ink);
    ui::rrect(cx, 62.0, 56.0, 4.0, 2.0, warm);
    let sub = match tab {
        0 => format!("Hollow Hours {}  ·  {}", env!("CARGO_PKG_VERSION"), platform::os_name()),
        1 => "Your mods, from the mods/local folder. Switched-off ones stay installed.".into(),
        2 => "A look laid over the whole game. It's live: this launcher is the preview.".into(),
        3 => "Your Hollow Hours website account: online rooms, servers and shared mods.".into(),
        _ => "Where the game keeps its files, and what it can throw away.".into(),
    };
    ui::text(&sub, cx, 90.0, 16.0, soft);
    let top = 116.0;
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
                ui::text("Make one on the website, or put a mod's folder (hh.json + content.json) or a .hh file in the folder.", cx + 24.0, y + 66.0, 15.0, soft);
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
        }
    }
    if let Some(i) = clicked { if act(g, i) { play = true; } }
    // The message, and the keys.
    if !g.launcher.msg.is_empty() {
        let msg = g.launcher.msg.clone();
        let c = if g.launcher.confirm.is_some() { ui::accent() } else { warm };
        let lines = wrap(&msg, 16.0, cw - 30.0);
        let h = 14.0 + lines.len() as f32 * 20.0;
        let y = VH - 66.0 - h;
        draw_rectangle(cx, y, cw, h, al(Color::new(0.0, 0.0, 0.0, 1.0), 0.6));
        draw_rectangle(cx, y, 3.0, h, c);
        for (k, l) in lines.iter().enumerate() { ui::text(l, cx + 16.0, y + 22.0 + k as f32 * 20.0, 16.0, c); }
    }
    let hy = VH - 22.0;
    draw_rectangle(cx, hy - 26.0, cw, 1.0, al(ink, 0.1));
    let mut x = cx;
    let keys: &[(&str, &str)] = if tab == 2 { &[("Tab", "tabs"), ("↑↓", "choose"), ("Enter", "use"), ("←→", "strength"), ("P", "play"), ("Esc", "quit")] }
        else { &[("Tab", "tabs"), ("1-5", "jump"), ("↑↓", "choose"), ("Enter", "do it"), ("P", "play"), ("Esc", "quit")] };
    for (k, label) in keys {
        x += ui::keycap(k, x, hy, 14.0) + 6.0;
        ui::text(label, x, hy - 2.0, 15.0, soft);
        x += measure_text(label, None, 15, 1.0).width + 18.0;
    }
    if !g.status.is_empty() && g.launcher.msg.is_empty() { ui::status(&g.status); }
    play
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
