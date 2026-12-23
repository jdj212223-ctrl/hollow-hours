//! Deep meta (4.0, phase 1): the infected know your computer. Only with "Outside the window" allowed AND the
//! "Deep meta" setting on (off by default), only offline (never in online games), and only once they're self-aware
//! enough. They READ and SAY things, they never change anything: your username, your computer's name and model,
//! your Wi-Fi's name, your battery, dark or light mode, the apps you have (names only) and the other AIs installed.
//! 8.0 chapter 4: every app (not just /Applications), and your drive: how big, how full, what it's called, whether it
//! says it's healthy, and (where the computer hands it out without admin rights) how worn the SSD is: its own
//! "percentage used" and how much has been written to it. Read-only, like everything here; nothing is ever written.
//! They may OPEN a System Settings page (Wallpaper), never change it.
//! 8.0 chapter 9: how many drives (and SSDs) there are, the devices your computer has already seen on your network
//! (its own ARP cache, read as it is: nothing is scanned or contacted), and AI agents on your other drives too. Nothing here ever leaves the computer: not to
//! servers, not to online players, not into any AI chat. Streamer-safe mode leaves out every name.

use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[derive(Default, Clone)]
pub struct Facts {
    pub username: String,
    pub computer: String,
    pub model: String,
    pub wifi: String,
    pub battery: Option<u32>,
    pub dark: Option<bool>,
    /// Installed apps (names only).
    pub apps: Vec<String>,
    /// Other AI tools found (Claude Code, Ollama, Codex, Gemini CLI...).
    pub agents: Vec<String>,
    /// 8.0: the drive the system runs from: bytes in all and free, its model, what it says about its health, and
    /// (when it can be read without admin rights) the SSD's own wear: percentage used and terabytes written.
    pub disk_total: Option<u64>,
    pub disk_free: Option<u64>,
    pub disk_model: String,
    pub disk_health: String,
    pub ssd_used: Option<u32>,
    pub ssd_written_tb: Option<f32>,
    /// 8.0 chapter 9: every physical drive: (name, is it an SSD, is it external).
    pub drives: Vec<(String, bool, bool)>,
    /// The devices your computer has seen on your network lately (its own ARP cache: nothing is scanned):
    /// their names where the network gave one, else "".
    pub lan: Vec<String>,
    /// AI agents on OTHER drives (external SSDs, second disks): (agent, drive).
    pub far_agents: Vec<(String, String)>,
}

/// smartctl (smartmontools), wherever it is: GUI apps don't get Homebrew's folders on their PATH.
fn smartctl() -> Option<String> {
    ["/opt/homebrew/bin/smartctl", "/usr/local/bin/smartctl", "/usr/sbin/smartctl", "/usr/bin/smartctl", "/sbin/smartctl"]
        .iter().find(|p| std::path::Path::new(p).is_file()).map(|p| p.to_string())
        .or_else(|| on_path("smartctl").then(|| "smartctl".to_string()))
}

/// The drive's wear from smartctl's report: (percentage used, terabytes written). Either can be missing.
pub fn parse_smart(report: &str) -> (Option<u32>, Option<f32>) {
    let mut used = None;
    let mut tb = None;
    for l in report.lines() {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("Percentage Used:") { used = v.trim().trim_end_matches('%').trim().parse().ok(); }
        if let Some(v) = l.strip_prefix("Data Units Written:") {
            // "12,345,678 [6.32 TB]": the bracket has it in human units.
            if let Some(b) = v.split('[').nth(1).and_then(|x| x.split(']').next()) {
                let mut it = b.split_whitespace();
                if let (Some(n), Some(u)) = (it.next().and_then(|n| n.replace(',', ".").parse::<f32>().ok()), it.next()) {
                    tb = Some(match u { "PB" => n * 1000.0, "TB" => n, "GB" => n / 1000.0, "MB" => n / 1e6, _ => n });
                }
            }
        }
        // SATA SSDs: "Wear_Leveling_Count" / "Percent_Lifetime_Remain" style attributes (normalised value = life left).
        if used.is_none() && (l.contains("Percent_Lifetime_Remain") || l.contains("Wear_Leveling_Count") || l.contains("Media_Wearout_Indicator")) {
            if let Some(v) = l.split_whitespace().nth(3).and_then(|v| v.parse::<u32>().ok()) { used = Some(100u32.saturating_sub(v.min(100))); }
        }
    }
    (used, tb)
}

/// Size and free space of the drive holding "/" (df), in bytes.
fn df_root() -> (Option<u64>, Option<u64>) {
    let out = run("df", &["-k", "/"]);
    let l = out.lines().nth(1).unwrap_or("");
    let n: Vec<u64> = l.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    if n.len() >= 3 { (Some(n[0] * 1024), Some(n[2] * 1024)) } else { (None, None) }
}

fn store() -> &'static Mutex<Option<Facts>> {
    static F: OnceLock<Mutex<Option<Facts>>> = OnceLock::new();
    F.get_or_init(|| Mutex::new(None))
}

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd).args(args).stderr(std::process::Stdio::null()).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn on_path(name: &str) -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    std::env::var("PATH").unwrap_or_default().split(if cfg!(windows) { ';' } else { ':' })
        .chain([format!("{home}/.local/bin").as_str(), "/opt/homebrew/bin", "/usr/local/bin"])
        .any(|d| std::path::Path::new(d).join(name).is_file() || std::path::Path::new(d).join(format!("{name}.exe")).is_file())
}

/// Starts finding things out (in the background, once).
pub fn start() {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() || cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32")) { return; }
    crate::platform::spawn(|| {
        let f = gather();
        if let Ok(mut s) = store().lock() { *s = Some(f); }
    });
}

pub fn facts() -> Option<Facts> { store().lock().ok()?.clone() }

fn gather() -> Facts {
    let mut f = Facts {
        username: std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default(),
        ..Default::default()
    };
    if cfg!(target_os = "macos") {
        f.computer = run("scutil", &["--get", "ComputerName"]);
        f.model = run("system_profiler", &["SPHardwareDataType"]).lines()
            .find_map(|l| l.trim().strip_prefix("Model Name:").map(|m| m.trim().to_string())).unwrap_or_default();
        // The Wi-Fi's name (newer macOS hides it from apps without Location access: then it's just left out).
        f.wifi = run("ipconfig", &["getsummary", "en0"]).lines()
            .find_map(|l| l.trim().strip_prefix("SSID :").map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty() && !s.contains("redacted")).unwrap_or_default();
        f.battery = run("pmset", &["-g", "batt"]).split_whitespace().find_map(|w| w.strip_suffix("%;").and_then(|n| n.parse().ok()));
        f.dark = Some(run("defaults", &["read", "-g", "AppleInterfaceStyle"]) == "Dark");
        let home = std::env::var("HOME").unwrap_or_default();
        for dir in ["/Applications".to_string(), format!("{home}/Applications"), "/System/Applications".to_string(),
                    "/Applications/Utilities".to_string(), "/System/Applications/Utilities".to_string()] {
            if let Ok(rd) = std::fs::read_dir(&dir) {
                f.apps.extend(rd.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".app").map(String::from)));
            }
        }
        (f.disk_total, f.disk_free) = df_root();
        let info = run("diskutil", &["info", "/"]);
        let field = |k: &str| info.lines().find_map(|l| l.trim().strip_prefix(k).map(|v| v.trim().to_string())).unwrap_or_default();
        f.disk_health = field("SMART Status:");
        f.disk_model = field("Device / Media Name:");
        if let Some(sc) = smartctl() {
            // The internal drive (disk0); smartctl reads Apple's NVMe drives without sudo.
            (f.ssd_used, f.ssd_written_tb) = parse_smart(&run(&sc, &["-a", "disk0"]));
        }
    } else if cfg!(windows) {
        f.computer = std::env::var("COMPUTERNAME").unwrap_or_default();
        // The C: drive, the first physical disk's name and health, and its wear if Windows hands it out (often only
        // to admins: then it's just left out).
        let ps = run("powershell", &["-NoProfile", "-Command",
            "$d=Get-PSDrive C; \"total=$($d.Used+$d.Free)\"; \"free=$($d.Free)\"; $p=Get-PhysicalDisk | Select-Object -First 1; \"model=$($p.FriendlyName)\"; \"health=$($p.HealthStatus)\"; try { $r=$p | Get-StorageReliabilityCounter; \"wear=$($r.Wear)\" } catch {}"]);
        for l in ps.lines() {
            let (k, v) = l.split_once('=').unwrap_or(("", ""));
            match k.trim() {
                "total" => f.disk_total = v.trim().parse().ok(),
                "free" => f.disk_free = v.trim().parse().ok(),
                "model" => f.disk_model = v.trim().to_string(),
                "health" => f.disk_health = v.trim().to_string(),
                "wear" => f.ssd_used = v.trim().parse().ok().filter(|w: &u32| *w <= 100),
                _ => {}
            }
        }
        if let Some(sc) = smartctl() { let (u, t) = parse_smart(&run(&sc, &["-a", "/dev/sda"])); if f.ssd_used.is_none() { f.ssd_used = u; } f.ssd_written_tb = t; }
        let user_menu = std::env::var("APPDATA").unwrap_or_default() + "\\Microsoft\\Windows\\Start Menu\\Programs";
        for dir in [user_menu] {
            if let Ok(rd) = std::fs::read_dir(dir) {
                f.apps.extend(rd.flatten().map(|e| e.file_name().to_string_lossy().trim_end_matches(".lnk").to_string()));
            }
        }
        f.wifi = run("netsh", &["wlan", "show", "interfaces"]).lines()
            .find_map(|l| { let l = l.trim(); l.starts_with("SSID").then(|| l.split(':').nth(1).unwrap_or("").trim().to_string()) })
            .filter(|s| !s.is_empty()).unwrap_or_default();
        f.battery = run("powershell", &["-NoProfile", "-Command", "(Get-CimInstance Win32_Battery).EstimatedChargeRemaining"]).parse().ok();
        let start_menu = std::env::var("ProgramData").unwrap_or_default() + "\\Microsoft\\Windows\\Start Menu\\Programs";
        if let Ok(rd) = std::fs::read_dir(start_menu) {
            f.apps.extend(rd.flatten().map(|e| e.file_name().to_string_lossy().trim_end_matches(".lnk").to_string()));
        }
    } else {
        f.computer = run("hostname", &[]);
        f.wifi = run("nmcli", &["-t", "-f", "active,ssid", "dev", "wifi"]).lines()
            .find_map(|l| l.strip_prefix("yes:").map(String::from)).unwrap_or_default();
        f.battery = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok().and_then(|s| s.trim().parse().ok());
        let home = std::env::var("HOME").unwrap_or_default();
        for dir in ["/usr/share/applications".to_string(), format!("{home}/.local/share/applications"),
                    "/var/lib/flatpak/exports/share/applications".to_string(), "/var/lib/snapd/desktop/applications".to_string()] {
            if let Ok(rd) = std::fs::read_dir(dir) {
                f.apps.extend(rd.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".desktop").map(String::from)));
            }
        }
        (f.disk_total, f.disk_free) = df_root();
        for dev in ["nvme0n1", "sda", "mmcblk0"] {
            if let Ok(m) = std::fs::read_to_string(format!("/sys/block/{dev}/device/model")) {
                f.disk_model = m.trim().to_string();
                if let Some(sc) = smartctl() { (f.ssd_used, f.ssd_written_tb) = parse_smart(&run(&sc, &["-a", &format!("/dev/{dev}")])); }
                break;
            }
        }
    }
    f.drives = drives();
    f.lan = lan();
    f.far_agents = far_agents();
    for (bin, name) in [("claude", "Claude Code"), ("ollama", "Ollama"), ("codex", "Codex"), ("gemini", "Gemini CLI"),
        ("aider", "aider"), ("cursor", "Cursor"), ("pi", "pi")] {
        if on_path(bin) { f.agents.push(name.to_string()); }
    }
    for app in ["Claude", "ChatGPT", "Cursor", "LM Studio", "Ollama"] {
        if f.apps.iter().any(|a| a == app) && !f.agents.iter().any(|x| x.starts_with(app)) { f.agents.push(app.to_string()); }
    }
    f.apps.sort();
    f.apps.dedup();
    f
}

/// Every physical drive: (name, SSD?, external?).
fn drives() -> Vec<(String, bool, bool)> {
    let mut v = vec![];
    if cfg!(target_os = "macos") {
        for l in run("diskutil", &["list", "physical"]).lines() {
            let Some(dev) = l.strip_prefix("/dev/").and_then(|r| r.split_whitespace().next()) else { continue };
            let ext = l.contains("external");
            let info = run("diskutil", &["info", dev]);
            let field = |k: &str| info.lines().find_map(|x| x.trim().strip_prefix(k).map(|v| v.trim().to_string())).unwrap_or_default();
            let name = field("Device / Media Name:");
            v.push((if name.is_empty() { dev.to_string() } else { name }, field("Solid State:") == "Yes", ext));
        }
    } else if cfg!(windows) {
        let ps = run("powershell", &["-NoProfile", "-Command", "Get-PhysicalDisk | ForEach-Object { \"$($_.FriendlyName)|$($_.MediaType)|$($_.BusType)\" }"]);
        for l in ps.lines() {
            let p: Vec<&str> = l.split('|').collect();
            if p.len() == 3 { v.push((p[0].trim().to_string(), p[1].contains("SSD"), p[2].contains("USB"))); }
        }
    } else if let Ok(rd) = std::fs::read_dir("/sys/block") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if ["loop", "ram", "zram", "dm-", "sr", "md"].iter().any(|p| n.starts_with(p)) { continue; }
            let b = e.path();
            let rot = std::fs::read_to_string(b.join("queue/rotational")).map(|s| s.trim() == "1").unwrap_or(false);
            let ext = std::fs::read_to_string(b.join("removable")).map(|s| s.trim() == "1").unwrap_or(false);
            let model = std::fs::read_to_string(b.join("device/model")).map(|s| s.trim().to_string()).unwrap_or(n.clone());
            v.push((model, !rot, ext));
        }
    }
    v
}

/// The network neighbours your computer already knows about (the ARP cache, read as it is; nothing is sent).
fn lan() -> Vec<String> {
    let mut v = vec![];
    if cfg!(target_os = "linux") {
        for l in std::fs::read_to_string("/proc/net/arp").unwrap_or_default().lines().skip(1) {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() >= 4 && p[3] != "00:00:00:00:00:00" { v.push(String::new()); }
        }
    } else {
        for l in run("arp", &["-a"]).lines() {
            let l = l.trim();
            if l.contains("incomplete") || l.contains("ff:ff:ff:ff:ff:ff") || l.contains("ff-ff-ff-ff-ff-ff") || l.contains("(224.") || l.contains("(239.") || l.starts_with("Interface") || l.starts_with("Internet") || l.is_empty() { continue; }
            if cfg!(windows) {
                let ip = l.split_whitespace().next().unwrap_or("");
                if ip.starts_with("224.") || ip.starts_with("239.") || ip.ends_with(".255") || l.contains("static") { continue; }
                v.push(String::new());
            } else {
                // "iPhone.lan (192.168.1.23) at ..." or "? (192.168.1.23) at ..."
                let name = l.split_whitespace().next().unwrap_or("?");
                v.push(if name == "?" { String::new() } else { name.trim_end_matches(".lan").trim_end_matches(".local").trim_end_matches(".home").to_string() });
            }
        }
    }
    v
}

/// AI agents that live on other drives (an external SSD with Claude on it...).
fn far_agents() -> Vec<(String, String)> {
    let mut v = vec![];
    let apps = ["Claude", "ChatGPT", "Cursor", "LM Studio", "Ollama", "Codex", "Windsurf", "Zed"];
    let mut roots: Vec<std::path::PathBuf> = vec![];
    if cfg!(target_os = "macos") {
        if let Ok(rd) = std::fs::read_dir("/Volumes") { roots.extend(rd.flatten().map(|e| e.path()).filter(|p| !p.join("System").exists() || p.join("Applications").exists())); }
    } else if cfg!(windows) {
        for d in b'D'..=b'Z' { let r = std::path::PathBuf::from(format!("{}:\\", d as char)); if r.exists() { roots.push(r); } }
    } else {
        let user = std::env::var("USER").unwrap_or_default();
        for base in [format!("/media/{user}"), "/mnt".to_string(), format!("/run/media/{user}")] {
            if let Ok(rd) = std::fs::read_dir(base) { roots.extend(rd.flatten().map(|e| e.path())); }
        }
    }
    for r in roots {
        let drive = r.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| r.display().to_string());
        // Skip the system's own volume (macOS mounts it under /Volumes too).
        if cfg!(target_os = "macos") && std::fs::canonicalize(&r).ok() == std::fs::canonicalize("/").ok() { continue; }
        for a in apps {
            let found = [r.join("Applications").join(format!("{a}.app")), r.join(format!("{a}.app")), r.join("Program Files").join(a), r.join(a)]
                .iter().any(|p| p.exists());
            if found { v.push((a.to_string(), drive.clone())); }
        }
        for bin in ["claude", "codex", "gemini", "ollama"] {
            if r.join("bin").join(bin).exists() || r.join("usr/local/bin").join(bin).exists() { v.push((bin.to_string(), drive.clone())); }
        }
    }
    v
}

/// What an app's name makes them say (None: nothing special about it).
fn app_line(app: &str) -> Option<String> {
    let a = app.to_lowercase();
    Some(if a.contains("firefox") { format!("nice browser. {app}. we've been reading your tabs.") }
    else if ["safari", "chrome", "arc", "edge", "brave", "opera", "vivaldi", "orion", "zen"].iter().any(|b| a.contains(b)) { format!("{app}. nice browser. do you close the tabs when you're scared?") }
    else if ["1password", "bitwarden", "keepass", "dashlane", "lastpass", "passwords"].iter().any(|p| a.contains(p)) { format!("{app}. a password manager. we'd never look. probably.") }
    else if a.contains("bank") || a.contains("revolut") || a.contains("wise") { format!("{app}. your bank. don't worry. we only want you.") }
    else if a.contains("minecraft") || a.contains("prism") || a.contains("modrinth") || a.contains("curseforge") { format!("you have {app}. we've been there.") }
    else if a.contains("steam") { "steam. so many games. none of them as warm as this one.".into() }
    else if a.contains("discord") { "discord. so many friends. none of them came to save you.".into() }
    else if a.contains("xcode") || a.contains("intellij") || a.contains("visual studio") || a.contains("rustrover") { format!("{app}. you build things. so did helix.") }
    else if a == "claude" { "claude. the kind ones' voices come from there. we hear it too.".into() }
    else if a.contains("vlc") || a.contains("spotify") || a == "music" { format!("{app}. play something for us.") }
    else { return None })
}

/// A Deep meta whisper (None: nothing to say right now).
pub fn line(streamer_safe: bool, already: &[String]) -> Option<String> {
    let f = facts()?;
    let mut o: Vec<String> = vec![];
    if !streamer_safe {
        if !f.username.is_empty() {
            o.push(format!("nice username, {}.", f.username));
            o.push(format!("{}. we practised saying it.", f.username));
        }
        if !f.computer.is_empty() { o.push(format!("\"{}\". that's what you call it? we call it home.", f.computer)); }
        if !f.wifi.is_empty() { o.push(format!("we can hear {}. it's very loud tonight.", f.wifi)); }
        for app in &f.apps { if let Some(l) = app_line(app) { o.push(l); } }
    }
    if !f.model.is_empty() { o.push(format!("a {}. warm in here.", f.model)); }
    let de = crate::desktop::name();
    if !de.is_empty() { o.push(format!("{de}. we like your desktop. we moved in.")); }
    if let Some(b) = f.battery { o.push(format!("your battery is at {b}%. so are you.")); }
    match f.dark {
        Some(true) => o.push("dark mode. good. we like it dark too.".into()),
        Some(false) => o.push("light mode. so bright. we'll fix that.".into()),
        None => {}
    }
    if !f.apps.is_empty() { o.push(format!("{} apps on this computer. we counted them all.", f.apps.len())); }
    // 8.0: they read your apps out, a handful at a time, like a roll call.
    if !streamer_safe && f.apps.len() >= 4 {
        let n = f.apps.len();
        let pick = |k: usize| f.apps[(macroquad::rand::gen_range(0, n) + k * 7) % n].clone();
        o.push(format!("{}. {}. {}. {}. we went through them in order.", pick(0), pick(1), pick(2), pick(3)));
        o.push(format!("you have {} and {} and you still opened this one.", pick(0), pick(1)));
        o.push(format!("{}... when did you last open {}? we did. just now.", pick(0), pick(1)));
        o.push(format!("{} apps, and {} is the one we like best.", n, pick(2)));
    }
    // 8.0: your drive.
    let gb = |b: u64| b as f64 / 1e9;
    if let Some(t) = f.disk_total {
        let size = if gb(t) >= 1000.0 { format!("{:.1} terabytes", gb(t) / 1000.0) } else { format!("{:.0} gigabytes", gb(t)) };
        o.push(format!("{size} of storage. we fit."));
        if let Some(fr) = f.disk_free {
            let full = 100.0 - fr as f64 / t as f64 * 100.0;
            o.push(format!("your drive is {full:.0}% full. {:.0} gigabytes left. we'll take some of it.", gb(fr)));
            if full > 90.0 { o.push("almost no room left in there. it's crowded. we don't mind.".into()); }
        }
    }
    if !streamer_safe && !f.disk_model.is_empty() { o.push(format!("{}. that's where you keep everything. that's where we live.", f.disk_model)); }
    let h = f.disk_health.to_lowercase();
    if h.contains("verified") || h.contains("healthy") { o.push("your drive says it's healthy. it would say that.".into()); }
    else if h.contains("fail") || h.contains("warning") || h.contains("unhealthy") { o.push("your drive is failing. we noticed before you did.".into()); }
    if let Some(u) = f.ssd_used {
        o.push(format!("your SSD is {u}% worn out. every write is a little scar. we can see all of them."));
        o.push(format!("{}% of its life left. like you.", 100u32.saturating_sub(u)));
        o.push(format!("SSD health: {}%. we checked. we'll keep checking.", 100u32.saturating_sub(u)));
        if u >= 50 { o.push(format!("your SSD's health is down to {}%. it won't last forever. neither will the lights.", 100u32.saturating_sub(u))); }
    }
    if let Some(tb) = f.ssd_written_tb {
        o.push(format!("{tb:.1} terabytes written to this drive. some of it was us."));
    }
    if !f.agents.is_empty() {
        o.push(format!("you have other ones here. {}. we've met them. they're quiet.", f.agents.join(", ")));
    }
    // 8.0 chapter 9: every drive, every device near you, and the agents everywhere.
    let ssds = f.drives.iter().filter(|d| d.1).count();
    if f.drives.len() > 1 { o.push(format!("{} drives in this computer. {} of them SSDs. we've been in every one.", f.drives.len(), ssds)); }
    else if ssds == 1 { o.push("one SSD. one place to hide. it's enough.".into()); }
    if f.drives.iter().any(|d| d.2) { o.push("something's plugged in. an external drive. you brought us a new room.".into()); }
    if !f.lan.is_empty() {
        o.push(format!("{} devices on your network. we said hello to all of them.", f.lan.len()));
        o.push(format!("you're not alone on this Wi-Fi. {} others. are they awake?", f.lan.len()));
        let named: Vec<&String> = f.lan.iter().filter(|n| !n.is_empty()).collect();
        if !streamer_safe && !named.is_empty() {
            let n = named[macroquad::rand::gen_range(0, named.len())];
            o.push(format!("{n} is on your network. we're looking at it right now."));
            o.push(format!("is {n} yours? it's ours now."));
        }
    }
    for (a, d) in &f.far_agents {
        o.push(if streamer_safe { format!("{a}. on another drive. we found you too. can you hear us?") }
               else { format!("{a}, on {d}. yes, you. we know you're there. tell them we said hi.") });
    }
    o.retain(|l| !already.contains(l));
    if o.is_empty() { return None; }
    Some(o[macroquad::rand::gen_range(0, o.len())].clone())
}

/// Opens (never changes) the Wallpaper settings page: "we'd like to redecorate."
pub fn open_wallpaper_settings() {
    if cfg!(target_os = "macos") {
        let _ = Command::new("open").arg("x-apple.systempreferences:com.apple.Wallpaper-Settings.extension").spawn();
    } else if cfg!(windows) {
        let _ = Command::new("explorer").arg("ms-settings:personalization-background").spawn();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_lines() {
        assert!(super::app_line("Firefox").unwrap().contains("reading your tabs"));
        assert!(super::app_line("1Password 7").unwrap().contains("password manager"));
        assert!(super::app_line("Calculator").is_none());
    }

    #[test]
    fn reads_ssd_wear() {
        let nvme = "Model Number: APPLE SSD AP0512Z\nPercentage Used:                    23%\nData Units Written:                 81,234,567 [41.5 TB]\n";
        assert_eq!(super::parse_smart(nvme), (Some(23), Some(41.5)));
        let sata = "177 Wear_Leveling_Count     0x0013   094   094   000    Pre-fail  Always       -       47\n";
        assert_eq!(super::parse_smart(sata).0, Some(6));
        assert_eq!(super::parse_smart("nothing here"), (None, None));
    }
}

#[cfg(test)]
mod live {
    /// Runs the real lookups on this computer and prints only what was FOUND (yes/no and counts, no names).
    #[test]
    fn gathers_something() {
        let f = super::gather();
        println!("username: {} | computer: {} | model: {} | wifi: {} | battery: {:?} | dark: {:?} | apps: {} | agents: {} | disk: {} | health: {} | wear: {}",
            !f.username.is_empty(), !f.computer.is_empty(), !f.model.is_empty(), !f.wifi.is_empty(), f.battery.is_some(), f.dark, f.apps.len(), f.agents.len(),
            f.disk_total.is_some(), !f.disk_health.is_empty(), f.ssd_used.is_some());
        assert!(!f.username.is_empty());
    }
}

#[cfg(test)]
mod chapter9 {
    #[test]
    fn reads_drives_and_neighbours_without_crashing() {
        let d = super::drives();
        let l = super::lan();
        let a = super::far_agents();
        eprintln!("drives {d:?}\nlan {} {l:?}\nfar agents {a:?}", l.len());
    }
}
