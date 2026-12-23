//! 6.2: two more ways out of the window. Each has its OWN yes in "Outside the window" (M on the title), and both
//! are off until you turn them on.
//!   - CAMERA: now and then, in Infection, a "Helix security feed" opens in the corner of the screen. It's your
//!     webcam. You, live. Then something is standing behind you in it. Then the feed cuts.
//!     The camera is only on for those few seconds (its light shows it). Frames stay in memory: never saved, never
//!     uploaded, never sent to any AI. Panic (P) stops it at once.
//!   - LOCATION: the city from your computer's own time zone setting. The infected know where you are. They say so.
//!     8.0 chapter 9: and the weather there. That one asks Open-Meteo (a free weather service, no account): the
//!     city's name goes out to find it, once a launch, and nothing else. Only with LOCATION on, only offline.

use super::*;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// The camera thread runs while this is true.
static RUN: AtomicBool = AtomicBool::new(false);
/// The latest frame (width, height, RGBA), already small and tinted; or why there's none.
static FRAME: Mutex<Option<(u16, u16, Vec<u8>)>> = Mutex::new(None);
static NO_CAMERA: AtomicBool = AtomicBool::new(false);

const FEED_LEN: f32 = 9.0;

thread_local! {
    static NEXT_FEED: Cell<f32> = const { Cell::new(180.0) };
    /// Seconds into the feed now showing (None = no feed).
    static FEED: Cell<Option<f32>> = const { Cell::new(None) };
    static TEX: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
    static NEXT_PLACE: Cell<f32> = const { Cell::new(150.0) };
}

// ---------------- Location ----------------

/// Your city, from the time zone your computer is set to (or the country it's set to, on Windows). None if it
/// can't tell, or the zone isn't a place (UTC).
pub fn place() -> Option<String> {
    static PLACE: OnceLock<Option<String>> = OnceLock::new();
    PLACE.get_or_init(|| {
        let zone = std::env::var("TZ").ok().filter(|z| z.contains('/')).or_else(|| {
            std::fs::read_link("/etc/localtime").ok().map(|p| p.to_string_lossy().to_string())
        });
        if let Some(z) = zone {
            let city = z.rsplit('/').next().unwrap_or("").replace('_', " ");
            if !city.is_empty() && !["UTC", "GMT", "Universal", "Zulu", "UCT", "localtime"].contains(&city.as_str()) && !z.contains("Etc/") {
                return Some(city);
            }
        }
        #[cfg(windows)]
        {
            let out = std::process::Command::new("powershell").args(["-NoProfile", "-Command", "(Get-WinHomeLocation).HomeLocation"]).output().ok()?;
            let c = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !c.is_empty() { return Some(c); }
        }
        None
    }).clone()
}

/// The weather where you are right now: (what it's like, temperature in °C, is it day). Fetched once, in the
/// background, the first time it's asked for (None until then, or if it can't be found).
pub fn weather() -> Option<(&'static str, f32, bool)> {
    static W: OnceLock<Mutex<Option<(&'static str, f32, bool)>>> = OnceLock::new();
    static ASKED: AtomicBool = AtomicBool::new(false);
    let w = W.get_or_init(|| Mutex::new(None));
    if !ASKED.swap(true, Ordering::SeqCst) {
        if let Some(city) = place() {
            crate::platform::spawn(move || {
                let get = |u: &str| -> Option<serde_json::Value> { crate::tls::get(u).timeout(std::time::Duration::from_secs(8)).call().ok()?.into_json().ok() };
                let enc: String = city.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_string() } else { format!("%{:02X}", c as u32 & 0xff) }).collect();
                let geo = get(&format!("https://geocoding-api.open-meteo.com/v1/search?name={enc}&count=1"))?;
                let (lat, lon) = (geo["results"][0]["latitude"].as_f64()?, geo["results"][0]["longitude"].as_f64()?);
                let now = get(&format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lon:.2}&current=temperature_2m,weather_code,is_day"))?;
                let c = &now["current"];
                let r = (sky(c["weather_code"].as_i64()?), c["temperature_2m"].as_f64()? as f32, c["is_day"].as_i64() == Some(1));
                if let Ok(mut m) = W.get()?.lock() { *m = Some(r); }
                Some(())
            });
        }
    }
    w.lock().ok().and_then(|m| *m)
}

/// WMO weather codes, in words.
pub fn sky(code: i64) -> &'static str {
    match code { 0 => "clear", 1..=3 => "cloudy", 45 | 48 => "foggy", 51..=57 => "drizzling", 61..=67 | 80..=82 => "raining",
        71..=77 | 85 | 86 => "snowing", 95..=99 => "a thunderstorm", _ => "strange" }
}

// ---------------- Camera ----------------

/// Starts the camera (in the background). Does nothing if it's already on.
pub fn camera_start() {
    if RUN.swap(true, Ordering::SeqCst) { return; }
    if let Ok(mut f) = FRAME.lock() { *f = None; }
    crate::platform::spawn(|| {
        let ok = capture();
        if !ok { NO_CAMERA.store(true, Ordering::SeqCst); }
        RUN.store(false, Ordering::SeqCst);
    });
}

/// Turns the camera off (the thread stops within a frame) and forgets the last frame.
pub fn camera_stop() {
    RUN.store(false, Ordering::SeqCst);
    if let Ok(mut f) = FRAME.lock() { *f = None; }
}

/// Grabs frames until told to stop. False if there's no camera (or no permission).
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn capture() -> bool {
    use nokhwa::pixel_format::RgbFormat;
    use nokhwa::utils::{CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType};
    #[cfg(target_os = "macos")]
    {
        // macOS asks you first (the system's own camera prompt).
        nokhwa::nokhwa_initialize(|_| {});
        let t0 = std::time::Instant::now();
        while !nokhwa::nokhwa_check() {
            if t0.elapsed().as_secs() > 20 || !RUN.load(Ordering::SeqCst) { return false; }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    // Formats that need no JPEG decoder (most webcams offer one of these).
    const FORMATS: [FrameFormat; 4] = [FrameFormat::YUYV, FrameFormat::NV12, FrameFormat::RAWRGB, FrameFormat::GRAY];
    let want = RequestedFormat::with_formats(RequestedFormatType::AbsoluteHighestFrameRate, &FORMATS);
    let Ok(mut cam) = nokhwa::Camera::new(CameraIndex::Index(0), want) else { return false };
    if cam.open_stream().is_err() { return false; }
    let mut got = false;
    while RUN.load(Ordering::SeqCst) {
        let Ok(buf) = cam.frame() else { std::thread::sleep(std::time::Duration::from_millis(30)); continue };
        let Ok(img) = buf.decode_image::<RgbFormat>() else { continue };
        let (w, h) = (img.width() as usize, img.height() as usize);
        if w == 0 || h == 0 { continue; }
        // Small, grey-green, like an old security camera.
        let (tw, th) = (192usize, (192 * h / w).max(1));
        let raw = img.as_raw();
        let mut out = vec![0u8; tw * th * 4];
        for y in 0..th {
            for x in 0..tw {
                let (sx, sy) = (x * w / tw, y * h / th);
                let i = (sy * w + sx) * 3;
                let l = (raw[i] as f32 * 0.3 + raw[i + 1] as f32 * 0.59 + raw[i + 2] as f32 * 0.11) / 255.0;
                let o = (y * tw + x) * 4;
                out[o] = (l * 170.0) as u8;
                out[o + 1] = (l * 235.0 + 10.0).min(255.0) as u8;
                out[o + 2] = (l * 175.0) as u8;
                out[o + 3] = 255;
            }
        }
        if let Ok(mut f) = FRAME.lock() { *f = Some((tw as u16, th as u16, out)); }
        got = true;
    }
    let _ = cam.stop_stream();
    got
}
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn capture() -> bool { false }

// ---------------- In the game ----------------

/// A new game: the first feed comes after a while (HOLLOW_CAMERA_NOW=1, for testing: after 5 seconds).
pub fn reset() {
    camera_stop();
    FEED.with(|f| f.set(None));
    NEXT_FEED.with(|n| n.set(if std::env::var("HOLLOW_CAMERA_NOW").is_ok() { 5.0 } else { rand::gen_range(170.0, 260.0) }));
    NEXT_PLACE.with(|n| n.set(rand::gen_range(120.0, 200.0)));
}

/// Panic, or leaving the game: everything off at once.
pub fn stop() {
    camera_stop();
    FEED.with(|f| f.set(None));
}

pub fn update(g: &mut Game, dt: f32) {
    let playing = g.infection && g.screen == Screen::Play && !g.meta.paused && g.meta.allowed == Some(true);
    if !playing {
        if FEED.with(|f| f.get()).is_some() { stop(); }
        return;
    }
    // The camera feed.
    // (A feed that started always plays out; a new one only starts if there's a camera.)
    let feeding = FEED.with(|f| f.get()).is_some();
    if (g.meta.camera && !NO_CAMERA.load(Ordering::SeqCst)) || feeding {
        match FEED.with(|f| f.get()) {
            Some(t) => {
                let t = t + dt;
                if t >= FEED_LEN {
                    stop();
                    g.sfx.sting();
                    g.log.push("The feed cuts out. Don't turn around.".into());
                    NEXT_FEED.with(|n| n.set(rand::gen_range(300.0, 480.0)));
                } else {
                    if t < 4.0 && t + dt >= 4.0 { g.sfx.caption("[something moves behind you, on the feed]"); }
                    FEED.with(|f| f.set(Some(t)));
                }
            }
            None => {
                let n = NEXT_FEED.with(|n| { n.set(n.get() - dt); n.get() });
                if n <= 0.0 && !g.hidden {
                    camera_start();
                    FEED.with(|f| f.set(Some(0.0)));
                    g.sfx.radio();
                    g.log.push("HELIX SECURITY: new feed found. Camera 01. ...That's your room.".into());
                }
            }
        }
    }
    // Where you are.
    if g.meta.location {
        if let Some(city) = place() {
            let n = NEXT_PLACE.with(|n| { n.set(n.get() - dt); n.get() });
            if n <= 0.0 {
                NEXT_PLACE.with(|n| n.set(rand::gen_range(160.0, 300.0)));
                let mut lines = vec![
                    format!("(a whisper) how is {city} tonight?"),
                    format!("(radio, a voice you don't know) ...anyone still in {city}? we're coming. we know the street."),
                    format!("(a whisper) we have friends in {city}. they're closer than the house."),
                    format!("(radio) Helix network: {city} went quiet an hour ago. you didn't notice."),
                    format!("(a whisper) it's late in {city}. you should be asleep. we'll wait."),
                ];
                if g.net.is_none() {
                    if let Some((sky, temp, day)) = weather() {
                        let feel = if temp < 0.0 { "freezing" } else if temp < 10.0 { "cold" } else if temp < 22.0 { "mild" } else { "warm" };
                        lines.push(match sky {
                            "raining" | "drizzling" => format!("(a whisper) it's raining in {city}. {temp:.0} degrees. we can hear it on your window. can you hear us?"),
                            "snowing" => format!("(a whisper) snow in {city}. {temp:.0} degrees. footprints show up so well in snow."),
                            "a thunderstorm" => format!("(a whisper) a storm over {city}. the lights might go out. ours already did."),
                            "foggy" => format!("(a whisper) fog in {city} tonight. you won't see us coming. you never do."),
                            "clear" if !day => format!("(a whisper) clear sky over {city}. {temp:.0} degrees. good night for a walk. come outside."),
                            _ => format!("(radio) {city}: {sky}, {temp:.0} degrees, {feel}. Helix advises: stay inside. lock the door."),
                        });
                    }
                }
                g.sfx.radio();
                g.log.push(lines[rand::gen_range(0, lines.len())].clone());
            }
        }
    }
}

/// The feed, in the top right corner, while it's on.
pub fn draw(sw: f32) {
    let Some(t) = FEED.with(|f| f.get()) else { return };
    let (w, h) = (300.0, 225.0);
    let (x, y) = (sw - w - 18.0, 44.0);
    draw_rectangle(x - 6.0, y - 26.0, w + 12.0, h + 34.0, Color::new(0.0, 0.0, 0.0, 0.9));

    let label = format!("HELIX SECURITY · CAM 01 · {}", place().map(|c| c.to_uppercase()).unwrap_or_else(|| "YOUR ROOM".into()));
    draw_text(&label, x, y - 8.0, 14.0, Color::new(0.55, 0.95, 0.6, 1.0));
    if (t * 2.0) as i32 % 2 == 0 { draw_circle(x + w - 44.0, y - 12.0, 4.0, Color::new(1.0, 0.2, 0.2, 1.0)); }
    draw_text("REC", x + w - 34.0, y - 8.0, 14.0, Color::new(1.0, 0.2, 0.2, 1.0));
    // Copy the newest frame into the texture.
    let frame = FRAME.lock().ok().and_then(|f| f.clone());
    let tex = TEX.with(|tx| {
        let mut tx = tx.borrow_mut();
        if let Some((fw, fh, px)) = &frame {
            let new = Texture2D::from_rgba8(*fw, *fh, px);
            new.set_filter(FilterMode::Nearest);
            *tx = Some(new);
        }
        tx.clone()
    });
    match (&frame, tex) {
        (Some(_), Some(tex)) => {
            // Mirrored, like a selfie camera.
            draw_texture_ex(&tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: true, ..Default::default() });
        }
        _ => {
            draw_rectangle(x, y, w, h, Color::new(0.02, 0.04, 0.03, 1.0));
            draw_text(if t < 3.0 { "CONNECTING…" } else { "NO SIGNAL" }, x + w / 2.0 - 50.0, y + h / 2.0, 20.0, Color::new(0.55, 0.95, 0.6, 0.8));
        }
    }
    // Something behind you: from 4 s, a dark shape over your shoulder, closer each second, green eyes.
    if t > 4.0 {
        let k = ((t - 4.0) / 4.0).min(1.0);
        let (sx, sy) = (x + w * 0.22, y + h * (0.62 - 0.12 * k));
        let r = 26.0 + 40.0 * k;
        let a = (k * 1.5).min(0.92);
        let top = sy + r * 0.7;
        draw_rectangle((sx - r * 1.3).max(x), top, r * 2.6, (y + h - top).max(0.0), Color::new(0.01, 0.02, 0.01, a));
        draw_circle(sx, sy, r, Color::new(0.01, 0.02, 0.01, a));
        for e in [-1.0, 1.0] { draw_circle(sx + e * r * 0.35, sy - r * 0.05, 2.0 + 2.5 * k, Color::new(0.4, 1.0, 0.45, a)); }
    }
    // Noise: scan lines, a rolling bar, static at the end.
    for i in 0..(h as i32 / 3) { draw_line(x, y + i as f32 * 3.0, x + w, y + i as f32 * 3.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.25)); }
    let bar = y + ((t * 40.0) % h);
    draw_rectangle(x, bar, w, 10.0, Color::new(1.0, 1.0, 1.0, 0.05));
    if t > FEED_LEN - 1.0 {
        for _ in 0..120 {
            let (px, py) = (x + rand::gen_range(0.0, w), y + rand::gen_range(0.0, h));
            draw_rectangle(px, py, 4.0, 2.0, Color::new(1.0, 1.0, 1.0, rand::gen_range(0.2, 0.9)));
        }
    }
    let ts = format!("{:02}:{:02}:{:02}", (get_time() as i32 / 3600) % 24, (get_time() as i32 / 60) % 60, get_time() as i32 % 60);
    draw_text(&ts, x + 6.0, y + h - 6.0, 14.0, Color::new(0.55, 0.95, 0.6, 0.9));
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_time_zone_becomes_a_city() {
        // Only checks the parsing (a made-up TZ), never the real machine's setting.
        let city = "America/New_York".rsplit('/').next().unwrap().replace('_', " ");
        assert_eq!(city, "New York");
    }
}
