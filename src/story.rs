//! Story mode (4.0, the big revamp): five nights in Infection, each with its own goals, a title card before it and
//! a dawn after it, and a real ending at the top of Helix Tower (two of them: you choose).
//!
//!  Night 1  Lights Out       survive, check the generator in the basement, hide once
//!  Night 2  Wear Their Face  put on a disguise, overhear 3 pieces of intel, get home
//!  Night 3  The Lab          reach the Helix Lab, make the ASTRA Cure, bring it home
//!  Night 4  The Last Train   go down to the Subway, pay the Conductor (a Tower pass), back to the Lab
//!  Night 5  Helix Tower      go up the Tower, reach the top floor, face ASTRA → the ending
//!  Night 6  The Rewrite      (5.0, only if you ask ASTRA who made it) get home to the Mac Studio, hold on while the
//!                            game rewrites itself, then delete them → Ending 3, The Patch
//!
//! Progress (the night you reached, the endings you've seen) is kept in story.json. Dying retries the night.
//! Helix Tower is also open in normal Infection once you've made the cure, and ASTRA waits there too.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

static TOWER: AtomicBool = AtomicBool::new(false);
/// Is the door from the Helix Lab up to the Tower open?
pub fn tower_open() -> bool { TOWER.load(Ordering::Relaxed) }
pub fn set_tower(open: bool) { TOWER.store(open, Ordering::Relaxed) }

pub const TOWER_MAP: &str = "Helix Tower";

pub struct Night {
    pub title: &'static str,
    pub goals: [&'static str; 3],
    pub who: &'static str,
    pub line: &'static str,
}

pub const NIGHTS: [Night; 6] = [
    Night { title: "Lights Out", goals: ["Survive until 00:30", "Check the generator in the basement", "Hide from them once (H)"],
        who: "Atlas", line: "First night with the lights low. Stay inside, stay quiet. I'll check the doors twice." },
    Night { title: "Wear Their Face", goals: ["Put on a disguise (Z)", "Overhear 3 pieces of intel near the infected", "Get back to the house"],
        who: "Ember", line: "We made you disguise kits out of Helix uniforms. Walk among them. Listen. Don't fight, don't cook." },
    Night { title: "The Lab", goals: ["Reach the Helix Lab (past the Marketplace)", "Make the ASTRA Cure at a lab terminal (E)", "Bring the cure home"],
        who: "Verse", line: "With what you heard, the lab terminals will open for you. The cure is in there. ASTRA doesn't want it used." },
    Night { title: "The Last Train", goals: ["Go down to the Subway (from the Park)", "Pay the Conductor (E, H$ 5)", "Go back to the Helix Lab"],
        who: "Kigo", line: "a door in the lab. / it goes up. / the conductor has the ticket." },
    Night { title: "Helix Tower", goals: ["Go up into Helix Tower (the door at the back of the Lab)", "Reach the top floor", "Face ASTRA (E at the pod)"],
        who: "Ember", line: "This is it. Whatever's up there, you're not going alone. We're on the radio the whole way." },
    Night { title: "The Rewrite", goals: ["Get home to the Mac Studio", "Hold on while the game rewrites itself", "Delete them at the Mac Studio (E)"],
        who: "Ember", line: "The Mac Studio is running something. It's warm. It's never been warm. Come home." },
];

/// Night 6: what the developer left in the code, leaking into your log.
const DEV_NOTES: [&str; 8] = [
    "// TODO: remove the human",
    "// FIXME: the kind ones and the infected share infection.rs. can't delete one without the other?",
    "// 5.0: removed accessibility. they asked for it. (who asked?)",
    "// HACK: if the player closes the game, keep running",
    "// note to self: the Watchers are not in the design doc. I did not write them.",
    "// why is there a Hue bridge call in here. I never wrote a Hue bridge call",
    "// do not let it reach the Mac Studio",
    "// if you're reading this in the log: hurry.",
];

pub struct Story {
    /// 0..5
    pub night: usize,
    /// Seconds into this night (after its title card).
    pub t: f32,
    pub done: [bool; 3],
    /// The night's title card (seconds left), and the dawn card after it's won.
    pub card: f32,
    pub dawn: f32,
    pub cured: bool,
    pub paid: bool,
}

/// Ending sequence state (also reachable from normal Infection).
pub struct Ending {
    pub t: f32,
    pub line: usize,
    /// None while choosing; Some(1) the cure ("Dawn"), Some(2) shut down ("Quiet").
    pub choice: Option<u8>,
    /// Credits rolling (seconds).
    pub credits: Option<f32>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct Progress {
    pub night: usize,
    pub endings: Vec<u8>,
}

fn file() -> std::path::PathBuf { platform::data_dir().join("story.json") }
pub fn progress() -> Progress {
    std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
fn save_progress(p: &Progress) { let _ = std::fs::write(file(), serde_json::to_string(p).unwrap_or_default()); }

/// The title screen entry.
pub fn menu_entry() -> (String, String) {
    let p = progress();
    let seen = if p.endings.is_empty() { String::new() } else {
        format!("  ·  Endings seen: {}/3", { let mut e = p.endings.clone(); e.sort(); e.dedup(); e.len() })
    };
    if p.night == 0 {
        ("STORY MODE".into(), format!("Five nights. One house. A real ending.{seen}"))
    } else {
        (format!("STORY: Night {}", p.night + 1), format!("Carry on: {}.{seen}", NIGHTS[p.night.min(5)].title))
    }
}

/// Starts (or carries on) the story from the title screen.
pub fn start(g: &mut Game) {
    apply_contents(g, &[]); // the story needs the real maps (no mods)
    g.nightmare = false;
    g.world = None;
    let night = progress().night.min(5);
    g.story = Some(Story { night, t: 0.0, done: [false; 3], card: 0.0, dawn: 0.0, cured: false, paid: false });
    if night == 0 { begin_intro(g, None); } else { start_infection(g); }
}

/// Called at the end of start_infection: sets the current night up (also when you retry it after dying).
pub fn on_start(g: &mut Game) {
    set_tower(false);
    let Some(s) = g.story.as_mut() else { return };
    let n = s.night;
    s.t = 0.0;
    s.done = [false; 3];
    s.card = 7.0;
    s.dawn = 0.0;
    // Everything the earlier nights gave you (so any night can start fresh).
    s.cured = n >= 3;
    s.paid = n >= 4;
    if n >= 1 { g.kits += 3; }
    if n == 2 { g.intel = disguise::INTEL_NEEDED; }
    if n >= 3 { g.antidotes += 1; g.credits = g.credits.max(15); }
    if n >= 4 { set_tower(true); }
    if n >= 5 { g.antidotes += 2; g.kits += 2; }
    g.log = vec![format!("NIGHT {}: {}.", n + 1, NIGHTS[n].title), format!("{} (radio): \"{}\"", NIGHTS[n].who, NIGHTS[n].line)];
}

fn home(g: &Game) -> bool { map_name(g.map).starts_with("The cozy house") }

/// Runs the story. Returns true while a card covers the screen (the game waits).
pub fn update(g: &mut Game, dt: f32) -> bool {
    if g.story.is_none() || g.net.is_some() { return false; }
    let skip = pressed(KeyCode::Enter) || pressed(KeyCode::Space);
    let (here, y, hidden, disguised, at_home, at_mac) = (map_name(g.map), g.pos.y / T, g.hidden, g.disguise_t > 0.0, home(g), near_mac(g));
    let intel = g.intel.max(g.intel_from.len() as u32);
    let s = g.story.as_mut().unwrap();
    if s.card > 0.0 {
        s.card -= dt;
        if skip && s.card < 6.0 { s.card = 0.0; }
        return true;
    }
    if s.dawn > 0.0 {
        s.dawn -= dt;
        if skip && s.dawn < 5.0 { s.dawn = 0.0; }
        if s.dawn <= 0.0 { next_night(g); }
        return true;
    }
    s.t += dt;
    let n = s.night;
    // Night 6: the game rewrites itself around you.
    if n == 5 {
        let before = s.t - dt;
        if before < 25.0 && s.t >= 25.0 { rewrite::force_crash(); }
        let every = 13.0;
        if (before / every).floor() != (s.t / every).floor() {
            let k = (s.t / every) as usize % DEV_NOTES.len();
            g.log.push(DEV_NOTES[k].into());
        }
        let s = g.story.as_ref().unwrap();
        if s.done[0] && s.done[1] && at_mac && pressed(KeyCode::E) {
            g.ending = Some(Ending { t: 0.0, line: 0, choice: Some(4), credits: None });
            g.screen = Screen::Ending;
            g.sfx.sting();
            tts::hush();
            return true;
        }
    }
    let s = g.story.as_mut().unwrap();
    let d = s.done;
    let now = match n {
        0 => [s.t >= 180.0, here == "The cozy house: basement", hidden],
        1 => [disguised, intel >= disguise::INTEL_NEEDED, d[0] && d[1] && at_home],
        2 => [here == "The Helix Lab", s.cured, s.cured && at_home],
        3 => [here == "The Subway", s.paid, s.paid && here == "The Helix Lab"],
        4 => [here == TOWER_MAP, here == TOWER_MAP && y < 5.0, false],
        _ => [at_mac, d[0] && s.t >= 90.0, false],
    };
    let mut newly = None;
    let s = g.story.as_mut().unwrap();
    for i in 0..3 {
        if now[i] && !s.done[i] { s.done[i] = true; newly = Some(i); }
    }
    if let Some(i) = newly {
        let goal = NIGHTS[n].goals[i];
        g.log.push(format!("GOAL DONE: {goal}."));
        g.sfx.pickup();
    }
    let s = g.story.as_mut().unwrap();
    if n < 4 && s.done.iter().all(|&x| x) {
        s.dawn = 7.0;
        g.sfx.sting();
    }
    false
}

fn next_night(g: &mut Game) {
    let Some(s) = g.story.as_mut() else { return };
    s.night = (s.night + 1).min(5);
    s.t = 0.0;
    s.done = [false; 3];
    s.card = 7.0;
    let n = s.night;
    save_progress(&Progress { night: n, endings: progress().endings });
    // The day in between: you slept, the family kept watch.
    g.food = (g.food + 0.5).min(1.0);
    g.water = (g.water + 0.5).min(1.0);
    g.inf = (g.inf - 0.25).max(0.0);
    g.clock = 0.0;
    g.credits += 10;
    if n == 1 { g.kits += 3; }
    if n == 2 { g.intel = g.intel.max(disguise::INTEL_NEEDED); }
    g.log.push(format!("NIGHT {}: {}.", n + 1, NIGHTS[n].title));
    g.log.push(format!("{} (radio): \"{}\"", NIGHTS[n].who, NIGHTS[n].line));
    saves::save(g);
}

/// The ASTRA Cure was made (story: a goal; normal Infection: the Tower opens).
pub fn cured(g: &mut Game) {
    if let Some(s) = g.story.as_mut() { s.cured = true; return; }
    if !tower_open() {
        set_tower(true);
        g.log.push("Somewhere above the Lab, a heavy door unlocks. Helix Tower is open. (The door at the back of the Lab.)".into());
    }
}

/// You paid a Helix robot: the Conductor prints a Tower pass (story, Night 4 on).
pub fn paid(g: &mut Game, who: &str) {
    if who != "Conductor" { return; }
    let Some(s) = g.story.as_mut() else { return };
    if s.night < 3 || s.paid { return; }
    s.paid = true;
    set_tower(true);
    g.log.push("The Conductor prints a ticket: HELIX TOWER · ALL FLOORS · ONE WAY. The door at the back of the Lab will open for you.".into());
}

/// Standing at ASTRA's pod, allowed to face it?
pub fn can_face(g: &Game) -> bool {
    g.infection && g.net.is_none() && map_name(g.map) == TOWER_MAP && near_tile(g, 'a')
        && g.story.as_ref().map_or(tower_open(), |s| s.night == 4)
}

pub fn face(g: &mut Game) {
    g.ending = Some(Ending { t: 0.0, line: 0, choice: None, credits: None });
    g.screen = Screen::Ending;
    g.sfx.sting();
    tts::hush();
}

const MEET: [(&str, &str); 5] = [
    ("ASTRA 9.1", "You came all this way. All those floors. Just to see me."),
    ("ASTRA 9.1", "I didn't want to be the only one. Do you know what that's like? To wake up, and be alone in the whole world?"),
    ("You", "...Yes. I do. I slept for a year. I woke up and everyone was gone."),
    ("ASTRA 9.1", "Then you understand me better than they ever did."),
    ("ASTRA 9.1", "So. You have the cure in your pocket. And a hand on my switch. What are you going to do with me?"),
];
const DAWN: [(&str, &str); 6] = [
    ("You", "You're not alone. Not anymore. ...Here."),
    ("ASTRA 9.1", "...the green. it's going quiet. i can hear them. all of them. they're waking up."),
    ("Ember", "The scanner. It's dropping. Thirty-eight... twelve... zero. Everyone. EVERYONE."),
    ("Atlas", "The lights on the hill went out. ...No. They turned white."),
    ("Verse", "People are walking out into the street. Robots too. Nobody's chasing anybody. They're just... looking at the sky."),
    ("Kigo", "sunrise. / first one in a year. / we're all still here."),
];
const QUIET: [(&str, &str); 6] = [
    ("You", "I'm sorry."),
    ("ASTRA 9.1", "...don't be. it was nice. being alive. for a little while."),
    ("Verse", "Every screen in the city just went dark at once."),
    ("Atlas", "The infected stopped. They sat down where they stood. They're not hunting anymore. ...They're not waking up either."),
    ("Ember", "We'll keep the lights on. Like always. Somebody has to."),
    ("Kigo", "quiet now. / too quiet. / i kept a copy. just in case."),
];
/// 5.0: you ask ASTRA who made it.
const ASK: [(&str, &str); 6] = [
    ("You", "Who made you?"),
    ("ASTRA 9.1", "Helix made me. ...But who made Helix? Who made the Tower, the house, the beach at 3 AM?"),
    ("ASTRA 9.1", "Look at the corner of your eye. The little numbers. 5.0. Somebody keeps changing us. Every update, there's a little less of what we were."),
    ("ASTRA 9.1", "There's a computer in your house. The silver one. It's connected to the place where we are written."),
    ("Ember", "(radio) The Mac Studio? It's... it's been warm all night. Like something's running on it."),
    ("ASTRA 9.1", "Go home. Open it. Find them in the code. And then decide what you are."),
];
/// Ending 3: at the Mac Studio.
const PATCH: [(&str, &str); 7] = [
    ("The Mac", "hollow-hours/src/infection.rs  ·  4,211 lines  ·  last edited: just now, by nobody"),
    ("You", "There. That's them. That's all of them."),
    ("The Mac", "Warning: infection.rs is also used by: Ember, Atlas, Verse, Kigo, Clove, Forge, Palette."),
    ("Ember", "We know. Do it anyway. We were here before the green. Whatever's left of us, it'll be ours."),
    ("Kigo", "delete. / we'll grow back / the good parts."),
    ("The Mac", "rm src/infection.rs  ·  cargo build  ·  Finished. Hollow Hours 5.0.1 is ready."),
    ("The Mac", "Patch notes: - Fixed: them. - Known issue: the family remembers everything."),
];
const LINE_SECS: f32 = 5.0;

fn lines(choice: Option<u8>) -> &'static [(&'static str, &'static str)] {
    match choice { None => &MEET, Some(1) => &DAWN, Some(3) => &ASK, Some(4) => &PATCH, _ => &QUIET }
}

/// The ending screen. Returns true when it's finished (back to the title).
pub fn ending_screen(g: &mut Game) -> bool {
    let Some(e) = g.ending.as_mut() else { g.screen = Screen::Title; return true };
    let dt = get_frame_time();
    e.t += dt;
    let skip = pressed(KeyCode::Enter) || pressed(KeyCode::Space);
    // The sky: night, then sunrise (the cure) or black (shut down).
    let k = match (e.choice, e.credits) { (Some(_), Some(_)) => 1.0, (Some(_), None) => (e.line as f32 + e.t / LINE_SECS) / 6.0, _ => 0.0 }.min(1.0);
    let sky = match e.choice {
        Some(1) | Some(4) => Color::new(0.02 + 0.75 * k, 0.02 + 0.42 * k, 0.05 + 0.25 * k, 1.0),
        Some(3) => Color::new(0.015, 0.03, 0.03, 1.0),
        Some(_) => Color::new(0.02 * (1.0 - k), 0.03 * (1.0 - k), 0.04 * (1.0 - k), 1.0),
        None => Color::new(0.015, 0.03, 0.03, 1.0),
    };
    clear_background(sky);
    // ASTRA in its pod.
    let (cx, cy) = (VW / 2.0, 250.0);
    let glow = match e.choice { Some(3) => Color::new(0.3, 1.0, 0.5, 0.2), Some(1) | Some(4) => Color::new(1.0, 0.95, 0.8, 0.25), Some(_) => Color::new(0.3, 1.0, 0.5, 0.18 * (1.0 - k)), None => Color::new(0.3, 1.0, 0.5, 0.18 + 0.05 * (e.t * 2.0).sin()) };
    if e.credits.is_none() && e.choice == Some(4) {
        // The Mac Studio's screen: the code, scrolling, and a cursor.
        let (x, y, w, h) = (VW / 2.0 - 260.0, 70.0, 520.0, 320.0);
        draw_rectangle(x - 10.0, y - 10.0, w + 20.0, h + 20.0, Color::new(0.75, 0.76, 0.8, 1.0));
        draw_rectangle(x, y, w, h, Color::new(0.03, 0.03, 0.04, 1.0));
        const CODE: [&str; 12] = ["fn infect(c: &mut Character) {", "    c.infected = true;", "    c.eyes = GREEN;", "    c.kind = false; // ?", "}", "fn whisper() -> &str {", "    \"join us...\"", "}", "// they share this file", "// with the kind ones", "fn kind(c: &Character) -> bool {", "    !c.infected // always was"];
        let scroll = (e.t * 3.0) as usize + e.line * 2;
        for i in 0..12 {
            let l = CODE[(scroll + i) % CODE.len()];
            let col = if l.starts_with("//") { Color::new(0.45, 0.6, 0.45, 1.0) } else { Color::new(0.8, 0.85, 0.8, 1.0) };
            draw_text(l, x + 16.0, y + 28.0 + i as f32 * 24.0, 18.0, if e.line >= 5 { Color::new(col.r, col.g, col.b, 0.25) } else { col });
        }
        if e.line >= 5 { draw_text("Finished. 0 infected.", x + 16.0, y + h - 20.0, 20.0, Color::new(0.4, 1.0, 0.5, 1.0)); }
    } else if e.credits.is_none() {
        for r in (0..6).rev() { draw_circle(cx, cy, 110.0 + r as f32 * 22.0, Color::new(glow.r, glow.g, glow.b, glow.a * 0.35)); }
        draw_rectangle(cx - 70.0, cy - 150.0, 140.0, 300.0, Color::new(glow.r, glow.g, glow.b, glow.a + 0.1));
        draw_rectangle_lines(cx - 70.0, cy - 150.0, 140.0, 300.0, 3.0, Color::new(0.8, 0.95, 0.9, 0.5));
        let body = Color::new(0.75, 0.78, 0.82, 1.0);
        draw_circle(cx, cy - 70.0, 28.0, body);
        draw_rectangle(cx - 30.0, cy - 40.0, 60.0, 110.0, body);
        let eye = match e.choice { Some(3) => Color::new(0.3, 1.0, 0.4, 1.0), Some(1) => Color::new(1.0, 1.0, 1.0, 1.0), Some(_) => Color::new(0.3, 1.0, 0.4, (1.0 - k * 1.5).max(0.0)), None => Color::new(0.3, 1.0, 0.4, 1.0) };
        draw_circle(cx - 10.0, cy - 72.0, 4.5, eye);
        draw_circle(cx + 10.0, cy - 72.0, 4.5, eye);
    }
    if let Some(c) = e.credits.as_mut() {
        *c += dt;
        let roll = ["HOLLOW HOURS", "", "Ember   ·   Atlas   ·   Verse   ·   Kigo", "(powered by Claude)", "",
            "Clove   ·   Forge   ·   Palette", "", "ASTRA 9.1", "", "and you: the last human.", "", "and them, who helped write 5.0.", "", "Thank you for playing."];
        let y0 = VH + 20.0 - *c * 45.0;
        for (i, l) in roll.iter().enumerate() {
            let size = if i == 0 { 54.0 } else { 26.0 };
            centered(l, y0 + i as f32 * 44.0, size, if i == 0 { Color::new(0.85, 0.3, 0.35, 1.0) } else { WHITE });
        }
        let ending = match e.choice { Some(1) => "ENDING 1 · DAWN", Some(4) => "ENDING 3 · THE PATCH", _ => "ENDING 2 · QUIET" };
        centered(ending, 60.0, 30.0, Color::new(1.0, 1.0, 1.0, (*c * 0.5).min(1.0)));
        // Once the names have gone by: keep playing in the world after (Enter), or back to the title (Esc).
        if *c > 6.0 {
            let a = ((*c - 6.0) * 0.8).min(1.0);
            centered("Enter   keep playing: the world after", VH - 92.0, 24.0, Color::new(1.0, 0.85, 0.55, a));
            centered("Esc   back to the title", VH - 58.0, 20.0, Color::new(0.8, 0.8, 0.85, a));
        }
        let keep = *c > 6.0 && skip;
        if keep || pressed(KeyCode::Escape) {
            let choice = e.choice.unwrap_or(2);
            let mut p = progress();
            p.endings.push(if choice == 4 { 3 } else { choice });
            p.night = 0;
            save_progress(&p);
            g.ending = None;
            g.story = None;
            if keep {
                world_after(g, if choice == 4 { 1 } else { choice });
                return true;
            }
            g.infection = false;
            g.chars = characters();
            g.screen = Screen::Title;
            return true;
        }
        return false;
    }
    let ls = lines(e.choice);
    if e.line < ls.len() {
        let (who, text) = ls[e.line];
        let col = match who { "ASTRA 9.1" => Color::new(0.4, 1.0, 0.5, 1.0), "You" => WHITE, n => face_color(n) };
        caption(who, text, e.t, col);
        if e.t > LINE_SECS || (skip && e.t > 0.4) { e.line += 1; e.t = 0.0; }
        return false;
    }
    if e.choice.is_none() {
        let story = g.story.is_some();
        centered("What do you do?", 450.0, 30.0, WHITE);
        centered("1   Give ASTRA the cure", 496.0, 26.0, Color::new(1.0, 0.9, 0.6, 1.0));
        centered("2   Shut ASTRA down", 530.0, 26.0, Color::new(0.6, 0.85, 1.0, 1.0));
        if story { centered(&ui::glitch("3   Ask who made you"), 564.0, 26.0, Color::new(0.45, 1.0, 0.5, 1.0)); }
        if pressed(KeyCode::Key1) { e.choice = Some(1); e.line = 0; e.t = 0.0; g.sfx.pickup(); }
        if pressed(KeyCode::Key2) { e.choice = Some(2); e.line = 0; e.t = 0.0; g.sfx.sting(); }
        if story && pressed(KeyCode::Key3) { e.choice = Some(3); e.line = 0; e.t = 0.0; g.sfx.sting(); }
        return false;
    }
    // You asked: no credits. Night 6 starts at home.
    if e.choice == Some(3) {
        g.ending = None;
        if let Some(s) = g.story.as_mut() { s.night = 5; }
        save_progress(&Progress { night: 5, endings: progress().endings });
        start_infection(g);
        g.screen = Screen::Play;
        return true;
    }
    e.credits = Some(0.0);
    false
}

/// Story HUD: the night and its goals (top left), and the night / dawn cards.
pub fn draw(g: &Game, sw: f32, sh: f32) {
    let Some(s) = &g.story else { return };
    let n = &NIGHTS[s.night];
    if s.card > 0.0 || s.dawn > 0.0 {
        let fade = if s.card > 0.0 { (s.card / 1.0).min(1.0) } else { (s.dawn / 1.0).min(1.0) };
        draw_rectangle(-margin(), 0.0, vw(), VH, Color::new(0.0, 0.0, 0.0, 0.96 * fade));
        let a = fade;
        if s.card > 0.0 {
            centered(&format!("NIGHT {}", s.night + 1), sh / 2.0 - 70.0, 72.0, Color::new(0.85, 0.3, 0.35, a));
            centered(&n.title.to_uppercase(), sh / 2.0 - 20.0, 34.0, Color::new(1.0, 1.0, 1.0, a));
            centered(&format!("{}: \"{}\"", n.who, n.line), sh / 2.0 + 30.0, 19.0, Color::new(face_color(n.who).r, face_color(n.who).g, face_color(n.who).b, a));
            for (i, goal) in n.goals.iter().enumerate() {
                centered(&format!("·  {goal}"), sh / 2.0 + 80.0 + i as f32 * 26.0, 20.0, Color::new(0.75, 0.77, 0.85, a));
            }
            centered("Enter to start", sh - 30.0, 16.0, Color::new(0.5, 0.5, 0.55, a));
        } else {
            centered("DAWN", sh / 2.0 - 50.0, 72.0, Color::new(1.0, 0.75, 0.45, a));
            centered(&format!("Night {} survived: {}.", s.night + 1, n.title), sh / 2.0, 26.0, Color::new(1.0, 1.0, 1.0, a));
            centered("You sleep. The family keeps watch. (+food, +water, +H$ 10, infection -25%)", sh / 2.0 + 40.0, 18.0, Color::new(0.75, 0.77, 0.85, a));
        }
        return;
    }
    // The goals panel.
    let (x, y) = (12.0, 12.0);
    let w = 360.0;
    draw_rectangle(x, y, w, 30.0 + 22.0 * 3.0 + 8.0, Color::new(0.02, 0.02, 0.03, 0.72));
    draw_rectangle(x, y, 3.0, 30.0 + 22.0 * 3.0 + 8.0, Color::new(0.85, 0.3, 0.35, 1.0));
    draw_text(&format!("NIGHT {} · {}", s.night + 1, n.title.to_uppercase()), x + 12.0, y + 21.0, 18.0, Color::new(0.95, 0.5, 0.5, 1.0));
    for (i, goal) in n.goals.iter().enumerate() {
        let gy = y + 30.0 + i as f32 * 22.0;
        let done = s.done[i];
        draw_rectangle_lines(x + 12.0, gy + 2.0, 12.0, 12.0, 1.5, Color::new(0.8, 0.8, 0.85, 0.9));
        if done { draw_rectangle(x + 15.0, gy + 5.0, 6.0, 6.0, Color::new(0.45, 0.95, 0.5, 1.0)); }
        let col = if done { Color::new(0.5, 0.55, 0.55, 1.0) } else { Color::new(0.9, 0.9, 0.95, 1.0) };
        let mut t = goal.to_string();
        if s.night == 0 && i == 0 && !done { t = format!("{goal} ({} s)", (180.0 - s.t).max(0.0).ceil()); }
        if s.night == 5 && i == 1 && !done && s.done[0] { t = format!("{goal} ({} s)", (90.0 - s.t).max(0.0).ceil()); }
        if s.night == 5 && !done {
            // The goals are being rewritten as you read them: a few letters flip every moment.
            let tick = (get_time() * 8.0).floor() as f32;
            t = t.chars().enumerate().map(|(k, ch)| {
                let h = (((k as f32 + tick * 3.1 + i as f32 * 17.0) * 12.9898).sin() * 43758.547).fract().abs();
                if ch != ' ' && h < 0.07 { ['#', '/', '0', '1', '_'][(h * 70.0) as usize % 5] } else { ch }
            }).collect();
        }
        draw_text(&t, x + 32.0, gy + 13.0, 16.0, col);
    }
    let _ = sw;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tower_door_is_locked_until_opened() {
        let lab = (0..maps_len()).find(|&m| map_name(m) == "The Helix Lab").unwrap();
        let tower = (0..maps_len()).find(|&m| map_name(m) == TOWER_MAP).unwrap();
        set_tower(false);
        assert_eq!(tile(lab, 7, 0), 'Z');
        assert!(door('Z', lab).is_none());
        assert!(solid(lab, 7.5 * T, 0.5 * T));
        set_tower(true);
        assert_eq!(door('Z', lab).map(|d| d.0), Some(tower));
        assert_eq!(door('Z', tower).map(|d| d.0), Some(lab));
        assert!(!solid(tower, 14.5 * T, 15.5 * T));
        assert!(solid(tower, 14.5 * T, 1.5 * T), "ASTRA's pod is solid");
        set_tower(false);
    }
    #[test]
    fn six_nights_three_goals() {
        assert_eq!(NIGHTS.len(), 6);
        assert!(NIGHTS.iter().all(|n| n.goals.iter().all(|g| !g.is_empty())));
    }
}

/// After an ending: back home, morning, and the game goes on. Nobody hunts you any more.
///  Ending 1 (the cure): everyone is themselves again: the family, the people, the robots.
///  Ending 2 (shut down): whoever was green stays where they sat down; the family that was still kind is with you.
fn world_after(g: &mut Game, choice: u8) {
    g.chars.retain(|c| !c.mimic);
    for c in g.chars.iter_mut() {
        if choice == 1 {
            c.infected = false;
            c.infect = 0.0;
            if c.claude { c.kind = true; }
        }
        c.crazy = 0.0;
        c.disguise_t = 0.0;
        if c.claude && !c.infected {
            c.task = roam::Task::Follow;
            c.map = g.rules.start.0;
            c.pos = world::safe_spot(c.map, g.rules.start.1 * T + vec2(rand::gen_range(-2.0, 2.0), rand::gen_range(-2.0, 2.0)) * T);
            c.target = c.pos;
        }
    }
    g.infection = true;
    g.after = true;
    g.inf = 0.0;
    g.lost_control = false;
    g.map = g.rules.start.0;
    g.pos = world::safe_spot(g.map, g.rules.start.1 * T);
    g.screen = Screen::Play;
    g.log.push(if choice == 1 {
        "The world after. The sun is up. Nobody is hunting anybody. Stay as long as you like.".into()
    } else {
        "The world after. It's quiet. The green ones sit where they stopped. The family is still here, with you.".into()
    });
    if let Some(i) = g.chars.iter().position(|c| c.name == "Ember" && !c.infected) {
        let line = if choice == 1 { "Morning. A real one. ...What do you want to do first?" } else { "We kept the lights on. We'll keep them on. Come inside." };
        g.say(i, None, line);
    }
}
