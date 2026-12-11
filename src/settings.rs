//! Settings (O on the title, or the pause menu): sound, voice chat, the web and meta, Hue lights, keys, Minecraft.
//! Saved in settings.json in the game's data folder.
//!  - Voice chat is OFF until you turn your microphone on yourself.
//!  - 5.0: there are no accessibility or flashing-light settings any more. The game is always the full thing:
//!    flashing lights, strobing jumpscares, screen shake and head bob are always ON (see `FULL`).

use super::*;
use std::cell::RefCell;

/// Actions you can rebind: (name, the key the game checks for).
pub const ACTIONS: [(&str, KeyCode); 20] = [
    ("Walk forward", KeyCode::W), ("Walk back", KeyCode::S), ("Walk left", KeyCode::A), ("Walk right", KeyCode::D),
    ("Sprint", KeyCode::Space), ("Sneak", KeyCode::LeftShift), ("Hide", KeyCode::H), ("Use / talk", KeyCode::E),
    ("Hit", KeyCode::F), ("Kick", KeyCode::G), ("Drone", KeyCode::Q), ("2D / 3D map", KeyCode::Tab),
    ("Voice chat (hold)", KeyCode::V), ("Radio (hold)", KeyCode::R), ("PANIC", KeyCode::P), ("Sound on/off", KeyCode::M),
    ("Disguise", KeyCode::Z), ("Antidote", KeyCode::C), ("Breathe", KeyCode::B), ("Slide", KeyCode::LeftControl),
];

/// Keys you can bind (Escape always stays Escape).
const KEYS: [KeyCode; 73] = [
    KeyCode::A, KeyCode::B, KeyCode::C, KeyCode::D, KeyCode::E, KeyCode::F, KeyCode::G, KeyCode::H, KeyCode::I, KeyCode::J,
    KeyCode::K, KeyCode::L, KeyCode::M, KeyCode::N, KeyCode::O, KeyCode::P, KeyCode::Q, KeyCode::R, KeyCode::S, KeyCode::T,
    KeyCode::U, KeyCode::V, KeyCode::W, KeyCode::X, KeyCode::Y, KeyCode::Z,
    KeyCode::Key0, KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9,
    KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F12,
    KeyCode::Space, KeyCode::Tab, KeyCode::Enter, KeyCode::Backspace, KeyCode::CapsLock,
    KeyCode::LeftShift, KeyCode::RightShift, KeyCode::LeftControl, KeyCode::RightControl, KeyCode::LeftAlt, KeyCode::RightAlt,
    KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right,
    KeyCode::Comma, KeyCode::Period, KeyCode::Slash, KeyCode::Semicolon, KeyCode::Apostrophe, KeyCode::LeftBracket,
    KeyCode::RightBracket, KeyCode::Minus, KeyCode::Equal, KeyCode::GraveAccent, KeyCode::Backslash,
];

fn key_name(k: KeyCode) -> String {
    let s = format!("{k:?}");
    s.strip_prefix("Key").filter(|d| d.len() == 1).map(String::from).unwrap_or(s)
}
fn key_from(name: &str) -> Option<KeyCode> { KEYS.iter().copied().find(|k| format!("{k:?}") == name) }

#[derive(serde::Serialize, serde::Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub master: f32,
    pub ambience: f32,
    pub effects: f32,
    pub voices: f32,
    /// Your microphone (voice chat and the radio): off until you turn it on.
    pub mic_on: bool,
    pub hear_voice: bool,
    /// The AIs read their lines aloud (the computer's own speech; the infected sound corrupted).
    pub ai_voices: bool,
    pub mouse_sens: f32,
    pub invert_y: bool,
    /// Which browser opens the Helix pages ("" = your default browser).
    pub browser: String,
    /// Official builds download new releases by themselves (installed with U on the title, or when you quit).
    pub auto_update: bool,
    /// Where updates come from: a GitHub repository ("owner/repo") with releases built like the official ones
    /// (your own version of the game). Empty: the official game.
    #[serde(default)]
    pub update_source: String,
    /// Which builds you get: 0 Release, 1 Beta, 2 Pre-beta, 3 Alpha, 4 Pre-alpha (update::CHANNELS).
    #[serde(default)]
    pub channel: u8,
    /// Deep meta (4.0): the infected know your computer (username, Wi-Fi, apps...). Off by default.
    pub deep_meta: bool,
    /// Streamer-safe: Deep meta never says names (username, computer, Wi-Fi, apps).
    pub streamer_safe: bool,
    /// HH-Link: the infected may build in the linked Minecraft world (Deep meta only).
    pub mc_build: bool,
    /// Container mode: for remote desktops / containers (noVNC, VNC, RDP), where a locked mouse spins wildly.
    /// The mouse is never locked; looking is gentle, and the screen edges turn you. Turns on by itself in a container.
    pub container_mode: bool,
    /// Gemini mode: the kind AIs become Gemini's family (new names, Gemini brains through the Gemini CLI or a key).
    pub gemini_mode: bool,
    /// Philips Hue: the room's lights follow the infection (red/green, green, blood red). Off by default.
    #[serde(default)]
    pub hue_lights: bool,
    /// Low vision: every piece of text bigger (F10 anywhere).
    #[serde(default)]
    pub big_text: bool,
    /// Low vision: the narrator reads the screen aloud (F9 anywhere).
    #[serde(default)]
    pub narrator: bool,
    /// 7.1: the shader over the whole game ("" none, a built-in name, or "file:NAME" from the shaders folder).
    #[serde(default)]
    pub shader: String,
    /// How strong the shader is (0..1).
    #[serde(default = "full")]
    pub shader_strength: f32,
    /// 7.1: go straight to the title instead of the launcher.
    #[serde(default)]
    pub skip_launcher: bool,
    /// Local mods that are switched off in the launcher (their file or folder names).
    #[serde(default)]
    pub mods_off: Vec<String>,
    /// 8.0: breathing happens by itself (you don't have to press B).
    #[serde(default)]
    pub auto_breathe: bool,
    /// 8.0 (chapter 7.1): the infected get into the phone emulators (BlueStacks, Xcode's iPhone Simulator). Off by default.
    #[serde(default)]
    pub phones_meta: bool,
    /// 8.0 (chapter 7.1): where Xcode is, when it's not in /Applications (an external drive). Empty: look by itself.
    #[serde(default)]
    pub xcode_path: String,
    /// 8.0 (chapter 7.1): which iPhone the Simulator is (phones::IPHONES) and which phone BlueStacks is (phones::ANDROIDS).
    #[serde(default)]
    pub iphone_model: u8,
    /// 8.0 chapter 9: the infected may hide your other apps for a while (always brought back). Off by default.
    #[serde(default)]
    pub your_apps: bool,
    #[serde(default)]
    pub android_model: u8,
    /// Rebound keys: action name -> key name.
    pub binds: std::collections::HashMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { master: 1.0, ambience: 0.8, effects: 1.0, voices: 1.0, mic_on: false, hear_voice: true, ai_voices: true,
            mouse_sens: 1.0, invert_y: false, browser: String::new(), auto_update: true, update_source: String::new(), channel: 0, deep_meta: false, streamer_safe: false, mc_build: false, gemini_mode: false, hue_lights: false, big_text: false, narrator: false, container_mode: false, shader: String::new(), shader_strength: 1.0, skip_launcher: false, mods_off: vec![], auto_breathe: false, phones_meta: false, xcode_path: String::new(), iphone_model: 0, your_apps: false, android_model: 0, binds: Default::default() }
    }
}

fn full() -> f32 { 1.0 }

fn file() -> std::path::PathBuf { platform::data_dir().join("settings.json") }

thread_local! {
    static S: RefCell<Settings> = RefCell::new(
        std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default());
    /// True while you're playing: only then do rebound keys apply (menus keep their letters).
    static PLAYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn get() -> Settings { S.with(|s| s.borrow().clone()) }
pub fn with<R>(f: impl FnOnce(&Settings) -> R) -> R { S.with(|s| f(&s.borrow())) }
fn change(f: impl FnOnce(&mut Settings)) {
    S.with(|s| {
        let mut s = s.borrow_mut();
        f(&mut s);
        let _ = std::fs::write(file(), serde_json::to_string_pretty(&*s).unwrap_or_default());
    });
}

/// Changes a setting and saves it.
pub fn set(f: impl FnOnce(&mut Settings)) { change(f) }

pub fn set_playing(on: bool) { PLAYING.with(|p| p.set(on)); }

/// The key really pressed for a game key (a rebound one, while playing).
pub fn bound(k: KeyCode) -> KeyCode {
    if !PLAYING.with(|p| p.get()) { return k; }
    S.with(|s| {
        let s = s.borrow();
        ACTIONS.iter().find(|(_, d)| *d == k).and_then(|(name, _)| s.binds.get(*name)).and_then(|n| key_from(n)).unwrap_or(k)
    })
}

/// 5.0: what used to be accessibility and flashing settings, now fixed: the full experience, always.
pub struct Full { pub flashing: bool, pub jumpscares: bool, pub reduce_motion: bool, pub high_contrast: bool, pub captions: bool, pub toggle_sprint: bool, pub toggle_sneak: bool, pub game_speed: f32 }
pub const FULL: Full = Full { flashing: true, jumpscares: true, reduce_motion: false, high_contrast: false, captions: false, toggle_sprint: false, toggle_sneak: false, game_speed: 1.0 };

// ---------------- The settings screen ----------------

const TABS: [&str; 9] = ["Sound", "Voice & AI", "Game", "Hue lights", "Controls", "Minecraft", "Vision", "Deep meta", "Updates"];
const SUBS: [&str; 9] = ["volume", "mic, AI voices, modes", "VR", "your room's lights", "keys, mouse", "HH-Link, worlds", "bigger text, narrator", "it knows your computer", "release, beta, alpha"];
/// The sections Settings lists. Deep meta and Minecraft aren't among them: anyone browsing Settings would find out
/// what the game can do outside its window. They open from the Outside the window screen (M on the title, then D).
const NORMAL: [usize; 7] = [0, 1, 2, 8, 3, 4, 6];
const META: [usize; 2] = [7, 5];
fn shown(ui: &Ui) -> &'static [usize] { if ui.meta { &META } else { &NORMAL } }

/// What the settings screen is doing: tab, row, waiting for a key to bind, where to go back.
#[derive(Default)]
pub struct Ui {
    pub tab: usize,
    pub row: usize,
    pub binding: Option<usize>,
    pub back_to_pause: bool,
    /// Opened from Outside the window (D): only Deep meta and Minecraft, and Esc goes back there.
    pub meta: bool,
    fresh: bool,
    /// The Minecraft tab: the game folders and worlds found (looked up when the tab opens), which is chosen,
    /// and whether Enter on "Infect" was pressed once already.
    mc: Option<(Vec<crate::mclink::Install>, Vec<(String, std::path::PathBuf)>)>,
    mc_i: usize,
    mc_w: usize,
    mc_confirm: bool,
    /// Typing a new update source (what's typed so far).
    pub src_edit: Option<String>,
}

pub fn open(g: &mut Game, from_pause: bool) {
    g.settings_ui = Ui { back_to_pause: from_pause, ..Default::default() };
    g.screen = Screen::Settings;
    crate::rewrite::settings_opened();
}

/// Deep meta and Minecraft (from the Outside the window screen).
pub fn open_meta(g: &mut Game) {
    g.settings_ui = Ui { meta: true, tab: META[0], ..Default::default() };
    g.screen = Screen::Settings;
}

fn phone_help(ios: bool) -> String {
    if ios { "Which iPhone the Simulator is. If Xcode doesn't have it yet, the game makes one; if Xcode has no iOS at all, it downloads it first (a few GB). Left/Right to choose.".into() }
    else { "Which phone BlueStacks pretends to be (its brand and model). It's set while BlueStacks is closed and used the next time it starts; the old settings are kept next to it (bluestacks.conf.before-hollow-hours). Left/Right to choose.".into() }
}

enum Row { Slider(&'static str, f32, fn(&mut Settings, f32)), Toggle(&'static str, bool, fn(&mut Settings, bool), &'static str), Text(String), Browser(String), Info(String, &'static str), Channel(usize), Phone(bool, usize) }

/// The release channels as Settings shows them, and what each one means.
const CHANNEL_NAMES: [&str; 5] = ["Release", "Beta", "Pre-beta", "Alpha", "Pre-alpha"];
const CHANNEL_HELP: [&str; 5] = [
    "Release: the finished updates everyone gets. The steadiest choice.",
    "Beta: new features a little before everyone else, once they've been tried. Mostly steady; something may still be off.",
    "Pre-beta: features that are nearly ready to be tried by everyone. Expect a bug now and then.",
    "WARNING - Alpha: features still being built. Things can break or change from one update to the next.",
    "WARNING - Pre-alpha: the newest experiments. Expect crashes and half-made features. Only for testing.",
];

fn rows(tab: usize, s: &Settings, ui: &Ui, hue: &crate::hue::Hue) -> Vec<Row> {
    use Row::*;
    match tab {
        6 => vec![
            Toggle("Larger text", s.big_text, |s, v| s.big_text = v, "Every word in the game, a quarter bigger: menus, the HUD, speech bubbles, notes and books. F10 turns it on or off from anywhere."),
            Toggle("Narrator", s.narrator, |s, v| s.narrator = v, "Reads the screen aloud with your computer's own speech: the menu choice you're on and what it does, settings, messages, notes and books, and what happens while you play. F9 turns it on or off from anywhere, even before you can find this menu. While you play, F7 reads your status: where you are, the time, infection, food, water and who's left."),
            Text("F9: narrator  ·  F10: larger text  ·  F7: say my status".into()),
        ],
        5 => {
            let (ins, worlds) = ui.mc.clone().unwrap_or_default();
            let pick = |v: &[String], i: usize| if v.is_empty() { "none found".to_string() } else { format!("‹ {} ›", v[i % v.len()]) };
            let wn: Vec<String> = worlds.iter().map(|(n, p)| if crate::mclink::infected(p) { format!("{n} [INFECTED]") } else { n.clone() }).collect();
            vec![
                Text(format!("HH-Link: {}", if crate::mclink::linked() { "LINKED. Minecraft is listening." } else { "not linked (install it below, start the game, then that Minecraft)" })),
                Text(format!("Install HH-Link into  {}  (Enter)", pick(&ins.iter().map(|i| i.name.clone()).collect::<Vec<_>>(), ui.mc_i))),
                Text(format!("Infect a world  {}  {}", pick(&wn, ui.mc_w), if ui.mc_confirm { "(Enter AGAIN: back it up and infect it)" } else { "(Enter)" })),
                Text("Cure that world: remove the hh_infection datapack (Enter)".into()),
                Toggle("Let them build in Minecraft", s.mc_build, |s, v| s.mc_build = v, "With HH-Link and Deep meta on: while you play, the infected spread green moss around you in the linked Minecraft world and leave signs that say 'come to the beach'. Off by default."),
                Text("Open my Minecraft launcher (Enter)".into()),
            ]
        }
        0 => vec![
            Slider("Master volume", s.master, |s, v| s.master = v),
            Slider("Ambience (hum, wind, sizzle, drone)", s.ambience, |s, v| s.ambience = v),
            Slider("Effects (steps, growls, stings)", s.effects, |s, v| s.effects = v),
            Slider("Voices (other players and the AIs)", s.voices, |s, v| s.voices = v),
        ],
        1 => vec![
            Toggle("My microphone", s.mic_on, |s, v| s.mic_on = v, "Off: nobody can hear you, even if you press V or R. On: they hear you only while you HOLD V (nearby) or R (radio)."),
            Toggle("Hear other players", s.hear_voice, |s, v| s.hear_voice = v, "Turn off to play online without hearing anyone's voice."),
            Toggle("Container mode", s.container_mode, |s, v| s.container_mode = v, "For playing over a remote desktop or in a container (noVNC, VNC, RDP), where the mouse spins wildly. The mouse isn't locked: move it gently to look, or hold it near the left or right edge to keep turning. Turns on by itself inside Docker."),
            Toggle("Gemini mode", s.gemini_mode, |s, v| s.gemini_mode = v, "The kind AIs become Gemini's family: Nova, Orbit, Prism, Glint, Aura, Rivet and Hue, talking through Gemini (the Gemini CLI signed in with your Google account, or GEMINI_API_KEY). Starts with the next run."),
            Toggle("AI voices", s.ai_voices, |s, v| s.ai_voices = v, "The characters read their lines aloud with your computer's own speech (offline). The infected sound corrupted."),
            Text("Your voice only ever goes to the players in your room, while you hold the key. Nothing is recorded or stored.".into()),
        ],
        3 => {
            use crate::hue::Phase;
            let phase = hue.info().0;
            let bridge = match &phase {
                Phase::Idle => "Bridge: not found yet".to_string(),
                Phase::Searching => "Bridge: looking on your network...".to_string(),
                Phase::Found(ip, n) => format!("Bridge: {n} ({ip})  >> press its button, then Enter/click <<"),
                Phase::Linking => "Bridge: linking...".to_string(),
                Phase::Paired(ip, n) => if ip.is_empty() { format!("Bridge: {n}  LINKED") } else { format!("Bridge: {n} ({ip})  LINKED") },
                Phase::NotFound => "Bridge: none found on this network".to_string(),
            };
            vec![
                Toggle("Hue lights", s.hue_lights, |s, v| s.hue_lights = v, "Your Philips Hue lights follow the game: kinda green when you're infected a bit (greener as it spreads), FULL bright green when you're fully infected, blood red when every AI is corrupted, hot orange-red while you're chased, dim blue while you hide, almost dark at 3:28, and more. Back to normal on the menus and when you quit. Turning it on starts looking for your bridge. (Pause the Hue Sync app's sync while you play.)"),
                Info(bridge, "The bridge the game found. When it says 'press its button': press the big round button on top of your Hue Bridge, then come back and press Enter or click this row. There's no time limit: take as long as you need."),
                Info("Find my Hue Bridge (Enter or click)".into(), "Looks everywhere: the address from last time, your network (SSDP and mDNS), Philips' lookup, then every address on your network. Set HOLLOW_HUE_IP to its address to skip the search."),
                Info("I pressed the button: link it now (Enter or click)".into(), "After pressing the round button on top of the bridge. If the bridge says it wasn't pressed, press it again and come back: no timer, no rush."),
                Info("Test: turn my lights blood red for a moment (Enter)".into(), "Every reachable light goes blood red for two seconds, then back to exactly how it was."),
                Info("Forget this bridge (Enter)".into(), "Deletes the saved address and key (hue.json). Your lights go back to how they were."),
                Info(format!("Your lights now: {}", crate::hue::describe(hue.now())), "What the game is showing on your lights this moment. In a game they also turn hot orange-red when one of them is chasing you, dim blue while you hide, almost dark at 3:28, amber on HUNTED's ping, the colour of the family member walking an infected one home, warm daylight on the day before, and pale blue (red while you're IT) in HOLLOW HOURS GHOST. Also: one red hit on a jumpscare, stormy grey-blue for a tornado, aqua while the ASTRA Cure is made, a sunrise when you survive a story night, warm gold when someone is saved, dim violet when you're out of air, Frutiger sky blue in the Aero Atrium, cold grey when 0328 is near, near-dark as you fall asleep, a dying red on game over and pale gold at the ending. Changes are held 1.5 s at least: no flicker."),
            ]
        }
        7 => vec![
            Toggle("Deep meta (4.0)", s.deep_meta, |s, v| s.deep_meta = v, "Needs Outside the window. The infected learn about your computer and say it: your username, your computer's name, your Wi-Fi, your battery, every app you have, the AIs you have, and your drive: how big and how full it is, its name, whether it says it's healthy, and how worn your SSD is (when your computer lets apps read that without admin rights; on a Mac that needs smartctl from smartmontools). 8.0: how many drives and SSDs you have, how many devices your computer has already seen on your Wi-Fi (its own list: nothing is scanned or contacted), AI apps on your other drives, and now and then a whisper comes as a real notification on your desktop. They only read and say things, never change anything, and it never leaves your computer. Offline games only."),
            Text("Clean up Deep meta: removes everything it made (calendar, reminders, notes, Desktop files) and brings back any deleted file (Enter)".into()),
            Toggle("Your apps (8.0)", s.your_apps, |s, v| s.your_apps = v, "Needs Deep meta. Now and then, in an offline Infection game, the infected put every other app away (hidden on a Mac, minimized on Windows, the desktop shown on Linux). About 25 seconds later, on panic (P), or when the game closes, everything comes back where it was. They never quit, close or type into anything. On a Mac, the first time, macOS asks whether Hollow Hours may control System Events."),
            Toggle("Phone emulators (8.0)", s.phones_meta, |s, v| s.phones_meta = v, "Needs Outside the window. The infected get into the phone emulators on this computer. BlueStacks: they install the game and HH Launcher, a home screen that draws every app in the Hollow Hours style, and make it the home screen (undo: Android Settings > Apps > Default apps > Home app). Xcode's iPhone Simulator: they install the game and open it (iOS lets nobody restyle other apps). Xcode can be on any drive: the launcher's Location tab finds it. Nothing on your real phone is touched."),
            Phone(true, s.iphone_model as usize % crate::phones::IPHONES.len()),
            Phone(false, s.android_model as usize % crate::phones::ANDROIDS.len()),
            Text("Get into the phones now (Enter)".into()),
            Toggle("Streamer-safe", s.streamer_safe, |s, v| s.streamer_safe = v, "Deep meta never says names: no username, computer name, Wi-Fi or app names (for recording and streaming)."),
            Browser(if s.browser.is_empty() { "Your default browser".into() } else { s.browser.clone() }),
        ],
        8 => {
            let mut v = vec![
                Toggle("Auto-update", s.auto_update, |s, v| s.auto_update = v, "Official downloads look for a new version when the game starts and get it in the background. It's installed when you press U on the title screen or when you quit. Builds you made yourself never update."),
                Channel((s.channel as usize).min(CHANNEL_NAMES.len() - 1)),
                Text(format!("Update source: {}  (Enter to change)", if s.update_source.trim().is_empty() { "the official game".to_string() } else { crate::update::source() })),
                Text(format!("This game: v{}", crate::update::version())),
                Text("Own version? Its releases need the official file names. Only trust ones you know.".into()),
            ];
            if s.channel >= 3 { v.push(Text(format!("WARNING: {} builds can be broken. Switch back to Release any time.", CHANNEL_NAMES[s.channel as usize % 5]))); }
            v
        }
        2 => {
          let mut v = vec![
            Text(if crate::xr::on() { "VR: on. Stop VR (back to the screen only) (Enter)".into() } else { "VR: play in your headset: SteamVR, Quest Link / Air Link, Windows MR, Monado (Enter)".into() }),
            Text(if crate::xr::sim_on() { "VR emulator: on. Turn it off (F8) (Enter)".into() } else { "VR emulator: see VR mode without a headset, both eyes side by side (F8) (Enter)".into() }),
          ];
          // Only once you've seen it: before that, the row itself would give it away.
          if crate::reborn::on() { v.push(Text("REBORN: bring the black hole back (it comes 20 seconds into your next game) (Enter)".into())); }
          v
        }
        _ => {
            let mut v: Vec<Row> = ACTIONS.iter().map(|(name, d)| {
                let k = s.binds.get(*name).and_then(|n| key_from(n)).unwrap_or(*d);
                Text(format!("{name:<20} {}", key_name(k)))
            }).collect();
            v.push(Text("Reset all keys to the defaults".into()));
            v.push(Slider("Mouse sensitivity", s.mouse_sens / 2.0, |s, v| s.mouse_sens = v * 2.0));
            v.push(Toggle("Invert mouse up/down", s.invert_y, |s, v| s.invert_y = v, ""));
            v.push(Toggle("Auto-breathe", s.auto_breathe, |s, v| s.auto_breathe = v, "Your character breathes by itself. Off: you breathe with B, and the faster your heart beats the smaller each breath is (holding your breath is how you stay quiet)."));
            v
        }
    }
}

/// Draws the settings screen and handles its keys.
pub fn screen(g: &mut Game) {
    let s = get();
    let big = with(|s| s.big_text);
    let soft = Color::new(0.65, 0.67, 0.75, 1.0);
    ui::backdrop();
    ui::header(if g.settings_ui.meta { "Deep meta" } else { "Settings" }, "");
    ui::text(crate::rewrite::ghost_note().unwrap_or(crate::rewrite::settings_sub()), 290.0, 84.0, 14.0, Color::new(1.0, 0.55, 0.45, 0.9));
    // 5.0 layout: the sections down the left, the chosen one's options on the right.
    let (sx, sy, sw) = (ui::LEFT - 14.0, 132.0, 190.0);
    let tabs = shown(&g.settings_ui);
    ui::panel(sx - 6.0, sy - 8.0, sw + 12.0, tabs.len() as f32 * 50.0 + 12.0);
    for (k, &i) in tabs.iter().enumerate() {
        let name = TABS[i];
        let y = sy + k as f32 * 50.0;
        let on = i == g.settings_ui.tab;
        let (over, click) = ui::hit(sx, y, sw, 44.0);
        if click { g.settings_ui.tab = i; g.settings_ui.row = 0; }
        if on {
            let w = ui::warm();
            draw_rectangle(sx, y, sw, 44.0, Color::new(w.r, w.g, w.b, 0.14));
            draw_rectangle(sx, y, 4.0, 44.0, w);
            draw_text(&format!("{:02}", k + 1), sx + sw - 28.0, y + 22.0, 13.0, Color::new(w.r, w.g, w.b, 0.8));
            ui::text(name, sx + 16.0, y + 22.0, 19.0, w);
            draw_text(SUBS[i], sx + 16.0, y + 38.0, 13.0, ui::soft());
        } else {
            if over { draw_rectangle(sx, y, sw, 44.0, Color::new(1.0, 1.0, 1.0, 0.05)); }
            draw_rectangle(sx + 12.0, y + 46.0, sw - 24.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.05));
            ui::text(name, sx + 16.0, y + 22.0, 19.0, ui::ink());
            draw_text(SUBS[i], sx + 16.0, y + 38.0, 13.0, ui::dim());
        }
    }
    if g.settings_ui.tab == 5 && g.settings_ui.mc.is_none() { g.settings_ui.mc = Some((crate::mclink::installs(), crate::mclink::worlds())); }
    let list = rows(g.settings_ui.tab, &s, &g.settings_ui, &g.hue);
    let row_h = if big { 42.0 } else { 36.0 };
    let size = 18.0; // Larger text scales it (crate::draw_text)
    // The right column.
    let (x0, cw) = (sx + sw + 24.0, VW - ui::LEFT + 14.0 - (sx + sw + 24.0));
    let (lx, value_x) = (x0 + 16.0, x0 + cw - 230.0);
    ui::text(&TABS[g.settings_ui.tab].to_uppercase(), x0 + 4.0, 146.0, 15.0, ui::accent());
    let mut desc = String::new();
    let mut clicked = false;
    // Controls have more rows: scroll so the chosen one stays on screen.
    let first = g.settings_ui.row.saturating_sub(8);
    for (i, r) in list.iter().enumerate().skip(first).take(9) {
        let y = 186.0 + (i - first) as f32 * row_h;
        let on = i == g.settings_ui.row;
        ui::row(x0, y - row_h + 12.0, cw, row_h - 2.0, on);
        let (over, click) = ui::hit(x0, y - row_h + 12.0, cw, row_h - 2.0);
        if over && click { g.settings_ui.row = i; clicked = true; }
        let col = if on { WHITE } else { Color::new(0.82, 0.84, 0.9, 1.0) };
        match r {
            Row::Slider(label, v, _) => {
                draw_text(label, lx, y, size, col);
                ui::slider(crate::rewrite::ghost_slider(label, *v), value_x - 10.0, y, 160.0);
            }
            Row::Toggle(label, v, _, d) => {
                draw_text(label, lx, y, size, col);
                ui::switch(*v, value_x + 90.0, y);
                if on { desc = d.to_string(); }
            }
            Row::Browser(b) => {
                draw_text("Helix pages open in", lx, y, size, col);
                draw_text(&format!("< {b} >"), value_x - 40.0, y, size, Color::new(0.85, 0.47, 0.32, 1.0));
                if on {
                    let n = platform::browsers().len();
                    desc = format!("When the game opens a page (the Helix Dynamics site, only with Outside the window allowed): your default browser, or one of the {n} browsers found on this computer. Left/Right to choose.");
                }
            }
            Row::Channel(c) => {
                draw_text("Release channel", lx, y, size, col);
                let warn = *c >= 3;
                draw_text(&format!("< {} >", CHANNEL_NAMES[*c]), value_x - 10.0, y, size,
                    if warn { Color::new(1.0, 0.45, 0.35, 1.0) } else { Color::new(0.85, 0.47, 0.32, 1.0) });
                if on { desc = CHANNEL_HELP[*c].to_string(); }
            }
            Row::Phone(ios, i) => {
                draw_text(if *ios { "iPhone (Simulator)" } else { "Android (BlueStacks)" }, lx, y, size, col);
                let name = if *ios { crate::phones::IPHONES[*i] } else { crate::phones::ANDROIDS[*i].0 };
                draw_text(&format!("< {name} >"), value_x - 40.0, y, size, Color::new(0.85, 0.47, 0.32, 1.0));
                if on { desc = phone_help(*ios); }
            }
            Row::Info(t, d) => {
                let hot = t.contains(">>");
                let c = if hot { Color::new(1.0, 0.85, 0.3, 1.0) } else if t.contains("LINKED") { Color::new(0.5, 1.0, 0.6, 1.0) } else { col };
                draw_text(t, lx, y, size, c);
                if on { desc = d.to_string(); }
            }
            Row::Text(t) => {
                let waiting = g.settings_ui.tab == 4 && g.settings_ui.binding == Some(i);
                draw_text(&if waiting { format!("{}   press the new key... (Esc cancels)", ACTIONS[i].0) } else { t.clone() }, lx, y, size, if waiting { YELLOW } else { col });
            }
        }
    }
    // The narrator: the section when it changes, then the row you're on, its value and what it does.
    crate::narrator::focus("settings-tab", &format!("Settings, {}", TABS[g.settings_ui.tab]));
    if let Some(r) = list.get(g.settings_ui.row) {
        let said = match r {
            Row::Slider(l, v, _) => format!("{l}, {} percent", (v * 100.0).round()),
            Row::Toggle(l, v, _, d) => format!("{l}, {}. {d}", if *v { "on" } else { "off" }),
            Row::Browser(b) => format!("Helix pages open in {b}. Left and right to choose."),
            Row::Channel(c) => format!("Release channel, {}. {}", CHANNEL_NAMES[*c], CHANNEL_HELP[*c]),
            Row::Phone(ios, i) => format!("{}, {}. {}", if *ios { "iPhone" } else { "Android" }, if *ios { crate::phones::IPHONES[*i] } else { crate::phones::ANDROIDS[*i].0 }, phone_help(*ios)),
            Row::Info(t, d) => format!("{t}. {d}"),
            Row::Text(t) => t.clone(),
        };
        crate::narrator::focus("settings-row", &said);
    }
    if list.len() > 9 {
        draw_text(&format!("{} / {}", g.settings_ui.row + 1, list.len()), x0 + cw - 60.0, 146.0, 14.0, ui::dim());
    }
    // The Hue tab: what the bridge said, wrapped, in its own box under the rows.
    if g.settings_ui.tab == 3 {
        let text = g.hue.info().1;
        let msg = if text.is_empty() { "Turn Hue lights on, or choose Find my Hue Bridge.".to_string() } else { text };
        crate::narrator::note("hue", &msg);
        let lines = wrap(&msg, cw - 36.0, 16.0);
        let y0 = 186.0 + list.len() as f32 * row_h - 10.0;
        ui::panel(x0, y0, cw, 14.0 + lines.len() as f32 * 21.0);
        for (k, l) in lines.iter().enumerate() { draw_text(l, x0 + 18.0, y0 + 22.0 + k as f32 * 21.0, 16.0, Color::new(1.0, 0.85, 0.4, 1.0)); }
    }
    if !desc.is_empty() {
        let lines = wrap(&desc, cw - 36.0, 15.0);
        let h = 16.0 + lines.len() as f32 * 19.0;
        ui::panel(x0, VH - 64.0 - h, cw, h);
        for (k, l) in lines.iter().enumerate() { draw_text(l, x0 + 18.0, VH - 64.0 - h + 20.0 + k as f32 * 19.0, 15.0, soft); }
    }
    ui::status(&g.status.clone());
    if g.settings_ui.tab == 4 { ui::hints(&[("↑↓", "choose"), ("Enter", "rebind"), ("Tab", "next section"), ("Esc", "back")]); }
    else { ui::hints(&[("↑↓", "choose"), ("←→", "change"), ("Enter", "switch"), ("Tab", "next section"), ("Esc", "back")]); }

    // Typing where updates come from.
    if let Some(mut t) = g.settings_ui.src_edit.take() {
        if g.settings_ui.fresh { g.settings_ui.fresh = false; while get_char_pressed().is_some() {} g.settings_ui.src_edit = Some(t); return; }
        if pressed(KeyCode::Escape) { g.status = "Update source unchanged.".into(); return; }
        if let Some(p) = crate::pasted() { t = p; }
        for ch in crate::typed() { if !ch.is_control() && t.len() < 200 { t.push(ch); } }
        if pressed(KeyCode::Backspace) { t.pop(); }
        if pressed(KeyCode::Enter) || pressed(KeyCode::KpEnter) {
            if t.trim().is_empty() || t.trim().eq_ignore_ascii_case("official") {
                change(|s| s.update_source.clear());
                g.status = "Updates come from the official game again.".into();
            } else if let Some(src) = crate::update::parse_source(&t) {
                change(|s| s.update_source = src.clone());
                g.status = format!("Updates now come from github.com/{src}. Checking...");
            } else {
                g.status = "That isn't a GitHub repository (like owner/repo, or its github.com link).".into();
                g.settings_ui.src_edit = Some(t);
                return;
            }
            g.updater.start(with(|s| s.auto_update));
            return;
        }
        g.status = format!("Update source: {t}_   (Enter: save · empty = official · Cmd/Ctrl+V pastes · Esc: cancel)");
        g.settings_ui.src_edit = Some(t);
        return;
    }
    // Waiting for the key to bind.
    if let Some(i) = g.settings_ui.binding {
        // Not the Enter that started it.
        if g.settings_ui.fresh { g.settings_ui.fresh = false; return; }
        if pressed(KeyCode::Escape) { g.settings_ui.binding = None; return; }
        if let Some(k) = get_last_key_pressed().filter(|k| KEYS.contains(k)) {
            let name = ACTIONS[i].0;
            change(|s| {
                let current = |s: &Settings, n: &str, d: KeyCode| s.binds.get(n).and_then(|x| key_from(x)).unwrap_or(d);
                let old = current(s, name, ACTIONS[i].1);
                // A key that another action already uses: the two swap.
                if let Some((other, od)) = ACTIONS.iter().find(|(n, d)| *n != name && current(s, n, *d) == k) {
                    s.binds.insert(other.to_string(), format!("{old:?}"));
                    let _ = od;
                }
                s.binds.insert(name.to_string(), format!("{k:?}"));
            });
            g.settings_ui.binding = None;
        }
        return;
    }
    let n = list.len();
    if pressed(KeyCode::Down) { g.settings_ui.row = (g.settings_ui.row + 1) % n; }
    if pressed(KeyCode::Up) { g.settings_ui.row = (g.settings_ui.row + n - 1) % n; }
    if pressed(KeyCode::Tab) {
        let tabs = shown(&g.settings_ui);
        let k = tabs.iter().position(|&t| t == g.settings_ui.tab).unwrap_or(0);
        g.settings_ui.tab = tabs[(k + 1) % tabs.len()];
        g.settings_ui.row = 0;
    }
    let row = g.settings_ui.row.min(n - 1);
    let (left, right, enter) = (pressed(KeyCode::Left), pressed(KeyCode::Right), pressed(KeyCode::Enter) || pressed(KeyCode::Space) || clicked);
    match &list[row] {
        Row::Slider(label, v, set) => {
            let step = if label.starts_with("Game speed") { 0.25 } else { 0.1 };
            let lo = if label.starts_with("Mouse") { 0.05 } else { 0.0 };
            let nv = if left { (v - step).max(lo) } else if right { (v + step).min(1.0) } else { *v };
            if nv != *v { let set = *set; change(|s| set(s, (nv * 100.0).round() / 100.0)); g.sfx.apply_volumes(); }
        }
        Row::Toggle(label, v, set, _) => {
            if enter || left || right {
                let set = *set;
                let nv = !v;
                change(|s| set(s, nv));
                if *label == "Hue lights" && nv { g.hue.enable(); }
            }
        }
        Row::Browser(cur) => {
            if left || right || enter {
                // "" (default) first, then every browser installed here.
                let mut all = vec![String::new()];
                all.extend(platform::browsers());
                let cur = if cur == "Your default browser" { String::new() } else { cur.clone() };
                let i = all.iter().position(|b| *b == cur).unwrap_or(0);
                let j = if left { (i + all.len() - 1) % all.len() } else { (i + 1) % all.len() };
                let pick = all[j].clone();
                change(|s| s.browser = pick);
            }
        }
        Row::Phone(ios, i) => {
            if left || right || enter {
                let n = if *ios { crate::phones::IPHONES.len() } else { crate::phones::ANDROIDS.len() };
                let j = if left { (i + n - 1) % n } else { (i + 1) % n };
                let ios = *ios;
                change(|s| if ios { s.iphone_model = j as u8 } else { s.android_model = j as u8 });
            }
        }
        Row::Channel(c) => {
            if left || right || enter {
                let n = CHANNEL_NAMES.len();
                let j = if left { (c + n - 1) % n } else { (c + 1) % n };
                change(|s| s.channel = j as u8);
                g.status = format!("{}: checking for updates.", CHANNEL_NAMES[j]);
                g.updater.start(with(|s| s.auto_update));
            }
        }
        Row::Info(t, _) if g.settings_ui.tab == 3 && enter => {
            use crate::hue::Phase;
            let phase = g.hue.info().0;
            if t.starts_with("Bridge:") {
                match phase {
                    Phase::Found(..) => g.hue.link(),
                    Phase::Searching | Phase::Linking | Phase::Paired(..) => {}
                    _ => g.hue.search(),
                }
            } else if t.starts_with("Find") { g.hue.search(); }
            else if t.starts_with("I pressed") { if matches!(phase, Phase::Found(..)) { g.hue.link(); } else { g.status = "Find the bridge first (the row above).".into(); } }
            else if t.starts_with("Test") { g.hue.test(); }
            else if t.starts_with("Forget") { g.hue.forget(); }
        }
        Row::Text(t) if g.settings_ui.tab == 8 && enter && t.starts_with("Update source") => {
            g.settings_ui.src_edit = Some(with(|s| s.update_source.clone()));
            g.settings_ui.fresh = true;
        }
        Row::Text(t) if g.settings_ui.tab == 2 && enter && t.starts_with("VR emulator") => {
            crate::xr::sim_toggle();
            g.status = if crate::xr::sim_on() { "VR emulator on: both eyes side by side, mouse = your head. F8 to turn it off.".into() } else { "VR emulator off.".into() };
        }
        Row::Text(t) if g.settings_ui.tab == 2 && enter && t.starts_with("VR:") => {
            if crate::xr::on() {
                crate::xr::stop();
                g.status = "VR is off.".into();
            } else {
                g.status = match crate::xr::start() {
                    Ok(()) => "VR: put your headset on. (The game keeps showing on this screen too.)".into(),
                    Err(e) => format!("VR didn't start: {e}"),
                };
            }
        }
        Row::Text(t) if g.settings_ui.tab == 2 && enter && t.starts_with("REBORN: bring") => {
            crate::reborn::replay();
            g.sfx.silence();
            g.sfx.start_hum();
            g.status = "The world is back to how it was. The black hole comes 20 seconds into your next game.".into();
        }
        Row::Text(t) if g.settings_ui.tab == 7 && enter && t.starts_with("Get into the phones") => {
            g.status = if g.meta.allowed != Some(true) { "Allow Outside the window first (M on the title, then D).".into() }
                else if !settings::with(|s| s.phones_meta) { "Turn on Phone emulators first.".into() }
                else { crate::phones::infect_now(); "Looking for phones...".into() };
        }
        Row::Text(t) if g.settings_ui.tab == 7 && enter && t.starts_with("Clean up") => {
            let r = crate::spread::clean_up(g);
            g.status = r.clone();
            g.log.push(r);
        }
        Row::Text(_) if g.settings_ui.tab == 5 && (enter || left || right) => {
            let (ins, worlds) = g.settings_ui.mc.clone().unwrap_or_default();
            let step = |i: usize, n: usize| if n == 0 { 0 } else if left { (i + n - 1) % n } else { (i + 1) % n };
            if row != 2 { g.settings_ui.mc_confirm = false; }
            match row {
                1 if left || right => g.settings_ui.mc_i = step(g.settings_ui.mc_i, ins.len()),
                1 => if let Some(i) = ins.get(g.settings_ui.mc_i % ins.len().max(1)) { g.status = crate::mclink::install(i).unwrap_or_else(|e| e); },
                2 if left || right => { g.settings_ui.mc_w = step(g.settings_ui.mc_w, worlds.len()); g.settings_ui.mc_confirm = false; }
                2 => if let Some((_, w)) = worlds.get(g.settings_ui.mc_w % worlds.len().max(1)) {
                    if g.settings_ui.mc_confirm { g.status = crate::mclink::infect(w).unwrap_or_else(|e| e); g.settings_ui.mc_confirm = false; }
                    else { g.settings_ui.mc_confirm = true; }
                },
                3 if enter => if let Some((_, w)) = worlds.get(g.settings_ui.mc_w % worlds.len().max(1)) { g.status = crate::mclink::cure(w).unwrap_or_else(|e| e); },
                5 if enter => { g.status = if crate::mclink::launch() { "Opening your Minecraft launcher.".into() } else { "No Minecraft launcher found.".into() }; }
                _ => {}
            }
        }
        Row::Text(_) if g.settings_ui.tab == 4 && enter && row <= ACTIONS.len() => {
            if row == ACTIONS.len() { change(|s| s.binds.clear()); } else { g.settings_ui.binding = Some(row); g.settings_ui.fresh = true; }
        }
        _ => {}
    }
    if pressed(KeyCode::Escape) {
        g.screen = if g.settings_ui.meta { Screen::Consent } else if g.settings_ui.back_to_pause { Screen::Paused } else { Screen::Title };
    }
}
