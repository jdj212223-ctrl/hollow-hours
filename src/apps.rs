//! 8.0 chapter 9: the infected touch your other apps. Only with Deep meta AND "Your apps" on (off by default), only
//! offline, in Infection. Now and then they put every other app away (hidden on a Mac, minimized on Windows, the
//! desktop shown on Linux with wmctrl): "it's just us now." About 25 seconds later, on panic (P), when the game
//! ends, or the next time it starts after a crash, everything comes back exactly where it was.
//! They never quit, close, type into or change anything in an app: hiding is all they do.

use super::*;
use std::process::Command;
use std::sync::Mutex;

/// What's hidden right now (so exactly those come back), and when they come back.
static HIDDEN: Mutex<Option<Vec<String>>> = Mutex::new(None);
static BACK_AT: Mutex<Option<f64>> = Mutex::new(None);
thread_local! { static NEXT: std::cell::Cell<f32> = const { std::cell::Cell::new(240.0) }; }

fn file() -> std::path::PathBuf { platform::data_dir().join("apps-hidden.json") }

fn osa(script: &str) -> String {
    Command::new("osascript").args(["-e", script]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

/// Puts every other app away. Returns true if it did.
pub fn hide_others() -> bool {
    if HIDDEN.lock().map(|h| h.is_some()).unwrap_or(true) { return false; }
    let hidden: Vec<String> = if cfg!(target_os = "macos") {
        let list = osa("tell application \"System Events\" to get name of every application process whose visible is true and background only is false");
        let me = ["hollow-hours-game", "hollow-hours", "Hollow Hours", "Finder"];
        let names: Vec<String> = list.split(", ").map(|s| s.trim().to_string()).filter(|n| !n.is_empty() && !me.contains(&n.as_str())).collect();
        for n in &names { let _ = osa(&format!("tell application \"System Events\" to set visible of application process \"{}\" to false", n.replace('"', ""))); }
        names
    } else if cfg!(windows) {
        let ok = Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", "(New-Object -ComObject Shell.Application).MinimizeAll()"]).status().is_ok_and(|s| s.success());
        if ok { vec!["(all windows)".into()] } else { vec![] }
    } else {
        let ok = Command::new("wmctrl").args(["-k", "on"]).status().is_ok_and(|s| s.success());
        if ok { vec!["(desktop)".into()] } else { vec![] }
    };
    if hidden.is_empty() { return false; }
    let _ = std::fs::write(file(), serde_json::to_string(&hidden).unwrap_or_default());
    if let Ok(mut h) = HIDDEN.lock() { *h = Some(hidden); }
    if let Ok(mut b) = BACK_AT.lock() { *b = Some(get_time() + 25.0); }
    true
}

/// Brings back everything that was put away (this run, or a run that crashed). Safe to call any time.
pub fn restore() {
    let mut list = HIDDEN.lock().ok().and_then(|mut h| h.take()).unwrap_or_default();
    if list.is_empty() {
        list = std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    }
    if list.is_empty() { return; }
    if cfg!(target_os = "macos") {
        for n in &list { let _ = osa(&format!("tell application \"System Events\" to set visible of application process \"{}\" to true", n.replace('"', ""))); }
    } else if cfg!(windows) {
        let _ = Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", "(New-Object -ComObject Shell.Application).UndoMinimizeALL()"]).status();
    } else {
        let _ = Command::new("wmctrl").args(["-k", "off"]).status();
    }
    let _ = std::fs::remove_file(file());
    if let Ok(mut b) = BACK_AT.lock() { *b = None; }
}

/// Every frame in Infection.
pub fn tick(g: &mut Game, dt: f32) {
    if BACK_AT.lock().ok().and_then(|b| *b).is_some_and(|t| get_time() >= t) {
        restore();
        g.log.push("(your apps are back. they let them go. this time.)".into());
    }
    let allowed = g.infection && g.net.is_none() && g.meta.allowed == Some(true) && settings::with(|s| s.deep_meta && s.your_apps);
    if !allowed { return; }
    let n = NEXT.with(|n| { n.set(n.get() - dt); n.get() });
    if n > 0.0 { return; }
    NEXT.with(|n| n.set(rand::gen_range(300.0, 480.0)));
    if hide_others() {
        g.sfx.sting();
        let lines = ["we put your other apps away. it's just us now.", "where did everything go? we tidied up. you only need us.",
            "look at your desktop. empty. we did that."];
        g.log.push(lines[rand::gen_range(0, lines.len())].into());
    }
}
