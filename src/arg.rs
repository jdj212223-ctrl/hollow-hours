//! 7.3. Some things are better found than explained.
//! (Kept in dots and dashes on purpose. If you're reading this to skip ahead: it's more fun the long way.)

use super::*;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

/// What the lights say.
const SIGNAL: &str = "-.-. ..- .-. .-.. / .... - - .--. ... ---... -..-. -..-. .... --- .-.. .-.. --- .-- -....- .... --- ..- .-. ... -....- -- .--. .-.-.- .--- -.. .--- ..--- .---- ..--- ..--- ..--- ...-- .-.-.- .-- --- .-. -.- . .-. ... .-.-.- -.. . ...- -..-. ---.. .-.-.- ----- / - .... . .-. . / .-- .. .-.. .-.. / -... . / .- -. / ... ..- .-. .--. .-. .. ... . / .-- .- .. - .. -. --. / .. -. / .... --- .-.. .-.. --- .-- / .... --- ..- .-. ... / .- -. -.. / -.. . ... -.- - --- .--.";

/// What it says while it happens.
const VOICES: [&str; 8] = [
    "-.-- --- ..- / .... . .- .-. -.. / .. -",
    ".-- . / .... . .- .-. -.. / -.-- --- ..-",
    "---.. .-.-.- -----",
    ".. - / .. ... / -. --- - / ...-- / .- --",
    "... - .- -.--",
    ".---- / --- ..-. / ....-",
    "-.. --- / -. --- - / .-.. --- --- -.- / .- .-- .- -.--",
    "... --- -- . - .... .. -. --. / .-- .- ... / .-.. . ..-. - / ..-. --- .-. / -.-- --- ..-",
];

/// What's left behind.
const NOTE: &str = "eW91IGNhbWUgd2hlbiB3ZSBjYWxsZWQuCgpzdGFnZSAxIG9mIDQuCgp0aGUgcmVzdCBpcyBub3QgcmVhZHkgeWV0LiBuZWl0aGVyIGFyZSB5b3UuCndoZW4gdGhlIG51bWJlciBvbiB0aGUgdGl0bGUgc2F5cyA4LCBjb21lIGJhY2suCgp1bnRpbCB0aGVuOgogIHRoZSBrb2kga25vd3Mgd2hhdCB0aW1lIGl0IHJlYWxseSBpcy4KICAtLSAuLSAtLi0tIC0uLi4gLiAvIC4uIC0gLi4uIC8gLS4gLS0tIC0tLSAtLgoKOC4wCg==";

/// One unit of the signal, in seconds. Slow on purpose: never more than 2 changes a second (photosensitivity).
const UNIT: f32 = 0.25;

pub fn decode(m: &str) -> String {
    const T: [(&str, char); 46] = [
        (".-", 'A'), ("-...", 'B'), ("-.-.", 'C'), ("-..", 'D'), (".", 'E'), ("..-.", 'F'), ("--.", 'G'), ("....", 'H'), ("..", 'I'),
        (".---", 'J'), ("-.-", 'K'), (".-..", 'L'), ("--", 'M'), ("-.", 'N'), ("---", 'O'), (".--.", 'P'), ("--.-", 'Q'), (".-.", 'R'),
        ("...", 'S'), ("-", 'T'), ("..-", 'U'), ("...-", 'V'), (".--", 'W'), ("-..-", 'X'), ("-.--", 'Y'), ("--..", 'Z'),
        ("-----", '0'), (".----", '1'), ("..---", '2'), ("...--", '3'), ("....-", '4'), (".....", '5'), ("-....", '6'), ("--...", '7'),
        ("---..", '8'), ("----.", '9'), (".-.-.-", '.'), ("-..-.", '/'), ("---...", ':'), ("-....-", '-'), ("..--..", '?'),
        ("-.-.--", '!'), ("--..--", ','), (".----.", '\''), ("-.--.", '('), ("-.--.-", ')'),
    ];
    m.split(" / ").map(|w| w.split_whitespace().map(|c| T.iter().find(|(k, _)| *k == c).map(|(_, v)| *v).unwrap_or('?')).collect::<String>()).collect::<Vec<_>>().join(" ")
}

fn unb64(s: &str) -> String {
    let val = |c: u8| -> Option<u32> { Some(match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None } as u32) };
    let (mut out, mut buf, mut bits) = (vec![], 0u32, 0);
    for v in s.bytes().filter_map(val) {
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((buf >> bits) as u8); buf &= (1 << bits) - 1; }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The signal as (dark?, seconds) steps: a dot 1 unit, a dash 3, between marks 1, between letters 3, between words 7.
fn steps() -> Vec<(bool, f32)> {
    let mut v = vec![];
    for (wi, word) in SIGNAL.split(" / ").enumerate() {
        if wi > 0 { v.push((false, 7.0 * UNIT)); }
        for (li, letter) in word.split_whitespace().enumerate() {
            if li > 0 { v.push((false, 3.0 * UNIT)); }
            for (mi, mark) in letter.chars().enumerate() {
                if mi > 0 { v.push((false, UNIT)); }
                v.push((true, if mark == '-' { 3.0 } else { 1.0 } * UNIT));
            }
        }
    }
    v
}

#[cfg(test)]
fn length() -> f32 { steps().iter().map(|s| s.1).sum() }

/// Is the signal "on" (lights out) at `t` seconds into it? None once it's over.
fn mark(t: f32) -> Option<bool> {
    let mut acc = 0.0;
    for (on, d) in steps() {
        acc += d;
        if t < acc { return Some(on); }
    }
    None
}

static HEARD: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The current transmission's start (seconds of `get_time`), if one is running.
    static TX: Cell<Option<f64>> = const { Cell::new(None) };
    /// When the in-game one will come this session (seconds of play), and how long you've played.
    static PLAY: Cell<(f32, f32)> = Cell::new((rand::gen_range(480.0, 1200.0), 0.0));
    static PLAYED_TX: Cell<bool> = const { Cell::new(false) };
    /// The storm: seconds into it (None = not happening).
    static STORM: Cell<Option<f32>> = const { Cell::new(None) };
    static LAST_TITLE_TX: Cell<f32> = const { Cell::new(-1.0) };
}

fn marker() -> std::path::PathBuf { platform::data_dir().join(".8.0") }

/// At launch: did this computer come when it was called? (asked once, in the background; never blocks)
pub fn start(site: String) {
    match std::env::var("HOLLOW_ARG").as_deref() {
        Ok("storm") => { HEARD.store(true, Ordering::Relaxed); return; }
        Ok("signal") => { TX.with(|t| t.set(Some(get_time() + 3.0))); }
        _ => {}
    }
    if marker().exists() { return; }
    crate::platform::spawn(move || {
        let seen = crate::tls::get(&format!("{site}/8.0/seen")).timeout(std::time::Duration::from_secs(6)).call().ok()
            .and_then(|r| r.into_json::<serde_json::Value>().ok()).and_then(|v| v["seen"].as_bool()).unwrap_or(false);
        if seen { HEARD.store(true, Ordering::Relaxed); }
    });
}

fn calm() -> bool { !settings::FULL.flashing || settings::FULL.reduce_motion }

/// Drawn over everything, every frame (after the interface's own overlay).
pub fn draw(g: &mut Game, dt: f32) {
    let (x0, w) = (-margin(), vw());
    let now = get_time();
    // When it's sent: on the title after a while of nobody choosing anything (and again every 10 minutes), and once
    // a session somewhere in the middle of a game.
    if TX.with(|t| t.get()).is_none() && STORM.with(|s| s.get()).is_none() {
        if g.screen == Screen::Title && g.title_t > 75.0 {
            let last = LAST_TITLE_TX.with(|l| l.get());
            if last < 0.0 || g.title_t - last > 600.0 { LAST_TITLE_TX.with(|l| l.set(g.title_t)); TX.with(|t| t.set(Some(now))); }
        }
        if g.screen == Screen::Play && !PLAYED_TX.with(|p| p.get()) {
            let (at, played) = PLAY.with(|p| { let (a, s) = p.get(); p.set((a, s + dt)); (a, s + dt) });
            if played > at { PLAYED_TX.with(|p| p.set(true)); TX.with(|t| t.set(Some(now))); }
        }
    }
    if let Some(t0) = TX.with(|t| t.get()) {
        let t = (now - t0) as f32;
        if t >= 0.0 {
            match mark(t) {
                None => TX.with(|t| t.set(None)),
                Some(on) => {
                    if calm() {
                        // Without flashing: a small red light in the corner does the talking instead.
                        draw_circle(x0 + w - 24.0, 24.0, 7.0, Color::new(1.0, 0.15, 0.1, if on { 0.95 } else { 0.12 }));
                    } else if on {
                        let k = if g.screen == Screen::Play { 0.55 } else { 0.78 };
                        draw_rectangle(x0, 0.0, w, VH, Color::new(0.0, 0.0, 0.0, k));
                    }
                }
            }
            // Leaving the title or the game stops it (it'll come again).
            if !matches!(g.screen, Screen::Title | Screen::Play) { TX.with(|t| t.set(None)); }
        }
    }
    // They came: it happens the next time the game is open.
    if HEARD.swap(false, Ordering::Relaxed) && STORM.with(|s| s.get()).is_none() { STORM.with(|s| s.set(Some(0.0))); TX.with(|t| t.set(None)); }
    let Some(st) = STORM.with(|s| s.get()) else { return };
    let st = st + dt;
    STORM.with(|s| s.set(Some(st)));
    const LEN: f32 = 20.0;
    let k = if st < 13.0 { 1.0 } else { (1.0 - (st - 13.0) / (LEN - 13.0)).max(0.0) };
    if st >= LEN {
        STORM.with(|s| s.set(None));
        finish(g);
        return;
    }
    let n = |v: f32| ((v * 12.9898).sin() * 43758.547).fract().abs();
    let tick = (st * if calm() { 1.0 } else { 9.0 }).floor();
    if calm() {
        // No flashing: the dark breathes slowly instead.
        draw_rectangle(x0, 0.0, w, VH, Color::new(0.0, 0.0, 0.0, k * (0.45 + 0.3 * (st * 1.3).sin())));
    } else {
        // Whole-screen flashes at most 3 a second (photosensitivity); only the tears in between go faster.
        let big = (st * 3.0).floor();
        if n(big) < 0.45 * k { draw_rectangle(x0, 0.0, w, VH, BLACK); }
        else if n(big + 1.7) < 0.25 * k {
            let c = if n(big + 2.3) < 0.5 { Color::new(0.9, 0.05, 0.1, 0.45) } else { Color::new(0.1, 0.9, 0.3, 0.4) };
            draw_rectangle(x0, 0.0, w, VH, c);
        }
        for b in 0..7 {
            if n(tick * 3.1 + b as f32) > 0.55 * k { continue; }
            let y = n(tick + b as f32 * 7.7) * VH;
            let h = 4.0 + n(tick + b as f32) * 40.0;
            let off = (n(tick * 2.0 + b as f32) - 0.5) * 120.0 * k;
            draw_rectangle(x0 + off, y, w, h, Color::new(n(b as f32), n(b as f32 + 1.0), n(b as f32 + 2.0), 0.35 * k));
        }
    }
    // What it says.
    let say = decode(VOICES[(tick as usize / 3) % VOICES.len()]);
    if k > 0.05 {
        let size = 40.0 + 30.0 * n(tick + 0.5);
        let tw = measure_text(&say, None, size as u16, 1.0).width;
        let (tx, ty) = (VW / 2.0 - tw / 2.0 + (n(tick + 4.0) - 0.5) * 200.0 * k, VH * (0.25 + 0.5 * n(tick + 9.0)));
        draw_text(&say, tx + 3.0, ty, size, Color::new(0.9, 0.05, 0.1, 0.6 * k));
        draw_text(&say, tx - 3.0, ty, size, Color::new(0.1, 0.9, 0.3, 0.6 * k));
        draw_text(&say, tx, ty, size, Color::new(1.0, 1.0, 1.0, 0.9 * k));
    }
}

/// It's over. Everything is normal again. Except the note.
fn finish(g: &mut Game) {
    let _ = std::fs::write(marker(), b"8.0");
    let note = unb64(NOTE);
    let name = "8.0.txt";
    // On the desktop only if the game was allowed to make files there (the first-launch question); otherwise it waits
    // in the game's own folder.
    let path = if g.meta.allowed == Some(true) { platform::desktop().join(name) } else { platform::data_dir().join(name) };
    if std::fs::write(&path, note).is_ok() {
        g.log.push(String::from("..."));
        if g.meta.allowed != Some(true) { g.status = format!("{}", path.display()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_it_should() {
        assert!(decode(SIGNAL).starts_with("CURL HTTPS://HOLLOW-HOURS-MP.JDJ212223.WORKERS.DEV/8.0 THERE"), "{}", decode(SIGNAL));
        assert!(decode(SIGNAL).ends_with("DESKTOP"));
        for v in VOICES { assert!(!decode(v).contains('?'), "{v}"); }
        assert!(unb64(NOTE).contains("1 of 4"));
        // Never faster than 2 changes a second.
        assert!(steps().iter().all(|s| s.1 >= 0.25));
        assert!(length() > 60.0 && length() < 600.0, "{}", length());
    }
}
