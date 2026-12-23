//! The narrator (Settings > Vision, or F9 anywhere): for people who can't read the screen well. It reads aloud what
//! you're on: the menu choice and what it does, the settings row and its value, screen titles, messages, notes and
//! books, captions, and what happens while you play. Uses the computer's own speech (offline): `say` on macOS, the
//! Windows speech engine, espeak-ng / espeak / spd-say on Linux.
//!
//! Two ways to read something:
//!  - `focus(slot, text)`: what you're on. Read once when it appears or changes. The first one in a frame cuts off
//!    whatever was being read (moving through a menu doesn't wait for the last choice to finish).
//!  - `note(slot, text)`: something that happened. Waits its turn, never cuts anything off.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

enum Cmd { Say(String), Stop }

thread_local! {
    static FRAME: Cell<u64> = const { Cell::new(0) };
    static SPOKE: Cell<bool> = const { Cell::new(false) };
    /// Until this frame nothing cuts in (an announcement is finishing).
    static HOLD: Cell<u64> = const { Cell::new(0) };
    /// Each place on screen: what it said last, and the frame it was last seen.
    static SLOTS: RefCell<HashMap<&'static str, (String, u64)>> = RefCell::new(HashMap::new());
}

pub fn on() -> bool { crate::settings::with(|s| s.narrator) }

/// Once a frame, from the main loop.
pub fn tick() {
    FRAME.with(|f| f.set(f.get() + 1));
    SPOKE.with(|s| s.set(false));
}

/// What you're on (a menu choice, a settings row): read when it shows up or changes; cuts off older speech.
pub fn focus(slot: &'static str, text: &str) { place(slot, text, true); }

/// Something that happened (a message, a line in the log): read when it shows up or changes, after what's playing.
pub fn note(slot: &'static str, text: &str) { place(slot, text, false); }

fn place(slot: &'static str, text: &str, cut: bool) {
    if !on() { return; }
    let frame = FRAME.with(|f| f.get());
    let fresh = SLOTS.with(|s| {
        let mut s = s.borrow_mut();
        // Not seen last frame (another screen was up): it's new again when it comes back. A message that stays up
        // (the status line) is read once, though.
        let back = slot != "status";
        let fresh = s.get(slot).is_none_or(|(t, seen)| t != text || (back && *seen + 1 < frame));
        s.insert(slot, (text.to_string(), frame));
        fresh
    });
    if !fresh { return; }
    let text = clean(text);
    if text.is_empty() { return; }
    if cut && !SPOKE.with(|s| s.replace(true)) && frame > HOLD.with(|h| h.get()) { stop(); }
    send(Cmd::Say(text));
}

/// Marks `text` as already read in `slot` (it was just announced another way).
pub fn seen(slot: &'static str, text: &str) {
    let frame = FRAME.with(|f| f.get());
    SLOTS.with(|s| s.borrow_mut().insert(slot, (text.to_string(), frame)));
}

/// Read this now, cutting off whatever's being read (turning the narrator on and off).
pub fn announce(text: &str) {
    stop();
    send(Cmd::Say(clean(text)));
    SPOKE.with(|s| s.set(true));
    // The screen it was pressed on comes next, after it (not over it).
    HOLD.with(|h| h.set(FRAME.with(|f| f.get()) + 2));
}

thread_local! {
    /// How far through the HUD's log the narrator has read: the last line read.
    static LOG_SEEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// While you play: reads the log lines added since last time (what happened), except the ones `skip` says
/// are already heard another way (the AIs' lines, when AI voices read them).
pub fn log(lines: &[String], skip: impl Fn(&str) -> bool) {
    let last = LOG_SEEN.with(|s| s.replace(lines.last().cloned()));
    if !on() || lines.is_empty() || last.as_ref() == lines.last() { return; }
    // Where it left off; when that line has scrolled away (or the game just started), the newest three.
    let from = last.and_then(|l| lines.iter().rposition(|x| *x == l)).map(|p| p + 1).unwrap_or(lines.len().saturating_sub(3));
    for l in &lines[from..] {
        if !skip(l) { send(Cmd::Say(clean(l))); }
    }
}

thread_local! {
    static HUD: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The HUD in words (set while you play), for F7.
pub fn set_hud(words: String) { HUD.with(|h| *h.borrow_mut() = words); }
pub fn hud() -> String { HUD.with(|h| h.borrow().clone()) }

/// Stops speaking and forgets what's waiting.
pub fn stop() { send(Cmd::Stop); }

/// The words only: symbols the speech engines read badly become pauses or go.
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '·' | '|' | '•' => out.push_str(", "),
            '‹' | '›' | '<' | '>' | '«' | '»' | '[' | ']' | '_' | '*' | '#' | '~' | '`' => out.push(' '),
            '←' | '→' => out.push_str(" left right "),
            '↑' | '↓' => out.push_str(" up down "),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    let mut s = words.join(" ").replace(" ,", ",").replace(",,", ",");
    while s.starts_with(',') { s.remove(0); s = s.trim_start().to_string(); }
    s.chars().take(4000).collect()
}

/// Lines of a page as sentences: blank lines and list dashes go, and each line ends with a stop (one, not two).
pub fn sentences(lines: &[&str]) -> String {
    lines.iter().map(|l| l.trim().trim_start_matches(['-', ' '])).filter(|l| !l.is_empty())
        .map(|l| if l.ends_with(['.', '!', '?', ':', ')']) { l.to_string() } else { format!("{l}.") })
        .collect::<Vec<_>>().join(" ")
}

fn send(cmd: Cmd) {
    if cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32")) { return; }
    if let Ok(tx) = worker().lock() { let _ = tx.send(cmd); }
}

/// One speech program at a time, in order; Stop kills the one talking and drops the rest.
fn worker() -> &'static Mutex<Sender<Cmd>> {
    static W: OnceLock<Mutex<Sender<Cmd>>> = OnceLock::new();
    W.get_or_init(|| {
        let (tx, rx) = channel::<Cmd>();
        crate::platform::service(move || {
            let mut queue: VecDeque<String> = VecDeque::new();
            let mut talking: Option<(Child, Instant)> = None;
            loop {
                let cmd = if talking.is_none() && queue.is_empty() {
                    match rx.recv() { Ok(c) => Some(c), Err(_) => break }
                } else {
                    match rx.recv_timeout(Duration::from_millis(30)) {
                        Ok(c) => Some(c),
                        Err(RecvTimeoutError::Timeout) => None,
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                };
                match cmd {
                    Some(Cmd::Stop) => {
                        queue.clear();
                        if let Some((mut c, _)) = talking.take() { let _ = c.kill(); let _ = c.wait(); }
                    }
                    Some(Cmd::Say(t)) => {
                        // Never fall far behind: only the newest few wait.
                        queue.push_back(t);
                        while queue.len() > 4 { queue.pop_front(); }
                    }
                    None => {}
                }
                if let Some((c, start)) = &mut talking {
                    // Done, or stuck (some voices hang): next.
                    let done = !matches!(c.try_wait(), Ok(None));
                    if done || start.elapsed() > Duration::from_secs(60) {
                        if !done { let _ = c.kill(); }
                        let _ = c.wait();
                        talking = None;
                    }
                }
                if talking.is_none() {
                    while let Some(t) = queue.pop_front() {
                        if let Some(c) = speak(&t) { talking = Some((c, Instant::now())); break; }
                    }
                }
            }
        });
        Mutex::new(tx)
    })
}

/// Starts the computer's speech engine saying `text` out loud.
fn speak(text: &str) -> Option<Child> {
    let quiet = |mut c: Command| -> Option<Child> {
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } // no console window
        c.spawn().ok()
    };
    if cfg!(target_os = "macos") {
        let mut c = Command::new("say");
        c.args(["-r", "190", "--"]).arg(text);
        quiet(c)
    } else if cfg!(windows) {
        // The text goes in through an environment variable, never into the script itself.
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command",
            "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Rate = 1; $s.Speak($env:HH_NARRATE); $s.Dispose()"])
            .env("HH_NARRATE", text);
        quiet(c)
    } else {
        for prog in ["espeak-ng", "espeak"] {
            let mut c = Command::new(prog);
            c.args(["-s", "170", "--"]).arg(text);
            if let Some(child) = quiet(c) { return Some(child); }
        }
        let mut c = Command::new("spd-say");
        c.args(["-w", "--"]).arg(text);
        quiet(c)
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn symbols_become_pauses_or_go() {
        assert_eq!(clean("Kitchen  ·  9:41 PM"), "Kitchen, 9:41 PM");
        assert_eq!(clean("Helix pages open in < Firefox >"), "Helix pages open in Firefox");
        assert_eq!(clean("‹ My world ›"), "My world");
        assert_eq!(clean("[thunder]"), "thunder");
        assert_eq!(clean("· first"), "first");
    }

    #[test]
    fn page_lines_become_sentences() {
        assert_eq!(super::sentences(&["Heads up:", "", "  - one thing", "two."]), "Heads up: one thing. two.");
    }
}
