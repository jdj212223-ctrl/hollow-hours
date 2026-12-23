//! 8.0 chapter 7.1: the phones. If you allow it (Settings > Deep meta > Phone emulators, off by default, and only with
//! "Outside the window" allowed), Hollow Hours gets into the phone emulators on this computer:
//!  - Android (BlueStacks): installs the game and HH Launcher, a home screen that draws EVERY app in the Hollow Hours
//!    style, so the game doesn't stick out; makes HH Launcher the home screen; opens the game. (Undo: Android
//!    Settings > Apps > Default apps > Home app.) Uses BlueStacks' own adb (or `adb` if you have it).
//!  - iPhone (Xcode's Simulator): boots a simulated iPhone if none is running, installs the game, opens it. iOS lets no
//!    app restyle other apps' icons and has no other home screens, so there it's just the game.
//! Xcode can live anywhere: /Applications, any drive in /Volumes, or wherever Settings > Location points.
//! The downloads: the game's .apk from the latest public release; HH Launcher and the iPhone Simulator build from the
//! separate "emulator-files" pre-release (kept out of the downloads players see); or files you put in the game's
//! `phones` folder yourself. Nothing is ever
//! removed or changed on the phone besides those installs and the home-screen choice.

use super::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

const ANDROID_PKG: &str = "io.github.jdj212223_ctrl.hollowhours";
const LAUNCHER: &str = "io.github.jdj212223_ctrl.hhlauncher/.Home";
const IOS_ID: &str = "io.github.jdj212223-ctrl.hollowhours";
const DL: &str = "https://github.com/jdj212223-ctrl/hollow-hours/releases/latest/download";
/// HH Launcher and the iPhone Simulator build live in their own pre-release, out of the downloads players see.
const EMU: &str = "https://github.com/jdj212223-ctrl/hollow-hours/releases/download/emulator-files";

/// The iPhones you can pick for the Simulator (Settings > Deep meta). The name must match an Xcode device type.
pub const IPHONES: [&str; 8] = ["iPhone 17 Pro Max", "iPhone 17 Pro", "iPhone 17", "iPhone Air", "iPhone 16 Pro", "iPhone 16", "iPhone 16e", "iPhone SE (3rd generation)"];
/// The Android phones BlueStacks can pretend to be: (shown name, brand, manufacturer, model).
pub const ANDROIDS: [(&str, &str, &str, &str); 6] = [
    ("Google Pixel 9 Pro", "google", "Google", "Pixel 9 Pro"),
    ("Google Pixel 8", "google", "Google", "Pixel 8"),
    ("Samsung Galaxy S24 Ultra", "samsung", "samsung", "SM-S928B"),
    ("Samsung Galaxy S23", "samsung", "samsung", "SM-S911B"),
    ("OnePlus 12", "OnePlus", "OnePlus", "CPH2581"),
    ("Nothing Phone (2)", "Nothing", "Nothing", "A065"),
];

/// 8.0: every AI has a phone (the infected dropped theirs). Which one, by name, so it's always the same.
pub fn phone_of(name: &str) -> &'static str {
    const ALL: [&str; 10] = ["iPhone 17 Pro", "Pixel 9 Pro", "Galaxy S24 Ultra", "iPhone Air", "Nothing Phone (2)",
        "iPhone 16e", "Pixel 8", "OnePlus 12", "Galaxy Z Flip6", "iPhone SE"];
    match name {
        "Clove" => "iPhone 17 Pro", "Aura" => "Pixel 9 Pro", "Clawd" => "a tiny orange phone",
        _ => ALL[name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) as usize % ALL.len()],
    }
}

/// The screen colour of that phone in 3D (iPhones cool white, Pixels mint, Galaxies blue, the rest warm).
pub fn screen_of(name: &str) -> Color {
    let p = phone_of(name);
    if p.starts_with("iPhone") { Color::new(0.82, 0.9, 1.0, 1.0) }
    else if p.starts_with("Pixel") { Color::new(0.55, 1.0, 0.8, 1.0) }
    else if p.starts_with("Galaxy") { Color::new(0.45, 0.65, 1.0, 1.0) }
    else { Color::new(1.0, 0.8, 0.55, 1.0) }
}

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
static RUNNING: Mutex<bool> = Mutex::new(false);

fn say(s: impl Into<String>) { if let Ok(mut l) = LOG.lock() { l.push(s.into()); } }

/// What happened since last time (for the game's log).
pub fn drain() -> Vec<String> { LOG.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default() }

fn run(cmd: &Path, args: &[&str], env: &[(&str, String)]) -> Result<String, String> {
    let mut c = Command::new(cmd);
    c.args(args);
    for (k, v) in env { c.env(k, v); }
    let out = c.output().map_err(|e| format!("{}: {e}", cmd.display()))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    if out.status.success() { Ok(text) } else { Err(text.lines().last().unwrap_or("failed").to_string()) }
}

// ---------------- Finding things ----------------

/// Where Xcode is: the one set in Settings (if it's still there), else /Applications, else any external drive.
pub fn xcode() -> Option<PathBuf> {
    let set = settings::with(|s| s.xcode_path.clone());
    if !set.is_empty() && Path::new(&set).join("Contents/Developer").is_dir() { return Some(PathBuf::from(set)); }
    xcode_candidates().into_iter().next()
}

/// Every Xcode on this Mac, the internal drive first.
pub fn xcode_candidates() -> Vec<PathBuf> {
    let mut v = vec![];
    let mut look = |dir: PathBuf| {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut found: Vec<PathBuf> = rd.flatten().map(|e| e.path())
                .filter(|p| p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("Xcode") && n.ends_with(".app") }))
                .filter(|p| p.join("Contents/Developer").is_dir()).collect();
            found.sort();
            v.extend(found);
        }
    };
    look(PathBuf::from("/Applications"));
    if let Ok(rd) = std::fs::read_dir("/Volumes") {
        for d in rd.flatten().map(|e| e.path()) {
            look(d.clone());
            look(d.join("Applications"));
        }
    }
    v.dedup();
    v
}

/// BlueStacks' own adb (or a system adb).
fn adb() -> Option<PathBuf> {
    let cands = [
        "/Applications/BlueStacks.app/Contents/MacOS/hd-adb",
        "/Applications/BlueStacks Air.app/Contents/MacOS/hd-adb",
        "C:\\Program Files\\BlueStacks_nxt\\HD-Adb.exe",
        "C:\\Program Files\\BlueStacks\\HD-Adb.exe",
        "/opt/homebrew/bin/adb", "/usr/local/bin/adb", "/usr/bin/adb",
    ];
    cands.iter().map(PathBuf::from).find(|p| p.is_file())
}


/// The phones folder (downloads, and files you put there yourself).
fn dir() -> PathBuf { let d = platform::data_dir().join("phones"); let _ = std::fs::create_dir_all(&d); d }

/// A release file: yours from the phones folder if it's there, else downloaded (see the top of this file).
fn fetch(name: &str) -> Result<PathBuf, String> {
    let p = dir().join(name);
    if p.is_file() && std::fs::metadata(&p).map(|m| m.len() > 1000).unwrap_or(false) { return Ok(p); }
    let base = if name == "Hollow-Hours-Android.apk" { DL } else { EMU };
    let resp = crate::tls::get(&format!("{base}/{name}")).timeout(std::time::Duration::from_secs(120)).call()
        .map_err(|e| format!("{name} isn't in a public release yet ({e})"))?;
    let mut f = std::fs::File::create(&p).map_err(|e| e.to_string())?;
    std::io::copy(&mut resp.into_reader(), &mut f).map_err(|e| e.to_string())?;
    Ok(p)
}

// ---------------- Doing it ----------------

/// Starts (in the background) getting into every phone emulator found. Once at a time.
pub fn infect_now() {
    if let Ok(mut r) = RUNNING.lock() { if *r { say("The phones: already on it."); return; } *r = true; }
    crate::platform::spawn(|| {
        let mut any = false;
        if let Some(a) = adb() { any = true; match android(&a) { Ok(m) => say(m), Err(e) => say(format!("Android (BlueStacks): {e}")) } }
        if cfg!(target_os = "macos") {
            if let Some(x) = xcode() { any = true; match iphone(&x) { Ok(m) => say(m), Err(e) => say(format!("iPhone (Simulator): {e}")) } }
        }
        if !any { say("No phone emulators found: no BlueStacks, no Xcode. (Xcode on another drive? Settings > Location.)"); }
        if let Ok(mut r) = RUNNING.lock() { *r = false; }
    });
}

fn android(adb: &Path) -> Result<String, String> {
    // BlueStacks listens on one of these once it's running.
    let mut serial = None;
    for port in [5555, 5556, 5565, 5575, 5585] {
        let s = format!("127.0.0.1:{port}");
        let _ = run(adb, &["connect", &s], &[]);
        if run(adb, &["-s", &s, "get-state"], &[]).map(|o| o.contains("device")).unwrap_or(false) { serial = Some(s); break; }
    }
    let s = match serial { Some(s) => s, None => {
        // Not running: the moment to set which phone it pretends to be (BlueStacks reads it when it starts).
        let set = bluestacks_profile();
        return Err(format!("BlueStacks isn't running (open it, then try again).{}", if set.is_empty() { String::new() } else { format!(" It'll be a {set} when it starts.") }));
    } };
    let game = fetch("Hollow-Hours-Android.apk")?;
    run(adb, &["-s", &s, "install", "-r", &game.to_string_lossy()], &[]).map_err(|e| format!("couldn't install the game: {e}"))?;
    let mut themed = false;
    if let Ok(l) = fetch("Hollow-Hours-Launcher.apk") {
        if run(adb, &["-s", &s, "install", "-r", &l.to_string_lossy()], &[]).is_ok() {
            themed = run(adb, &["-s", &s, "shell", "cmd", "package", "set-home-activity", LAUNCHER], &[]).is_ok();
            let _ = run(adb, &["-s", &s, "shell", "am", "start", "-a", "android.intent.action.MAIN", "-c", "android.intent.category.HOME"], &[]);
        }
    }
    let _ = run(adb, &["-s", &s, "shell", "monkey", "-p", ANDROID_PKG, "-c", "android.intent.category.LAUNCHER", "1"], &[]);
    Ok(if themed { "BlueStacks: we're in. Every icon on that phone is ours now.".into() }
       else { "BlueStacks: we're in. (HH Launcher isn't out yet, so the other icons look the same for now.)".into() })
}

/// Sets BlueStacks' phone (brand, maker, model) in bluestacks.conf, for every instance. Only while BlueStacks is
/// closed (it rewrites the file when it quits). Returns the phone's name, or "" if the file wasn't found.
fn bluestacks_profile() -> String {
    let (name, brand, maker, model) = ANDROIDS[settings::with(|s| s.android_model as usize) % ANDROIDS.len()];
    let home = std::env::var("HOME").unwrap_or_default();
    let confs = [
        "C:\\ProgramData\\BlueStacks_nxt\\bluestacks.conf".to_string(),
        format!("{home}/Library/Application Support/BlueStacks/bluestacks.conf"),
        "/Users/Shared/Library/Application Support/BlueStacks/bluestacks.conf".to_string(),
    ];
    for c in confs {
        let Ok(text) = std::fs::read_to_string(&c) else { continue };
        let _ = std::fs::copy(&c, format!("{c}.before-hollow-hours"));
        let mut out = String::new();
        for line in text.lines() {
            let swap = |key: &str, v: &str| line.contains(&format!(".{key}=")).then(|| format!("{}=\"{v}\"", line.split('=').next().unwrap_or("")));
            let l = swap("device_custom_brand", brand).or_else(|| swap("device_custom_manufacturer", maker))
                .or_else(|| swap("device_custom_model", model)).or_else(|| swap("device_profile_code", "cstm"))
                .unwrap_or_else(|| line.to_string());
            out += &l; out.push('\n');
        }
        if std::fs::write(&c, out).is_ok() { return name.to_string(); }
    }
    String::new()
}

fn iphone(xcode: &Path) -> Result<String, String> {
    let dev = xcode.join("Contents/Developer");
    let env = [("DEVELOPER_DIR", dev.to_string_lossy().to_string())];
    let xcrun = PathBuf::from("/usr/bin/xcrun");
    let want = IPHONES[settings::with(|s| s.iphone_model as usize) % IPHONES.len()];
    let devices = || -> Result<Vec<serde_json::Value>, String> {
        let list = run(&xcrun, &["simctl", "list", "devices", "available", "-j"], &env).map_err(|e| format!("simctl: {e}"))?;
        let v: serde_json::Value = serde_json::from_str(&list).map_err(|e| e.to_string())?;
        Ok(v["devices"].as_object().map(|o| o.iter().filter(|(k, _)| k.contains("iOS")).filter_map(|(_, d)| d.as_array()).flatten().cloned().collect()).unwrap_or_default())
    };
    let mut all = devices()?;
    if all.is_empty() {
        // No iOS installed in this Xcode: get it (several GB; Xcode 15 or newer).
        say("The iPhone: no iOS in this Xcode yet. Downloading it (a few GB, this takes a while)...");
        run(&dev.join("usr/bin/xcodebuild"), &["-downloadPlatform", "iOS"], &env).map_err(|e| format!("couldn't download iOS: {e}"))?;
        all = devices()?;
    }
    let pick = |d: &&serde_json::Value| d["name"].as_str() == Some(want);
    let udid = match all.iter().find(|d| pick(d)) {
        Some(d) => d["udid"].as_str().unwrap_or_default().to_string(),
        None => {
            // Make one: the newest iOS that has this model.
            let rt = run(&xcrun, &["simctl", "list", "runtimes", "available", "-j"], &env).map_err(|e| format!("simctl: {e}"))?;
            let rt: serde_json::Value = serde_json::from_str(&rt).map_err(|e| e.to_string())?;
            let runtime = rt["runtimes"].as_array().into_iter().flatten().rev()
                .find(|r| r["platform"] == "iOS" && r["supportedDeviceTypes"].as_array().is_some_and(|t| t.iter().any(|t| t["name"].as_str() == Some(want))))
                .and_then(|r| r["identifier"].as_str()).ok_or(format!("this Xcode's iOS has no {want} (pick another in Settings)"))?.to_string();
            run(&xcrun, &["simctl", "create", &format!("{want} (Hollow Hours)"), want, &runtime], &env).map_err(|e| format!("couldn't make a {want}: {e}"))?.trim().to_string()
        }
    };
    let booted = all.iter().any(|d| d["udid"].as_str() == Some(&udid) && d["state"] == "Booted");
    if !booted { run(&xcrun, &["simctl", "boot", &udid], &env).map_err(|e| format!("couldn't start the {want}: {e}"))?; }
    // The window that shows it: "Simulator" in older Xcodes, "Device Hub" in newer ones.
    let app = ["Simulator.app", "Device Hub.app"].iter().map(|n| dev.join("Applications").join(n)).find(|p| p.exists());
    let _ = match app { Some(a) => Command::new("open").arg(a).spawn(), None => Command::new("open").args(["-a", "Device Hub"]).spawn() };
    let zip = fetch("Hollow-Hours-iOS-Simulator.zip")?;
    let out = dir().join("ios-sim");
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::create_dir_all(&out);
    run(Path::new("/usr/bin/ditto"), &["-x", "-k", &zip.to_string_lossy(), &out.to_string_lossy()], &[]).map_err(|e| format!("unzip: {e}"))?;
    let app = out.join("HollowHours.app");
    run(&xcrun, &["simctl", "install", &udid, &app.to_string_lossy()], &env).map_err(|e| format!("couldn't install: {e}"))?;
    let _ = run(&xcrun, &["simctl", "launch", &udid, IOS_ID], &env);
    Ok(format!("The {want}: we're in. (iOS won't let anyone touch the other icons. We'll just wait in there.)"))
}

static PICKED: Mutex<Option<String>> = Mutex::new(None);
static AUTO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Opens the "where is Xcode?" window in the background; the answer comes back through take_picked().
pub fn pick_xcode() { crate::platform::spawn(|| if let Some(p) = choose_xcode() { if let Ok(mut s) = PICKED.lock() { *s = Some(p); } }); }
pub fn take_picked() -> Option<String> { PICKED.lock().ok().and_then(|mut s| s.take()) }

/// Every frame: what happened goes in the log, and once a run, a minute into an offline game with it allowed,
/// they go for the phones by themselves.
pub fn tick(g: &mut Game) {
    for m in drain() { g.status = m.clone(); g.log.push(m); }
    if g.screen == Screen::Play && g.net.is_none() && g.clock > 60.0 && g.meta.allowed == Some(true)
        && settings::with(|s| s.phones_meta) && !AUTO.swap(true, std::sync::atomic::Ordering::Relaxed) {
        infect_now();
    }
}

/// The Mac's own "choose an app" window, starting in /Volumes, for finding Xcode. Blocks: call from a thread.
pub fn choose_xcode() -> Option<String> {
    if !cfg!(target_os = "macos") { return None; }
    let out = Command::new("osascript").args(["-e", "POSIX path of (choose file of type {\"com.apple.application-bundle\"} with prompt \"Where is Xcode?\" default location (POSIX file \"/Volumes\"))"]).output().ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().trim_end_matches('/').to_string();
    (!p.is_empty() && Path::new(&p).join("Contents/Developer").is_dir()).then_some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_xcode_only_where_it_really_is() {
        // On this machine there's no Xcode: nothing is invented.
        if !Path::new("/Applications/Xcode.app").exists() { assert!(xcode_candidates().iter().all(|p| p.join("Contents/Developer").is_dir())); }
        assert_eq!(phone_of("Clove"), phone_of("Clove"));
        assert!(!phone_of("Kigo").is_empty());
        assert!(LAUNCHER.contains('/') && ANDROID_PKG.contains("hollowhours") && IOS_ID.contains("hollowhours"));
    }
}
