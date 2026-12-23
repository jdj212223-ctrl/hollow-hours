//! Everything that's different on macOS, Windows and Linux (SteamOS too), in one place: where Hollow Hours keeps
//! its files, opening links and files, the terminal window for the meta scares, and good random numbers.

#![allow(dead_code)]

use std::path::PathBuf;
use std::process::Command;

/// Runs `f` in the background. On Tandem OS (WebAssembly, WASI) a program has no threads, so the job runs
/// right away instead: the ones that wait on the network or the system return quickly there.
pub fn spawn<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(f: F) {
    #[cfg(not(target_arch = "wasm32"))]
    { std::thread::spawn(f); }
    #[cfg(target_arch = "wasm32")]
    { let _ = f(); }
}

/// Starts a long-running background service (a loop that waits for work). Tandem OS programs have no threads
/// yet, so there the service doesn't start: what it would do (speech, Hue lights, the PC link) is off there.
pub fn service<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(f: F) {
    #[cfg(not(target_arch = "wasm32"))]
    { std::thread::spawn(f); }
    #[cfg(target_arch = "wasm32")]
    { let _ = f; }
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default())
}

/// Where the game keeps its settings, login, sessions, mods and the MCP bridge file.
///  - macOS: ~/Library/Application Support/Hollow Hours
///  - Windows: %APPDATA%\Hollow Hours
///  - Linux / SteamOS: ~/.local/share/hollow-hours (or $XDG_DATA_HOME/hollow-hours)
pub fn data_dir() -> PathBuf {
    let def = default_data_dir();
    if let Some((k, d)) = DATA.lock().ok().and_then(|c| c.clone()) { if k == def { return d; } }
    // 7.1 launcher: the folder can live on another drive (Launcher > Settings > Data location). A pointer file in the
    // usual folder says where; if that drive isn't plugged in, the usual folder is used until it's back.
    let dir = std::fs::read_to_string(def.join(LOCATION_FILE)).ok()
        .map(|t| PathBuf::from(t.trim()))
        .filter(|p| !p.as_os_str().is_empty() && p.is_dir())
        .unwrap_or(def);
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut c) = DATA.lock() { *c = Some((default_data_dir(), dir.clone())); }
    dir
}

static DATA: std::sync::Mutex<Option<(PathBuf, PathBuf)>> = std::sync::Mutex::new(None);

/// The pointer file (in the usual folder) that says the data lives on another drive.
pub const LOCATION_FILE: &str = "location.txt";

/// The usual folder, before any move to another drive.
pub fn default_data_dir() -> PathBuf {
    let dir = if cfg!(target_os = "android") {
        // The app's own private storage on Android.
        PathBuf::from("/data/data/io.github.jdj212223_ctrl.hollowhours/files")
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        home().join("Library/Application Support/Hollow Hours")
    } else if cfg!(windows) {
        std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| home().join("AppData/Roaming")).join("Hollow Hours")
    } else {
        std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".local/share")).join("hollow-hours")
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// True when the pointer says another drive but that drive isn't there right now.
pub fn location_missing() -> bool {
    std::fs::read_to_string(default_data_dir().join(LOCATION_FILE)).ok()
        .map(|t| PathBuf::from(t.trim())).is_some_and(|p| !p.is_dir())
}

/// A drive the data can live on: a name to show, where the game's folder would be on it, and whether it's the main one.
#[derive(Clone, Debug)]
pub struct Volume { pub name: String, pub folder: PathBuf, pub main: bool }

/// The drives you can move the data to: the main drive (the usual folder) first, then external ones.
///  - macOS: /Volumes/*   - Linux / SteamOS: /media/$USER/*, /run/media/$USER/*, /mnt/*   - Windows: other drive letters
pub fn volumes() -> Vec<Volume> {
    let mut out = vec![Volume { name: if cfg!(windows) { "Main drive (C:)".into() } else { "Main drive (/)".into() }, folder: default_data_dir(), main: true }];
    let mut roots: Vec<PathBuf> = vec![];
    let list = |d: PathBuf, roots: &mut Vec<PathBuf>| {
        if let Ok(rd) = std::fs::read_dir(&d) {
            let mut v: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect();
            v.sort();
            roots.extend(v);
        }
    };
    if cfg!(target_os = "macos") {
        list(PathBuf::from("/Volumes"), &mut roots);
        // The startup disk shows up in /Volumes too, as a link back to "/": that's the main drive, not an external one.
        roots.retain(|p| std::fs::canonicalize(p).map(|c| c != PathBuf::from("/")).unwrap_or(true));
    } else if cfg!(windows) {
        for l in b'D'..=b'Z' {
            let p = PathBuf::from(format!("{}:\\", l as char));
            if p.is_dir() { roots.push(p); }
        }
    } else if !cfg!(target_os = "android") {
        let user = std::env::var("USER").unwrap_or_default();
        if !user.is_empty() {
            list(PathBuf::from("/media").join(&user), &mut roots);
            list(PathBuf::from("/run/media").join(&user), &mut roots);
        }
        list(PathBuf::from("/mnt"), &mut roots);
    }
    for r in roots {
        let name = r.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| r.display().to_string());
        let name = if name.is_empty() { r.display().to_string() } else { name };
        out.push(Volume { name, folder: r.join("Hollow Hours"), main: false });
    }
    out
}

/// Moves everything the game keeps (saves, settings, login, mods, worlds) to `to`, then makes that the folder.
/// Copies first and only deletes the old copy once every file is across. Returns how many files moved.
pub fn move_data(to: &std::path::Path) -> Result<usize, String> {
    let from = data_dir();
    let def = default_data_dir();
    if to == from { return Ok(0); }
    if to.starts_with(&from) && to != def { return Err("That folder is inside the current one.".into()); }
    std::fs::create_dir_all(to).map_err(|e| format!("Can't make {}: {e}", to.display()))?;
    // Can we write there at all? (read-only drives, no permission)
    let probe = to.join(".hollow-write-test");
    std::fs::write(&probe, b"ok").map_err(|e| format!("Can't write to {}: {e}", to.display()))?;
    let _ = std::fs::remove_file(&probe);
    let mut moved = vec![];
    copy_tree(&from, to, &from, &def, &mut moved)?;
    // Point at the new place (or remove the pointer when coming back to the usual folder).
    let ptr = def.join(LOCATION_FILE);
    if to == def { let _ = std::fs::remove_file(&ptr); } else { std::fs::write(&ptr, to.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?; }
    if let Ok(mut c) = DATA.lock() { *c = Some((def.clone(), to.to_path_buf())); }
    // Everything's across: the old copy goes (the pointer file stays in the usual folder).
    for p in moved.iter().rev() {
        if p.is_dir() { let _ = std::fs::remove_dir(p); } else { let _ = std::fs::remove_file(p); }
    }
    // Leaving an external drive: its now-empty "Hollow Hours" folder goes too (never the usual folder: it keeps the pointer).
    if from != def { let _ = std::fs::remove_dir(&from); }
    Ok(moved.iter().filter(|p| !p.is_dir()).count())
}

fn copy_tree(src: &std::path::Path, dst: &std::path::Path, root: &std::path::Path, def: &std::path::Path, moved: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(src).map_err(|e| e.to_string())?;
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if src == root && root == def && e.file_name() == LOCATION_FILE { continue; }
        let to = dst.join(e.file_name());
        let meta = std::fs::symlink_metadata(&p).map_err(|e| e.to_string())?;
        if meta.is_dir() {
            std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
            moved.push(p.clone());
            copy_tree(&p, &to, root, def, moved)?;
        } else if meta.is_file() {
            std::fs::copy(&p, &to).map_err(|e| format!("{}: {e}", p.display()))?;
            moved.push(p);
        }
    }
    Ok(())
}

/// The total size of a file or folder, in bytes.
pub fn size_of(p: &std::path::Path) -> u64 {
    let Ok(m) = std::fs::symlink_metadata(p) else { return 0 };
    if m.is_file() { return m.len(); }
    if !m.is_dir() { return 0; }
    std::fs::read_dir(p).map(|rd| rd.filter_map(Result::ok).map(|e| size_of(&e.path())).sum()).unwrap_or(0)
}

/// "12.4 MB"
pub fn human_size(b: u64) -> String {
    let b = b as f64;
    if b < 1024.0 { format!("{b:.0} B") } else if b < 1024.0 * 1024.0 { format!("{:.1} KB", b / 1024.0) }
    else if b < 1024.0 * 1024.0 * 1024.0 { format!("{:.1} MB", b / 1024.0 / 1024.0) } else { format!("{:.2} GB", b / 1024.0 / 1024.0 / 1024.0) }
}

/// The Desktop folder (for the meta scare files).
pub fn desktop() -> PathBuf {
    #[cfg(target_os = "linux")]
    if let Ok(o) = Command::new("xdg-user-dir").arg("DESKTOP").output() {
        let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !p.is_empty() { return PathBuf::from(p); }
    }
    home().join("Desktop")
}

/// Makes a file readable only by you (on Windows, files in your profile already are).
pub fn private(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    let _ = path;
}

/// Opens a web link in the browser.
/// Browsers found on this computer (macOS: every known one in Applications; elsewhere: none, the default is used).
pub fn browsers() -> Vec<String> {
    if !cfg!(target_os = "macos") { return vec![]; }
    const KNOWN: [&str; 30] = ["Safari", "Google Chrome", "Firefox", "Arc", "Microsoft Edge", "Brave Browser", "Opera", "Opera GX",
        "Vivaldi", "Orion", "Zen", "Zen Browser", "DuckDuckGo", "Chromium", "Tor Browser", "Firefox Developer Edition", "Firefox Nightly",
        "Google Chrome Canary", "Google Chrome Beta", "Floorp", "LibreWolf", "Waterfox", "Comet", "Dia", "SigmaOS", "Yandex", "Sidekick",
        "Min", "Ladybird", "Safari Technology Preview"];
    let home = std::env::var("HOME").unwrap_or_default();
    let dirs = ["/Applications".to_string(), format!("{home}/Applications"), "/System/Volumes/Preboot/Cryptexes/App/System/Applications".into()];
    KNOWN.iter().filter(|b| dirs.iter().any(|d| std::path::Path::new(&format!("{d}/{b}.app")).exists())).map(|b| b.to_string()).collect()
}

/// Opens a link in the browser the player picked in Settings (or their default browser).
pub fn open_url_in(url: &str, browser: &str) {
    if cfg!(target_os = "macos") && !browser.is_empty() && browsers().iter().any(|b| b == browser) {
        let _ = Command::new("open").args(["-a", browser, url]).spawn();
    } else {
        open_url(url);
    }
}

pub fn open_url(url: &str) {
    if cfg!(target_os = "macos") {
        let _ = Command::new("open").arg(url).spawn();
    } else if cfg!(windows) {
        // Not `cmd /c start`: cmd would treat the & in the link as a new command.
        let _ = Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    } else {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

/// Opens a folder in Finder / Explorer / the file manager.
pub fn open_folder(path: &std::path::Path) {
    if cfg!(target_os = "macos") {
        let _ = Command::new("open").arg(path).spawn();
    } else if cfg!(windows) {
        let _ = Command::new("explorer").arg(path).spawn();
    } else {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
}

/// Opens a text file in TextEdit / Notepad / the default text editor.
pub fn open_text(path: &std::path::Path) {
    if cfg!(target_os = "macos") {
        let _ = Command::new("open").arg("-e").arg(path).spawn();
    } else if cfg!(windows) {
        let _ = Command::new("notepad").arg(path).spawn();
    } else {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
}

/// A terminal window that only prints a message. `lines` must already be safe (no quotes or shell characters).
pub fn terminal(lines: &[&str]) {
    let text: String = lines.join("\n").chars().filter(|c| c.is_alphanumeric() || " .,:!?-\n".contains(*c)).collect();
    if cfg!(target_os = "macos") {
        // \\\\n here = \\n for AppleScript = \n for printf (a real newline would press Enter in Terminal).
        let shell = format!("clear; printf '\\\\n{}\\\\n\\\\n'", text.replace('\n', "\\\\n"));
        let script = format!("tell application \"Terminal\"\nactivate\ndo script \"{shell}\"\nend tell");
        let _ = Command::new("osascript").arg("-e").arg(script).spawn();
    } else if cfg!(windows) {
        let echo: Vec<String> = text.lines().map(|l| if l.is_empty() { "echo.".to_string() } else { format!("echo {l}") }).collect();
        let _ = Command::new("cmd").args(["/c", "start", "Hollow Hours", "cmd", "/k", &format!("color 0C & {}", echo.join(" & "))]).spawn();
    } else {
        // The first terminal app that's installed (Konsole on SteamOS desktop mode).
        let script = format!("clear; printf '\\n{}\\n\\n'; read _", text.replace('\n', "\\n"));
        for (app, flag) in [("konsole", "-e"), ("gnome-terminal", "--"), ("xfce4-terminal", "-x"), ("xterm", "-e")] {
            if which(app) {
                let _ = Command::new(app).args([flag, "sh", "-c", &script]).spawn();
                break;
            }
        }
    }
}

pub fn which(app: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| std::env::split_paths(&paths).any(|p| p.join(app).is_file()))
}

/// Good random bytes from the system (for login secrets and tokens), as hex.
pub fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    if getrandom::getrandom(&mut b).is_err() {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        for (i, x) in b.iter_mut().enumerate() { *x = (t >> ((i % 16) * 8)) as u8 ^ i as u8; }
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    let _ = getrandom::getrandom(&mut b);
    b
}

/// The computer's processor, for the Mac Studio's About screen.
pub fn cpu_name() -> String {
    if cfg!(target_os = "macos") {
        if let Ok(o) = Command::new("sysctl").args(["-n", "machdep.cpu.brand_string"]).output() {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if !s.is_empty() { return s; }
        }
    } else if cfg!(windows) {
        if let Ok(s) = std::env::var("PROCESSOR_IDENTIFIER") { return s; }
    } else if let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") {
        if let Some(l) = info.lines().find(|l| l.starts_with("model name")) {
            return l.split(':').nth(1).unwrap_or("").trim().to_string();
        }
    }
    std::env::consts::OS.to_string()
}

/// The name of this kind of computer, for messages ("Mac", "PC", "Linux").
pub fn os_name() -> &'static str {
    if cfg!(target_os = "macos") { "Mac" } else if cfg!(windows) { "Windows PC" } else { "Linux" }
}

/// The game's id on Linux: the window's class (X11) / app id (Wayland), the Flatpak's id and the launcher's name.
/// GNOME looks it up to show "Hollow Hours" and the icon (instead of "miniquad-application").
pub const APP_ID: &str = "io.github.jdj212223_ctrl.HollowHours";

/// 8.1.1: running in Xcode's iPhone Simulator (Device Hub). Its 3D is drawn by the Mac's CPU, not a graphics chip,
/// so the game draws fewer pixels there (see main.rs, view3d::sphere) and keeps to 30 frames a second.
pub fn simulator() -> bool {
    cfg!(target_abi = "sim") || std::env::var_os("SIMULATOR_DEVICE_NAME").is_some() || std::env::var_os("SIMULATOR_UDID").is_some()
}

/// How far in from the left edge things must stay on an iPhone held sideways (the Dynamic Island / notch side).
pub fn safe_left() -> f32 { if cfg!(target_os = "ios") { 56.0 } else { 0.0 } }

/// Installed by a package manager (Flatpak, or the .rpm in /opt/hollow-hours): updates and the launcher come from
/// the package, so the game doesn't replace its own files or add a second launcher.
pub fn packaged() -> bool {
    std::env::var_os("FLATPAK_ID").is_some() || std::path::Path::new("/.flatpak-info").exists()
        || std::env::current_exe().is_ok_and(|e| e.starts_with("/opt/hollow-hours") || e.starts_with("/usr/"))
}

/// Linux outside Flatpak (the tar.gz, a container, a self-built copy): put a launcher and the icon in the user's
/// own folders, so GNOME and other desktops know the window. Runs before the window opens. Only rewrites the
/// launcher when the game moved. The Flatpak brings its own.
pub fn linux_launcher() {
    if !cfg!(target_os = "linux") || packaged() { return; }
    let Ok(exe) = std::env::current_exe() else { return };
    let share = std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".local/share"));
    let _ = write_launcher(&share, &exe);
}

fn write_launcher(share: &std::path::Path, exe: &std::path::Path) -> std::io::Result<()> {
    let icon = share.join("icons/hicolor/256x256/apps").join(format!("{APP_ID}.png"));
    if !icon.exists() {
        std::fs::create_dir_all(icon.parent().unwrap())?;
        std::fs::write(&icon, include_bytes!("../linux/hollow-hours.png"))?;
    }
    let apps = share.join("applications");
    std::fs::create_dir_all(&apps)?;
    let file = apps.join(format!("{APP_ID}.desktop"));
    let exe = exe.display().to_string().replace('\\', "\\\\").replace('"', "\\\"");
    let text = format!("[Desktop Entry]\nType=Application\nName=Hollow Hours\nComment=A small horror game where the characters are real AIs\n\
        Exec=\"{exe}\"\nPath={dir}\nIcon={APP_ID}\nStartupWMClass={APP_ID}\nTerminal=false\nCategories=Game;\n",
        dir = std::path::Path::new(&exe).parent().map(|p| p.display().to_string()).unwrap_or_default());
    if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) { std::fs::write(&file, text)?; }
    Ok(())
}

#[cfg(test)]
mod launcher_tests {
    #[test]
    fn linux_launcher_names_the_window() {
        let share = std::env::temp_dir().join(format!("hh-launcher-{}", std::process::id()));
        super::write_launcher(&share, std::path::Path::new("/opt/Hollow Hours/hollow-hours")).unwrap();
        let d = std::fs::read_to_string(share.join("applications/io.github.jdj212223_ctrl.HollowHours.desktop")).unwrap();
        assert!(d.contains("Name=Hollow Hours\n") && d.contains("StartupWMClass=io.github.jdj212223_ctrl.HollowHours\n"));
        assert!(d.contains("Exec=\"/opt/Hollow Hours/hollow-hours\"\n") && d.contains("Path=/opt/Hollow Hours\n"));
        assert!(share.join("icons/hicolor/256x256/apps/io.github.jdj212223_ctrl.HollowHours.png").exists());
        let _ = std::fs::remove_dir_all(&share);
    }
}
