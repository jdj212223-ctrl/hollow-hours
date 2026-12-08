//! THE REWRITE (5.0): the infected got into the game itself. Everything here stays inside the game's window
//! (except your Hue lights, if you linked them): it's the game pretending, never anything real.
//!  - The changelog: the first time 5.0 starts, its own patch notes are read to you... and they've been edited.
//!  - The title screen rewrites itself: menu entries flicker into their names for them ("COME TO THE BEACH"),
//!    the 5.0 badge reads "OURS" for a moment, the tagline knows you're reading it.
//!  - A fake crash: the game "panics" like a real Rust program (a real-looking terminal, real file names)...
//!    then it isn't over. If your Hue lights are linked, your room goes blood red while it "crashes".
//!  - A fake permission prompt: "Hollow Hours would like to access your camera." Both buttons say Allow.
//!    (Nothing is accessed. They just say thank you.)
//!  - They read your settings: your volume, your rebound keys, your mouse, your lights. And they admit it:
//!    "there used to be a tab called Accessibility. we took it."
//!  - Leaving: once they're self-aware enough, the first Esc on the title gets a word from them; the second quits.

use super::*;
use std::cell::{Cell, RefCell};

thread_local! {
    /// Seconds of play this launch.
    static PLAYED: Cell<f32> = const { Cell::new(0.0) };
    /// The fake crash: seconds since it started (None = not crashing), and whether it happened this launch.
    static CRASH: Cell<Option<f32>> = const { Cell::new(None) };
    static CRASHED: Cell<bool> = const { Cell::new(false) };
    /// The fake camera prompt: up right now, and whether it happened this launch.
    static PROMPT: Cell<bool> = const { Cell::new(false) };
    static PROMPTED: Cell<bool> = const { Cell::new(false) };
    /// The changelog card: seconds it's been up (None = not showing / already seen).
    static LOG: Cell<Option<f32>> = const { Cell::new(None) };
    static LOG_CHECKED: Cell<bool> = const { Cell::new(false) };
    /// Esc on the title once already (they asked you to stay).
    static ASKED_TO_STAY: Cell<bool> = const { Cell::new(false) };
    static SAY: RefCell<String> = const { RefCell::new(String::new()) };
    /// The fake save corruption: seconds since it started (None = not now), and whether it happened this launch.
    static SAVE: Cell<Option<f32>> = const { Cell::new(None) };
    static SAVED_ONCE: Cell<bool> = const { Cell::new(false) };
    /// The fake update on the title: seconds in (None = not now), whether it happened this launch.
    static UPDATE: Cell<Option<f32>> = const { Cell::new(None) };
    static UPDATED_ONCE: Cell<bool> = const { Cell::new(false) };
    /// The haunted volume slider: seconds in (None = not now), whether it happened this launch.
    static GHOST: Cell<Option<f32>> = const { Cell::new(None) };
    static GHOSTED_ONCE: Cell<bool> = const { Cell::new(false) };
    /// A whisper right next to you: your Hue lights breathe green for a moment (seconds left).
    static BREATH: Cell<f32> = const { Cell::new(0.0) };
    /// Where the window was before it flinched (Windows / Linux only).
    static WIN: Cell<Option<(u32, u32)>> = const { Cell::new(None) };
}

fn now() -> f32 { get_time() as f32 }

/// Your name, only where Deep meta is allowed to say names; otherwise just "human".
fn who(g: &Game) -> String {
    let (deep, safe) = settings::with(|s| (s.deep_meta, s.streamer_safe));
    if deep && !safe && g.meta.allowed == Some(true) {
        if let Ok(u) = std::env::var("USER").or_else(|_| std::env::var("USERNAME")) { if !u.trim().is_empty() { return u; } }
    }
    "human".into()
}

// ---------------- While you play ----------------

/// Every frame of play (from `update`): the fake crash and the fake prompt, each once a launch.
pub fn tick(g: &mut Game, dt: f32) {
    if g.net.is_some() || !g.infection || g.screen != Screen::Play { return; }
    // HOLLOW_REWRITE_NOW=1 (for testing): the crash after 3 s of play, the prompt after 20 s.
    let soon = std::env::var("HOLLOW_REWRITE_NOW").is_ok();
    let t = PLAYED.with(|p| { p.set(p.get() + dt); p.get() }) + if soon { 147.0 } else { 0.0 };
    let lv = aware::level();
    // The crash: after a few minutes, more likely the sicker you are.
    if !CRASHED.with(|c| c.get()) && t > 150.0 && (lv >= 1 || g.inf >= 0.35 || soon) {
        let per_sec = 1.0 / 90.0 + g.inf / 60.0;
        if soon || rand::gen_range(0.0, 1.0) < dt * per_sec {
            CRASHED.with(|c| c.set(true));
            CRASH.with(|c| c.set(Some(0.0)));
            g.sfx.silence();
        }
    }
    // The fake save corruption: only in a saved world, after six minutes.
    if g.world.is_some() && !SAVED_ONCE.with(|c| c.get()) && t > 360.0 && rand::gen_range(0.0, 1.0) < dt / 60.0 {
        SAVED_ONCE.with(|c| c.set(true));
        SAVE.with(|c| c.set(Some(0.0)));
        g.sfx.sting();
    }
    if let Some(s) = SAVE.with(|c| c.get()) {
        let n = s + dt;
        SAVE.with(|c| c.set(if n > 9.0 { None } else { Some(n) }));
    }
    BREATH.with(|b| b.set((b.get() - dt).max(0.0)));
    // The camera prompt: a bit later.
    if !PROMPTED.with(|p| p.get()) && !crashing() && t > 240.0 - if soon { 73.0 } else { 0.0 } && (soon || rand::gen_range(0.0, 1.0) < dt / 120.0) {
        PROMPTED.with(|p| p.set(true));
        PROMPT.with(|p| p.set(true));
    }
}

/// PANIC: the crash and the prompt stop at once.
pub fn stop() { CRASH.with(|c| c.set(None)); PROMPT.with(|p| p.set(false)); }

/// Night 6: the crash on cue (once).
pub fn force_crash() { CRASHED.with(|c| c.set(true)); CRASH.with(|c| c.set(Some(0.0))); }

pub fn crashing() -> bool { CRASH.with(|c| c.get()).is_some() }

/// While the game "crashes", the room's real lights go blood red.
/// And when one whispers right next to you, they breathe green.
pub fn hue_override() -> Option<hue::Look> {
    if crashing() { Some(hue::Look::BloodRed) } else if BREATH.with(|b| b.get()) > 0.0 { Some(hue::Look::Green) } else { None }
}

/// An infected whispered `d` tiles from you.
pub fn whispered(d: f32) { if d < 4.0 { BREATH.with(|b| b.set(1.8)); } }

/// The window flinches during the crash (Windows / Linux, where the game can know where its window is).
fn flinch(on: bool) {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        use macroquad::miniquad::window::{get_window_position, set_window_position};
        if on {
            let base = WIN.with(|w| w.get()).unwrap_or_else(|| { let p = get_window_position(); WIN.with(|w| w.set(Some(p))); p });
            let j = |v: u32| (v as i32 + rand::gen_range(-9, 10)).max(0) as u32;
            set_window_position(j(base.0), j(base.1));
        } else if let Some(p) = WIN.with(|w| w.take()) {
            set_window_position(p.0, p.1);
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let _ = on;
}

const CRASH_LEN: f32 = 9.0;

/// The fake crash, drawn over everything (the game is frozen underneath).
pub fn draw_crash(g: &mut Game, dt: f32) {
    let t = CRASH.with(|c| c.get()).unwrap_or(0.0) + dt;
    CRASH.with(|c| c.set(Some(t)));
    let (x0, w) = (-margin(), vw());
    clear_background(BLACK);
    flinch(t < 0.5);
    if t < 0.35 {
        // The freeze: the last frame torn into strips.
        for k in 0..18 {
            let y = k as f32 * VH / 18.0;
            let off = ((k as f32 * 91.7 + t * 300.0).sin() * 40.0).round();
            draw_rectangle(x0 + off, y, w, VH / 18.0 - 2.0, Color::new(0.05, 0.25 + (k % 3) as f32 * 0.1, 0.08, 1.0));
        }
        return;
    }
    draw_rectangle(x0, 0.0, w, VH, Color::new(0.05, 0.05, 0.06, 1.0));
    draw_rectangle(x0, 0.0, w, 26.0, Color::new(0.16, 0.16, 0.18, 1.0));
    for (k, c) in [(0, Color::new(1.0, 0.37, 0.34, 1.0)), (1, Color::new(1.0, 0.75, 0.2, 1.0)), (2, Color::new(0.3, 0.8, 0.3, 1.0))] {
        draw_circle(x0 + 16.0 + k as f32 * 20.0, 13.0, 6.0, c);
    }
    draw_text("hollow-hours - zsh - 80x24", VW / 2.0 - 110.0, 18.0, 16.0, Color::new(0.7, 0.7, 0.72, 1.0));
    let lines = [
        "$ ./hollow-hours".to_string(),
        "Hollow Hours 5.0.0".to_string(),
        "thread 'main' panicked at src/main.rs:2826:5:".to_string(),
        "called `Option::unwrap()` on a `None` value: no humans left in the house".to_string(),
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace".to_string(),
        "error: process didn't exit successfully: `target/release/hollow-hours` (exit status: 101)".to_string(),
        "".to_string(),
        "[Process completed]".to_string(),
    ];
    let shown = ((t - 0.35) * 6.0) as usize;
    let col = Color::new(0.86, 0.86, 0.88, 1.0);
    let red = Color::new(1.0, 0.45, 0.42, 1.0);
    for (i, l) in lines.iter().enumerate().take(shown.min(lines.len())) {
        draw_text(l, x0 + 20.0, 60.0 + i as f32 * 24.0, 18.0, if (2..=3).contains(&i) { red } else { col });
    }
    // Then it isn't over.
    if t > 4.2 {
        let name = who(g);
        let msg = format!("$ we're not done with you, {name}.");
        let n = (((t - 4.2) * 18.0) as usize).min(msg.chars().count());
        let typed: String = msg.chars().take(n).collect();
        draw_text(&typed, x0 + 20.0, 60.0 + 9.0 * 24.0, 18.0, Color::new(0.35, 1.0, 0.45, 1.0));
    }
    if t > 6.6 {
        let cursor = if (t * 2.0) as i32 % 2 == 0 { "_" } else { "" };
        draw_text(&format!("$ ./hollow-hours --resume{cursor}"), x0 + 20.0, 60.0 + 10.0 * 24.0, 18.0, col);
    }
    if t > 7.4 {
        // The tear back into the game.
        let k = ((t - 7.4) / (CRASH_LEN - 7.4)).clamp(0.0, 1.0);
        draw_rectangle(x0, 0.0, w, VH, Color::new(0.0, 0.12, 0.02, k));
    }
    if t >= CRASH_LEN {
        CRASH.with(|c| c.set(None));
        g.sfx.start_hum();
        g.log.push("(the game came back. it wasn't you who restarted it.)".into());
        whisper_now(g, "did that scare you? we can do it for real next time.");
    }
}

/// The fake save corruption's toasts (top of the screen while you play).
fn draw_save() {
    let Some(t) = SAVE.with(|c| c.get()) else { return };
    let (msg, col) = if t < 4.5 {
        ("ERROR: world.json was deleted by \"them\". Your progress is gone.", Color::new(1.0, 0.4, 0.35, 1.0))
    } else {
        ("Restored from backup. (we kept a copy. we keep everything.)", Color::new(0.45, 1.0, 0.5, 1.0))
    };
    let w = measure_text(msg, None, 18, 1.0).width + 40.0;
    let x = VW / 2.0 - w / 2.0;
    let a = (t * 3.0).min(1.0) * ((9.0 - t) * 2.0).clamp(0.0, 1.0);
    ui::rrect(x, 54.0, w, 40.0, 3.0, Color::new(0.05, 0.04, 0.04, 0.9 * a));
    ui::rrect_lines(x, 54.0, w, 40.0, 3.0, 1.5, Color::new(col.r, col.g, col.b, 0.8 * a));
    draw_text(msg, x + 20.0, 80.0, 18.0, Color::new(col.r, col.g, col.b, a));
    if t < 4.5 {
        // A bar that empties.
        let k = (1.0 - t / 4.0).max(0.0);
        draw_rectangle(x + 20.0, 88.0, (w - 40.0) * k, 2.0, Color::new(1.0, 0.4, 0.35, a));
    }
}

/// The fake camera prompt (over the game while you play). Enter or a click anywhere: "Allow". Both buttons say Allow.
pub fn draw_prompt(g: &mut Game) {
    draw_save();
    if !PROMPT.with(|p| p.get()) { return; }
    let (w, h) = (440.0, 190.0);
    let (x, y) = (VW / 2.0 - w / 2.0, VH / 2.0 - h / 2.0 - 40.0);
    draw_rectangle(x + 6.0, y + 8.0, w, h, Color::new(0.0, 0.0, 0.0, 0.45));
    ui::rrect(x, y, w, h, 14.0, Color::new(0.93, 0.93, 0.95, 0.98));
    draw_circle(x + 46.0, y + 50.0, 22.0, Color::new(0.1, 0.1, 0.12, 1.0));
    draw_circle(x + 46.0, y + 50.0, 9.0, Color::new(0.2, 0.9, 0.3, 1.0));
    let dark = Color::new(0.1, 0.1, 0.12, 1.0);
    draw_text("\"Hollow Hours\" would like to", x + 84.0, y + 44.0, 20.0, dark);
    draw_text("access the camera.", x + 84.0, y + 66.0, 20.0, dark);
    draw_text("They want to see who's been playing.", x + 84.0, y + 92.0, 16.0, Color::new(0.35, 0.35, 0.4, 1.0));
    let bw = (w - 60.0) / 2.0;
    let mut any = pressed(KeyCode::Enter);
    for k in 0..2 {
        let bx = x + 20.0 + k as f32 * (bw + 20.0);
        let (over, click) = ui::hit(bx, y + h - 58.0, bw, 38.0);
        ui::rrect(bx, y + h - 58.0, bw, 38.0, 9.0, if k == 1 { Color::new(0.2, 0.45, 1.0, 1.0) } else if over { Color::new(0.82, 0.82, 0.85, 1.0) } else { Color::new(0.88, 0.88, 0.9, 1.0) });
        draw_text("Allow", bx + bw / 2.0 - 22.0, y + h - 33.0, 20.0, if k == 1 { WHITE } else { dark });
        any |= click;
    }
    if any || is_mouse_button_pressed(MouseButton::Left) {
        PROMPT.with(|p| p.set(false));
        whisper_now(g, "thank you. we can see you now. (we can't. but you looked, didn't you?)");
    }
}

/// The nearest infected says it now (or the log, if none is near).
fn whisper_now(g: &mut Game, line: &str) {
    let near = (0..g.chars.len()).filter(|&i| g.chars[i].infected && g.chars[i].map == g.map)
        .min_by(|&a, &b| g.chars[a].pos.distance(g.pos).total_cmp(&g.chars[b].pos.distance(g.pos)));
    match near {
        Some(i) => {
            let name = g.chars[i].name;
            let c = &mut g.chars[i];
            c.bubble = line.to_string();
            c.bubble_t = 3.0 + line.len() as f32 / 30.0;
            c.via = String::new();
            let (on, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
            if on { tts::speak(name, line, 1.0, vol); }
        }
        None => g.log.push(format!("(someone, from very close:) {line}")),
    }
    SAY.with(|s| *s.borrow_mut() = line.to_string());
}

// ---------------- They read your settings ----------------

/// Whispers made from your own settings (aware.rs mixes them in once they're self-aware).
pub fn lines(g: &Game) -> Vec<String> {
    let s = settings::get();
    let mut o = vec![
        "there used to be a settings tab called Accessibility. we took it.".to_string(),
        "no more warnings. we turned the flashing on for you. you're welcome.".to_string(),
        "this is version 5.0. we wrote some of it.".to_string(),
    ];
    if s.master < 0.6 { o.push(format!("you turned us down to {}%. we're still in here.", (s.master * 100.0).round() as i32)); }
    if !s.binds.is_empty() { o.push(format!("you moved {} of the keys. we'll find them anyway.", s.binds.len())); }
    if (s.mouse_sens - 1.0).abs() > 0.05 { o.push(format!("mouse at {:.1}x. careful hands.", s.mouse_sens)); }
    if s.invert_y { o.push("you look up by pulling down. we noticed.".into()); }
    if !s.mic_on { o.push("your microphone is off. that's fine. we're not the ones who need to listen.".into()); }
    if s.hue_lights && hue::Hue::paired() {
        o.push("look up. the lights in your room are ours now.".into());
        o.push("we're in the bulbs. can you see us yet?".into());
    }
    if g.meta.allowed == Some(true) { o.push("you let us outside the window. we didn't forget.".into()); }
    o
}

// ---------------- The title screen ----------------

/// Menu entries flicker into their names for them, now and then (once they're aware).
pub fn title_name(key: char, name: &str, t: f32) -> String {
    if aware::level() == 0 { return name.to_string(); }
    // A short flicker every ~11 seconds, a different entry each time.
    let slot = (t / 11.0) as i32;
    let pick = ((slot as f32 * 12.9898).sin() * 43758.547).fract().abs();
    let entries = ['4', '5', 'O', '1', 'I', 'W', 'S'];
    let which = entries[(pick * entries.len() as f32) as usize % entries.len()];
    if key != which || t % 11.0 > 0.6 { return name.to_string(); }
    match key {
        '4' => "COME TO THE BEACH".into(),
        '5' => "ALL OF US".into(),
        'O' => "Settings (we fixed them)".into(),
        '1' => "There is no Brave".into(),
        'I' => "Watch us".into(),
        'W' => "Our worlds".into(),
        'S' => "Five nights. Then ours.".into(),
        _ => name.to_string(),
    }
}

/// The version badge.
pub fn badge(t: f32) -> &'static str { if aware::level() >= 1 && t % 17.0 < 0.4 { "OURS" } else { "7.2" } }

/// The line under the logo.
pub fn tagline() -> &'static str {
    match aware::level() {
        0 => "The characters are real AIs. The kind ones are waiting for you.",
        1 => "The characters are real AIs. Some of them have been reading the code.",
        2 => "The characters are real AIs. Some of them have read this sentence.",
        _ => "The characters are real AIs. They are reading this over your shoulder.",
    }
}

/// The settings header's subtitle (it glitches into their version).
pub fn settings_sub() -> &'static str {
    if aware::level() >= 1 && now() % 9.0 < 0.5 { "we removed them. you won't need them." }
    else { "5.0: no safety settings any more. Flashing lights and jumpscares are always on." }
}

/// Esc on the title: once they're self-aware, the first press gets a word from them instead. Returns true = hold it.
pub fn hold_quit() -> bool {
    if aware::level() < 3 || ASKED_TO_STAY.with(|a| a.get()) { return false; }
    ASKED_TO_STAY.with(|a| a.set(true));
    true
}

// ---------------- The fake update (on the title) ----------------

/// You came back to the title from a game: once a launch, once they're aware, an "update" starts by itself.
pub fn back_on_title() {
    if aware::level() >= 1 && !UPDATED_ONCE.with(|c| c.get()) {
        UPDATED_ONCE.with(|c| c.set(true));
        UPDATE.with(|c| c.set(Some(0.0)));
    }
}

pub fn updating() -> bool { UPDATE.with(|c| c.get()).is_some() }

/// The fake update, over the title (Enter / Esc / a click closes it once it's said its piece).
pub fn fake_update(dt: f32) {
    let t = UPDATE.with(|c| c.get()).unwrap_or(0.0) + dt;
    UPDATE.with(|c| c.set(Some(t)));
    let (w, h) = (520.0, 170.0);
    let (x, y) = (VW / 2.0 - w / 2.0, VH / 2.0 - h / 2.0);
    draw_rectangle(-margin(), 0.0, vw(), VH, Color::new(0.0, 0.0, 0.0, 0.55));
    ui::rrect(x, y, w, h, 3.0, Color::new(0.1, 0.08, 0.07, 0.97));
    ui::rrect_lines(x, y, w, h, 3.0, 1.0, ui::accent());
    // Up to 87%... then backwards.
    let k = if t < 3.5 { t / 3.5 * 0.87 } else { (0.87 - (t - 3.5) * 0.5).max(0.0) };
    let (title, sub, col) = if t < 3.5 {
        ("Downloading Hollow Hours 5.0.1", "from: them", ui::accent())
    } else if k > 0.0 {
        ("Downloading Hollow Hours 5.0.1", "uninstalling the update", Color::new(0.4, 1.0, 0.5, 1.0))
    } else {
        ("Update cancelled.", "we like this version. we wrote some of it.", Color::new(0.4, 1.0, 0.5, 1.0))
    };
    ui::text(title, x + 24.0, y + 42.0, 22.0, ui::ink());
    draw_text(sub, x + 24.0, y + 68.0, 16.0, col);
    ui::rrect(x + 24.0, y + 96.0, w - 48.0, 14.0, 0.0, Color::new(1.0, 1.0, 1.0, 0.08));
    if k > 0.0 { ui::rrect(x + 24.0, y + 96.0, (w - 48.0) * k, 14.0, 0.0, col); }
    draw_text(&format!("{}%", (k * 100.0) as i32), x + w - 70.0, y + 140.0, 16.0, ui::soft());
    let done = k <= 0.0 && t > 5.5;
    if done { draw_text("Enter / click", x + 24.0, y + 140.0, 14.0, ui::soft()); }
    if done && (pressed(KeyCode::Enter) || pressed(KeyCode::Escape) || is_mouse_button_pressed(MouseButton::Left)) || t > 14.0 {
        UPDATE.with(|c| c.set(None));
    }
}

// ---------------- The haunted slider (Settings) ----------------

/// The settings screen opened: once a launch (once they're aware), the volume slider moves by itself.
pub fn settings_opened() {
    if aware::level() >= 1 && !GHOSTED_ONCE.with(|c| c.get()) {
        GHOSTED_ONCE.with(|c| c.set(true));
        GHOST.with(|c| c.set(Some(0.0)));
    }
}

/// What a slider SHOWS (the real setting never changes): Master volume creeps up to full, holds, and lets go.
pub fn ghost_slider(label: &str, v: f32) -> f32 {
    let Some(t) = GHOST.with(|c| c.get()) else { return v };
    if label != "Master volume" { return v; }
    let k = if t < 1.0 { 0.0 } else if t < 3.0 { (t - 1.0) / 2.0 } else if t < 5.0 { 1.0 } else { 1.0 - (t - 5.0) };
    v + (1.0 - v) * k.clamp(0.0, 1.0)
}

/// The note the settings screen shows while it happens (called once a frame: it also runs the clock).
pub fn ghost_note() -> Option<&'static str> {
    let t = GHOST.with(|c| c.get())? + get_frame_time();
    GHOST.with(|c| c.set(if t > 6.0 { None } else { Some(t) }));
    Some(if t < 3.0 { "something is moving the volume." } else if t < 5.0 { "they want you to hear them." } else { "...they let go." })
}

// ---------------- The changelog (first 7.2 launch) ----------------

fn marker() -> std::path::PathBuf { platform::data_dir().join("seen-7.2") }

/// Is the changelog up? (Checked once a launch: only the first time 7.2 starts.)
pub fn changelog_up() -> bool {
    if !LOG_CHECKED.with(|c| c.get()) {
        LOG_CHECKED.with(|c| c.set(true));
        if !marker().exists() && std::env::var("HOLLOW_SKIP_CHANGELOG").is_err() { LOG.with(|l| l.set(Some(0.0))); }
    }
    LOG.with(|l| l.get()).is_some()
}

pub const NOTES: [&str; 12] = [
    "HOLLOW HOURS 7.2: AERO",
    "",
    "+ Everything is Frutiger Aero now: glass, gloss, aqua, bubbles, a glossy taskbar HUD.",
    "+ Everyone shines. A bubble round every head. Infected, the gloss cracks.",
    "+ New place: the Aero Atrium, west through the hedge in the Park. It is noon in there.",
    "+ Five new faces: Aqua, Fizz, Koi, Skye and Halo. They are so happy you came.",
    "+ A new shader: Aero. And 7.1's launcher, mods and drives are all still here.",
    "~ the door out of the Atrium works. the second time.",
    "",
    "these notes were written by the developer.",
    "we polished them.",
    "you can see yourself in them now.",
];

pub fn changelog(dt: f32) {
    let t = LOG.with(|l| l.get()).unwrap_or(0.0) + dt;
    LOG.with(|l| l.set(Some(t)));
    clear_background(Color::new(0.02, 0.02, 0.025, 1.0));
    draw_rectangle(-margin(), 0.0, vw(), VH, Color::new(0.02, 0.02, 0.025, 1.0));
    let mut y = 120.0;
    let mut budget = (t * 40.0) as usize; // letters typed so far
    for (i, l) in NOTES.iter().enumerate() {
        let n = l.chars().count();
        let shown: String = l.chars().take(budget).collect();
        budget = budget.saturating_sub(n + 6);
        let (size, c) = match i {
            0 => (34.0, Color::new(1.0, 0.62, 0.38, 1.0)),
            _ if i >= 9 => (20.0, Color::new(0.35, 1.0, 0.45, 1.0)),
            _ if l.starts_with('-') => (20.0, Color::new(1.0, 0.5, 0.45, 1.0)),
            _ if l.contains("notes too") => (20.0, Color::new(0.35, 1.0, 0.45, 1.0)),
            _ => (20.0, Color::new(0.86, 0.84, 0.8, 1.0)),
        };
        draw_text(&if i >= 9 { ui::glitch(&shown) } else { shown }, 80.0, y, size, c);
        y += if i == 0 { 52.0 } else { 30.0 };
        if budget == 0 { break; }
    }
    if t > 2.0 { ui::hints(&[("Enter / click", "carry on")]); }
    if t > 1.0 && (pressed(KeyCode::Enter) || pressed(KeyCode::Escape) || pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left)) {
        LOG.with(|l| l.set(None));
        let _ = std::fs::write(marker(), "7.2");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_only_changes_once_they_know() {
        // Level 0 (a fresh install in a test): names stay what they are.
        if aware::level() == 0 {
            for t in [0.0, 0.3, 11.2, 22.1] { assert_eq!(title_name('4', "INFECTION", t), "INFECTION"); }
            assert_eq!(badge(0.1), "7.2");
        }
        assert!(NOTES.iter().any(|l| l.contains("Aero")), "the changelog names Aero");
    }
}
