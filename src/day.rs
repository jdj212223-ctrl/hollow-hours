//! 8.0 chapter 8: the day before. Before the sickness, before the bench, before anyone carried you anywhere: one
//! ordinary day, played. Opening Infection (offline) starts here; Enter skips it.
//!   wake up (your eyes don't always open all the way; Clawd is asleep on your bed; you choose what you say and the
//!   game picks what the family says back) -> breakfast (THE toast: build it in order, set the toaster to 3:10, eat it)
//!   -> Minecraft on the computer -> free time -> the park, where a deal shop sells SLEEP MAX (by Helix) -> tired,
//!   home, bed: look left to the nightstand, the bottle, one tablet, water -> sleep. Then the story intro: the morning
//!   that never came, and the year after it.

use super::*;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Step { #[default] Off, Wake, Breakfast, Game, Free, Park, Tired, Bed, Sleep }

#[derive(Default)]
struct Day {
    step: Step,
    t: f32,
    join: Option<String>,
    // waking up
    eyes: f32,
    eyes_full: bool,
    beat: usize,
    sel: usize,
    reply_t: f32,
    said: Vec<(String, String)>,
    /// 8.1.5: waking up a year later (in place of the watched story intro), not the morning of the day before.
    later: bool,
    // the overlay that has the screen (breakfast, the computer, the shop, the nightstand)
    open: bool,
    phase: usize,
    pick: usize,
    built: usize,
    dial: i32,
    timer: f32,
    bites: u32,
    note: String,
    note_t: f32,
    // the computer
    cur: (i32, i32),
    mined: Vec<(i32, i32)>,
    hits: u32,
    // the shop and the nightstand
    bought: bool,
    look: f32,
    hold: f32,
    fade: f32,
    mouse_x: Option<f32>,
}

thread_local! { static D: RefCell<Day> = RefCell::new(Day::default()); }

fn with<R>(f: impl FnOnce(&mut Day) -> R) -> R { D.with(|d| f(&mut d.borrow_mut())) }
pub fn active() -> bool { with(|d| d.step != Step::Off) }
pub fn step() -> Step { with(|d| d.step) }
/// Something of the day has the whole screen (the game's own prompts stay quiet).
pub fn busy() -> bool { with(|d| d.step != Step::Off && (d.open || matches!(d.step, Step::Wake | Step::Bed | Step::Sleep))) }

/// The toast, in order. (what, a few words about it)
pub const RECIPE: [(&str, &str); 11] = [
    ("Bread", "two slices, the big ones"),
    ("Ham", "one slice"),
    ("Ham", "and the second slice"),
    ("Cheese", "slice one"),
    ("Cheese", "slice two"),
    ("Cheese", "slice three"),
    ("Shredded cheese", "ALL of them: cheddar, mozzarella, gouda, emmental, parmesan, Monterey Jack"),
    ("Tortilla", "folded in, yes really"),
    ("Spicy tomato sauce", "Barilla Arrabbiata"),
    ("Paprika", "a good shake"),
    ("Pepper", "a smaller shake"),
];
/// The pantry you pick from (each recipe item is one of these).
const PANTRY: [&str; 9] = ["Bread", "Ham", "Cheese", "Shredded cheese", "Tortilla", "Spicy tomato sauce", "Paprika", "Pepper", "Ketchup"];
const TOAST_SECS: i32 = 190; // 3 minutes 10 seconds

// Where things are (tiles, The cozy house = map 0; the park = map 4).
const BED: Vec2 = Vec2::new(10.0, 5.0);
const CLAWD_BED: Vec2 = Vec2::new(9.5, 4.5);
const KITCHEN: Vec2 = Vec2::new(2.5, 2.4);
const COMPUTER: Vec2 = Vec2::new(9.5, 2.4);
pub const SHOP: Vec2 = Vec2::new(21.5, 15.5);
const PARK: usize = 4;

/// (your three lines, then for each: who might answer and what they'd say; the game picks one)
type Beat = ([&'static str; 3], [&'static [(&'static str, &'static str)]; 3]);
const BEATS: [Beat; 3] = [
    (["...five more minutes.", "Morning, everyone.", "Why is Clawd on my bed again?"], [
        &[("Clove", "Five more minutes turned into forty yesterday."), ("Atlas", "The sun's been up for an hour. It isn't waiting for you.")],
        &[("Ember", "Morning! You slept like a rock."), ("Verse", "Good morning. You talked in your sleep again.")],
        &[("Clawd", "bed is warm. bed is mine now."), ("Kigo", "Clawd says your bed is the warmest spot in the house. Clawd is right.")],
    ]),
    (["What's for breakfast?", "Did I miss anything?", "I had the weirdest dream."], [
        &[("Forge", "Your toast. The one you always make. You know the one."), ("Ember", "Toast. The big one. Ham, cheese, everything.")],
        &[("Atlas", "Nothing. Quiet night. Helix has some new sleeping pill out, it's all over the radio."), ("Verse", "Nothing much. That Helix ad keeps playing. 'Sleep MAX.' Catchy.")],
        &[("Kigo", "The dark one again? You keep having that one."), ("Clove", "Dreams are just your brain tidying up. Don't worry about it.")],
    ]),
    (["Okay, okay. I'm up.", "Clawd, move.", "Do I have to?"], [
        &[("Ember", "Kitchen. Go. Before Forge eats your cheese.")],
        &[("Clawd", "no.")],
        &[("Atlas", "Yes. Up.")],
    ]),
];

/// Opening Infection offline: the day first (online, nightmare or mods replacing the house: straight to the story).
pub fn begin(g: &mut Game, join: Option<String>) {
    if join.is_some() || std::env::var_os("HOLLOW_NO_DAY").is_some() || maps_len() <= PARK { begin_intro(g, join); return; }
    start_classic(g, Courage::Brave);
    g.screen = Screen::Play;
    g.map = 0;
    g.pos = vec2(11.6, 4.6) * T;
    g.yaw = std::f32::consts::PI; // facing the bed
    g.pitch = -0.15;
    g.food = 0.55;
    let spots = [("Clove", 11.5, 2.5), ("Ember", 12.4, 5.6), ("Atlas", 8.5, 2.5), ("Verse", 7.5, 5.5), ("Kigo", 12.4, 3.4), ("Forge", 3.5, 2.5)];
    for (n, x, y) in spots {
        if let Some(c) = g.chars.iter_mut().find(|c| c.name == n) { c.map = 0; c.pos = vec2(x, y) * T; c.target = c.pos; }
    }
    if let Some(c) = g.chars.iter_mut().find(|c| c.name == "Clawd") { c.map = 0; c.pos = CLAWD_BED * T; c.target = c.pos; }
    with(|d| { *d = Day { step: Step::Wake, join, eyes: 0.0, ..Default::default() }; });
    // For testing: start further into the day.
    match std::env::var("HOLLOW_DAY_AT").as_deref() {
        Ok("park") => { go(Step::Park); g.map = PARK; g.pos = vec2(19.5, 13.5) * T; g.yaw = 1.0; }
        Ok("bed") => { go(Step::Tired); g.pos = vec2(11.6, 4.6) * T; }
        Ok("later") => finish(g),
        _ => {}
    }
}

/// Clawd sleeps on your bed all day: how high to draw him (on top of the mattress).
pub fn lift(c: &Character) -> f32 {
    if active() && c.name == "Clawd" && c.map == 0 && c.pos.distance(CLAWD_BED * T) < 0.3 * T { 0.84 } else { 0.0 }
}

/// The time on the HUD while the day is on.
pub fn clock() -> String {
    let (s, t) = with(|d| (d.step, d.t));
    let later = with(|d| d.later);
    let (h, m0) = match s { Step::Wake if later => (22, 41), Step::Wake => (8, 12), Step::Breakfast => (8, 31), Step::Game => (9, 40), Step::Free => (17, 55),
        Step::Park => (19, 20), Step::Tired => (21, 48), Step::Bed | Step::Sleep => (22, 51), Step::Off => (23, 0) };
    let m = m0 + (t / 6.0) as i32;
    format!("{:02}:{:02}", (h + m / 60) % 24, m % 60)
}

fn go(s: Step) { with(|d| { d.step = s; d.t = 0.0; d.open = false; d.phase = 0; d.pick = 0; d.hold = 0.0; }); }
fn note(s: &str) { with(|d| { d.note = s.into(); d.note_t = 2.6; }); }

fn bubble(g: &mut Game, who: &str, line: &str) {
    if let Some(c) = g.chars.iter_mut().find(|c| c.name == who) { c.bubble = line.into(); c.bubble_t = 5.0; c.via = String::new(); }
    g.log.push(format!("{who}: {line}"));
    with(|d| d.said.push((who.into(), line.into())));
}

fn near(g: &Game, m: usize, p: Vec2, r: f32) -> bool { g.map == m && g.pos.distance(p * T) < r * T }
fn key(k: KeyCode) -> bool { is_key_pressed(k) }
fn e() -> bool { key(KeyCode::E) }

/// What the prompt line under the crosshair should say (None: nothing of ours here).
pub fn prompt(g: &Game) -> Option<&'static str> {
    if !active() || with(|d| d.open) { return None; }
    match step() {
        Step::Breakfast if near(g, 0, KITCHEN, 1.7) => Some("E: make breakfast"),
        Step::Game if near(g, 0, COMPUTER, 1.6) => Some("E: play Minecraft"),
        Step::Park if near(g, PARK, SHOP, 1.8) => Some("E: look at the deal shop"),
        Step::Tired if near(g, 0, BED, 1.9) => Some("E: go to bed"),
        _ => None,
    }
}

/// Every frame in Play while the day is on. True: the day has the controls this frame (the game doesn't move).
pub fn update(g: &mut Game, dt: f32) -> bool {
    if !active() { return false; }
    with(|d| { d.t += dt; d.note_t = (d.note_t - dt).max(0.0); });
    body::calm(dt);
    // Clawd stays asleep on the bed, and nobody goes crazy on an ordinary day.
    for c in g.chars.iter_mut() {
        c.crazy = 0.0;
        if c.name == "Clawd" && c.map == 0 { c.pos = CLAWD_BED * T; c.target = c.pos; }
    }
    if key(KeyCode::Enter) || key(KeyCode::KpEnter) { if with(|d| d.later) { get_up(g); } else { finish(g); } return true; }
    let s = step();
    match s {
        Step::Wake => wake(g, dt),
        Step::Breakfast => {
            if with(|d| d.open) { breakfast(g, dt); return true; }
            if e() && near(g, 0, KITCHEN, 1.7) { with(|d| { d.open = true; d.phase = 0; d.built = 0; d.pick = 0; d.dial = 120; d.bites = 0; }); return true; }
            false
        }
        Step::Game => {
            if with(|d| d.open) { computer(g); return true; }
            if e() && near(g, 0, COMPUTER, 1.6) { with(|d| { d.open = true; d.cur = (8, 4); d.mined.clear(); d.hits = 0; }); return true; }
            false
        }
        Step::Free => {
            if g.map == PARK { go(Step::Park); g.log.push("The park. Somewhere in here there's a stall you've seen ads for.".into()); }
            false
        }
        Step::Park => {
            if with(|d| d.open) { shop(g); return true; }
            if e() && near(g, PARK, SHOP, 1.8) { with(|d| { d.open = true; d.phase = 0; }); return true; }
            false
        }
        Step::Tired => {
            if e() && near(g, 0, BED, 1.9) { go(Step::Bed); with(|d| { d.open = true; d.look = 0.0; d.mouse_x = None; d.eyes = 1.0; }); return true; }
            false
        }
        Step::Bed => { nightstand(g, dt); true }
        Step::Sleep => {
            let f = with(|d| { d.fade += dt / 4.0; d.fade });
            if f >= 1.0 { finish(g); }
            true
        }
        Step::Off => false,
    }
}

/// The day is over (slept, or skipped). Online: the story intro, then the room. Offline (8.1.5): you wake up in
/// the same bed, ONE YEAR LATER, and play it: the family found you; then you get up and the night begins.
fn finish(g: &mut Game) {
    let join = with(|d| { let j = d.join.take(); *d = Day::default(); j });
    if join.is_some() { begin_intro(g, join); return; }
    start_infection(g);
    g.screen = Screen::Play;
    g.map = 0;
    g.pos = vec2(11.6, 4.6) * T;
    g.yaw = std::f32::consts::PI;
    g.pitch = -0.15;
    let spots = [("Verse", 11.5, 2.5), ("Atlas", 12.4, 5.6), ("Ember", 8.5, 2.5), ("Kigo", 12.4, 3.4), ("Clove", 7.5, 5.5)];
    for (n, x, y) in spots {
        if let Some(c) = g.chars.iter_mut().find(|c| c.name == n && !c.infected) { c.map = 0; c.pos = vec2(x, y) * T; c.target = c.pos; }
    }
    if let Some(c) = g.chars.iter_mut().find(|c| c.name == "Clawd") { c.map = 0; c.pos = CLAWD_BED * T; c.target = c.pos; }
    with(|d| { *d = Day { step: Step::Wake, later: true, ..Default::default() }; });
}

/// Up, a year later: the night starts (the played prologue, in the living room).
fn get_up(g: &mut Game) {
    with(|d| *d = Day::default());
    prologue::arm();
    prologue::begin(g);
}

/// A year later: (your three lines, who might answer and what they'd say).
const LATER: [Beat; 3] = [
    (["...where... where am I?", "Who are you?! What is this?", "(say nothing)"], [
        &[("Verse", "Oh! Oh, they're awake. Atlas. Atlas, they're awake.")],
        &[("Atlas", "Easy. Breathe. Nobody kidnapped you. You're safe, and you're in a bed, which is more than most people got this year.")],
        &[("Ember", "Shh. It's alright. Take your time. We're not going anywhere.")],
    ]),
    (["How long was I asleep?", "That pill... Sleep MAX...", "Where is everyone?"], [
        &[("Atlas", "A year. A little more."), ("Kigo", "Three hundred and seventy-one days. I counted.")],
        &[("Kigo", "Helix's pill. Everyone took it that same night. Most of them didn't wake up the same."), ("Verse", "We found the bottle by your bed. One tablet gone. You were lucky.")],
        &[("Verse", "...out there. Changed. Don't look out of the window yet."), ("Ember", "Gone, mostly. The ones who are left aren't who they were.")],
    ]),
    (["A YEAR?!", "Why did you save me?", "Okay. What now?"], [
        &[("Ember", "We know. Breathe. We'll explain over tea.")],
        &[("Clove", "Because you were still you. That's rare now."), ("Atlas", "Somebody had to. And you were already in the house.")],
        &[("Atlas", "Now you get up. And tonight you stay close to us.")],
    ]),
];

fn wake(g: &mut Game, dt: f32) -> bool {
    // A year later: the card first ("ONE YEAR LATER"), nothing to do while it's up.
    if with(|d| d.later && d.t < 3.2) { return true; }
    let (eyes, beat, reply_t) = with(|d| (d.eyes, d.beat, d.reply_t));
    // A year later, everything said: E gets you up (whatever your eyes are doing).
    if with(|d| d.later && d.beat >= LATER.len() && d.said.iter().any(|(w, _)| w == "Clawd")) && reply_t <= 0.0 && (e() || key(KeyCode::Space)) {
        get_up(g);
        return true;
    }
    // Eyes: E opens them. Sometimes all the way; mostly they sink back halfway.
    if e() && reply_t <= 0.0 && eyes < 0.95 {
        let full = rand::gen_range(0.0, 1.0) < 0.35;
        with(|d| { d.eyes = if full { 1.0 } else { (d.eyes + 0.45).min(0.7) }; d.eyes_full = full; });
        return true;
    }
    with(|d| { if !d.eyes_full && d.eyes > 0.35 { d.eyes -= dt * 0.05; } });
    if eyes < 0.3 { return true; }
    let later = with(|d| d.later);
    let beats: &[Beat] = if later { &LATER } else { &BEATS };
    if later && beat >= beats.len() {
        // A year later, the last line said: Clawd, then you get up.
        if reply_t > 0.0 { with(|d| d.reply_t -= dt); return true; }
        if !with(|d| d.said.iter().any(|(w, _)| w == "Clawd")) { bubble(g, "Clawd", "you snored. for a year."); with(|d| d.reply_t = 1.2); return true; }
        if e() || key(KeyCode::Space) { get_up(g); }
        return true;
    }
    if beat >= beats.len() {
        if reply_t <= 0.0 { bubble(g, "Clawd", "zzz. bed is still mine."); go(Step::Breakfast); g.log.push("Get up. Breakfast: the kitchen, top left.".into()); }
        else { with(|d| d.reply_t -= dt); }
        return true;
    }
    if reply_t > 0.0 { with(|d| d.reply_t -= dt); return true; }
    if key(KeyCode::Up) || key(KeyCode::W) { with(|d| d.sel = (d.sel + 2) % 3); }
    if key(KeyCode::Down) || key(KeyCode::S) { with(|d| d.sel = (d.sel + 1) % 3); }
    let mut chosen = None;
    for (i, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().enumerate() { if key(k) { chosen = Some(i); } }
    if e() || key(KeyCode::Space) { chosen = Some(with(|d| d.sel)); }
    if let Some(i) = chosen {
        let (lines, answers) = beats[beat];
        g.log.push(format!("You: {}", lines[i]));
        with(|d| d.said.push(("You".into(), lines[i].into())));
        // The game decides who answers, and how.
        let pool = answers[i];
        let (who, line) = pool[rand::gen_range(0, pool.len())];
        bubble(g, who, line);
        with(|d| { d.beat += 1; d.sel = 0; d.reply_t = 2.2; });
    }
    true
}

fn breakfast(g: &mut Game, dt: f32) {
    let phase = with(|d| d.phase);
    match phase {
        // Build it, in order, from the pantry.
        0 => {
            if key(KeyCode::Left) || key(KeyCode::A) { with(|d| d.pick = (d.pick + PANTRY.len() - 1) % PANTRY.len()); }
            if key(KeyCode::Right) || key(KeyCode::D) { with(|d| d.pick = (d.pick + 1) % PANTRY.len()); }
            if key(KeyCode::Up) || key(KeyCode::W) { with(|d| d.pick = (d.pick + PANTRY.len() - 3) % PANTRY.len()); }
            if key(KeyCode::Down) || key(KeyCode::S) { with(|d| d.pick = (d.pick + 3) % PANTRY.len()); }
            if e() || key(KeyCode::Space) {
                let (pick, built) = with(|d| (d.pick, d.built));
                if PANTRY[pick] == RECIPE[built].0 {
                    with(|d| { d.built += 1; });
                    note(&format!("+ {}", RECIPE[built].0));
                    if built + 1 == RECIPE.len() { with(|d| d.phase = 1); }
                } else if PANTRY[pick] == "Ketchup" {
                    note("Ketchup? On THIS? No.");
                } else {
                    note(&format!("Not yet. Next is: {}", RECIPE[built].0));
                }
            }
        }
        // The toaster: 3:10. Exactly.
        1 => {
            if key(KeyCode::Left) || key(KeyCode::A) { with(|d| d.dial = (d.dial - 10).max(10)); }
            if key(KeyCode::Right) || key(KeyCode::D) { with(|d| d.dial = (d.dial + 10).min(300)); }
            if e() || key(KeyCode::Space) { with(|d| { d.timer = d.dial as f32; d.phase = 2; }); g.sfx.pickup(); }
        }
        // Toasting (the kitchen clock runs fast: 3:10 takes about half a minute).
        2 => {
            let left = with(|d| { d.timer -= dt * 6.0; d.timer });
            if left <= 0.0 {
                let set = with(|d| d.dial);
                g.sfx.pickup();
                note(if set == TOAST_SECS { "DING. 3:10. Perfect." } else if set > TOAST_SECS { "DING. A little dark. You eat it anyway." } else { "DING. A bit pale. You eat it anyway." });
                with(|d| d.phase = 3);
            }
        }
        // Eat it.
        _ => {
            if e() || key(KeyCode::Space) {
                let b = with(|d| { d.bites += 1; d.bites });
                g.food = (g.food + 0.1).min(1.0);
                if b >= 5 {
                    g.food = 1.0;
                    g.water = 1.0;
                    go(Step::Game);
                    g.log.push("Best toast in the world. Now: Minecraft (the computer, top of the room).".into());
                    let w = if rand::gen_range(0, 2) == 0 { "Forge" } else { "Ember" };
                    bubble(g, w, if w == "Forge" { "Was the tortilla necessary? ...It smelled amazing." } else { "Every single morning. Every single cheese." });
                }
            }
        }
    }
}

// The computer: a little blocky world to dig into.
const GW: i32 = 16;
const GH: i32 = 9;
fn block(x: i32, y: i32) -> u8 {
    let ground = 3 + ((x as f32 * 0.7).sin() * 1.3) as i32;
    if y < ground { 0 } else if y == ground { 1 } else if y < ground + 3 { 2 } else if (x * 7 + y * 13) % 11 == 0 { 4 } else { 3 }
}
fn computer(g: &mut Game) {
    if key(KeyCode::Escape) { with(|d| d.open = false); return; }
    let mut mv = (0, 0);
    if key(KeyCode::Left) || key(KeyCode::A) { mv.0 = -1; }
    if key(KeyCode::Right) || key(KeyCode::D) { mv.0 = 1; }
    if key(KeyCode::Up) || key(KeyCode::W) { mv.1 = -1; }
    if key(KeyCode::Down) || key(KeyCode::S) { mv.1 = 1; }
    with(|d| { d.cur.0 = (d.cur.0 + mv.0).clamp(0, GW - 1); d.cur.1 = (d.cur.1 + mv.1).clamp(0, GH - 1); if mv != (0, 0) { d.hits = 0; } });
    if e() || key(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
        let (cur, gone) = with(|d| (d.cur, d.mined.contains(&d.cur)));
        if block(cur.0, cur.1) == 0 || gone { note("Air. Nothing to dig."); return; }
        let done = with(|d| { d.hits += 1; if d.hits >= 3 { d.hits = 0; d.mined.push(d.cur); true } else { false } });
        if done {
            g.sfx.pickup();
            if block(cur.0, cur.1) == 4 { note("Something shiny. Nice."); }
            if with(|d| d.mined.len()) >= 8 {
                go(Step::Free);
                g.log.push("You played for hours. It's evening. Do what you want: the park is out the front door (left wall).".into());
                bubble(g, "Verse", "You've been on that thing all day. Go outside. The park's nice this time of evening.");
            }
        }
    }
}

fn shop(g: &mut Game) {
    if key(KeyCode::Escape) { with(|d| d.open = false); return; }
    if with(|d| d.phase) == 0 && (e() || key(KeyCode::Space)) {
        let cost = 8;
        if g.credits >= cost { g.credits -= cost; note("H$ 8. The man doesn't look up."); } else { note("\"First one's free.\" He doesn't look up."); }
        with(|d| { d.bought = true; d.phase = 1; });
    } else if with(|d| d.phase) == 1 && (e() || key(KeyCode::Space)) {
        go(Step::Tired);
        g.log.push("You're so tired all of a sudden. Go home. Go to bed.".into());
    }
}

fn nightstand(g: &mut Game, dt: f32) {
    // Looking left: the mouse, or the left arrow.
    let mx = mouse_position().0;
    let moved = with(|d| { let m = d.mouse_x.map(|o| o - mx).unwrap_or(0.0); d.mouse_x = Some(mx); m.max(0.0) });
    let left = if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { dt * 1.6 } else { 0.0 };
    let (look, phase) = with(|d| { d.look = (d.look + moved / 260.0 + left).min(1.0); (d.look, d.phase) });
    if look < 1.0 { return; }
    let hold = is_key_down(KeyCode::E) || is_key_down(KeyCode::Space);
    match phase {
        0 if e() => { with(|d| d.phase = 1); g.sfx.pickup(); }                     // the bottle
        1 => { if hold { with(|d| d.hold += dt); } if with(|d| d.hold) > 1.4 { with(|d| { d.phase = 2; d.hold = 0.0; }); g.sfx.pickup(); } } // the cap
        2 if e() => { with(|d| d.phase = 3); }                                    // one tablet
        3 => { if hold { with(|d| d.hold += dt); } if with(|d| d.hold) > 1.8 {     // water
            with(|d| { d.phase = 4; d.hold = 0.0; d.step = Step::Sleep; d.fade = 0.0; });
            bubble(g, "Clawd", "goodnight.");
        } }
        _ => {}
    }
}

/// Over the 3D view: what to do now, and whichever thing you have open.
pub fn draw(_g: &Game, x0: f32, w: f32, h: f32) {
    if !active() { return; }
    let d = D.with(|d| d.borrow().note.clone());
    let (step, open, phase, t) = with(|d| (d.step, d.open, d.phase, d.t));
    let ink = Color::new(0.96, 0.95, 0.92, 1.0);
    let dim = Color::new(0.8, 0.82, 0.88, 0.75);
    let cx = x0 + w / 2.0;
    let center = |s: &str, y: f32, size: f32, c: Color| {
        let tw = measure_text(s, None, size as u16, 1.0).width;
        draw_text(s, cx - tw / 2.0 + 1.5, y + 1.5, size, Color::new(0.0, 0.0, 0.0, 0.6 * c.a));
        draw_text(s, cx - tw / 2.0, y, size, c);
    };
    // The goal for now.
    let goal = match step {
        Step::Wake => "Wake up",
        Step::Breakfast => "Make breakfast (the kitchen)",
        Step::Game => "Play Minecraft (the computer)",
        Step::Free => "Free time. The park is out the front door.",
        Step::Park => "Find the deal shop",
        Step::Tired => "You're exhausted. Go to bed.",
        _ => "",
    };
    if !goal.is_empty() && !open {
        draw_rectangle(cx - 230.0, 40.0, 460.0, 30.0, Color::new(0.02, 0.04, 0.08, 0.55));
        let head = if with(|d| d.later) { "ONE YEAR LATER" } else { "THE DAY BEFORE" };
        center(&format!("{head}  ·  {goal}"), 61.0, 17.0, ink);
    }
    // Tired: the edges of the world go soft and dark, and slowly breathe.
    if matches!(step, Step::Tired) {
        let a = 0.25 + 0.12 * (t * 1.3).sin();
        for i in 0..6 { let k = i as f32 * 14.0; draw_rectangle_lines(x0 + k, k, w - 2.0 * k, h - 2.0 * k, 16.0, Color::new(0.0, 0.0, 0.0, a * (1.0 - i as f32 / 6.0))); }
    }
    match step {
        Step::Wake => draw_wake(x0, w, h),
        Step::Breakfast if open => draw_breakfast(x0, w, h, phase),
        Step::Game if open => draw_computer(x0, w, h),
        Step::Park if open => draw_shop(x0, w, h, phase),
        Step::Bed | Step::Sleep => draw_bed(x0, w, h, phase),
        _ => {}
    }
    if with(|d| d.note_t) > 0.0 { center(&d, h - 120.0, 20.0, Color::new(1.0, 0.95, 0.8, with(|d| d.note_t.min(1.0)))); }
    let k = if with(|d| d.later) { "Enter: skip" } else { "Enter: skip the day" };
    draw_text(k, x0 + w - measure_text(k, None, 14, 1.0).width - 16.0, h - 14.0, 14.0, dim);
}

fn eyelids(x0: f32, w: f32, h: f32, open: f32) {
    let gap = h * 0.5 * open.clamp(0.0, 1.0);
    let lid = Color::new(0.02, 0.01, 0.01, 1.0);
    draw_rectangle(x0, 0.0, w, h / 2.0 - gap, lid);
    draw_rectangle(x0, h / 2.0 + gap, w, h / 2.0 - gap + 1.0, lid);
    // soft edges
    for i in 0..10 {
        let a = 0.5 * (1.0 - i as f32 / 10.0);
        draw_rectangle(x0, h / 2.0 - gap + i as f32 * 3.0, w, 3.0, Color::new(0.02, 0.01, 0.01, a));
        draw_rectangle(x0, h / 2.0 + gap - i as f32 * 3.0 - 3.0, w, 3.0, Color::new(0.02, 0.01, 0.01, a));
    }
}

fn draw_wake(x0: f32, w: f32, h: f32) {
    let (eyes, beat, sel, reply_t, said) = with(|d| (d.eyes, d.beat, d.sel, d.reply_t, d.said.clone()));
    let (later, t) = with(|d| (d.later, d.t));
    let cx = x0 + w / 2.0;
    if later && t < 3.2 {
        // ONE YEAR LATER.
        draw_rectangle(x0, 0.0, w, h, BLACK);
        let a = (t / 0.8).min(1.0).min((3.2 - t) / 0.6).max(0.0);
        let s = "ONE YEAR LATER";
        draw_text(s, cx - measure_text(s, None, 40, 1.0).width / 2.0, h / 2.0, 40.0, Color::new(0.92, 0.9, 0.86, a));
        return;
    }
    eyelids(x0, w, h, eyes);
    if eyes < 0.3 {
        let s = if eyes <= 0.0 { "E: open your eyes" } else { "E: open them more" };
        draw_text(s, cx - measure_text(s, None, 22, 1.0).width / 2.0, h / 2.0 + 8.0, 22.0, Color::new(0.9, 0.88, 0.85, 0.8));
        return;
    }
    // What's been said, and your choice.
    let bx = x0 + 60.0;
    let bw = w - 120.0;
    draw_rectangle(bx, h - 230.0, bw, 200.0, Color::new(0.02, 0.03, 0.06, 0.78));
    let mut y = h - 206.0;
    for (who, line) in said.iter().rev().take(3).collect::<Vec<_>>().into_iter().rev() {
        let c = if who == "You" { Color::new(0.7, 0.85, 1.0, 1.0) } else { Color::new(1.0, 0.82, 0.62, 1.0) };
        draw_text(&format!("{who}: {line}"), bx + 18.0, y, 18.0, c);
        y += 24.0;
    }
    let beats: &[Beat] = if later { &LATER } else { &BEATS };
    if later && beat >= beats.len() && reply_t <= 0.0 {
        let s = "E: get up";
        draw_text(s, cx - measure_text(s, None, 24, 1.0).width / 2.0, h - 100.0, 24.0, Color::new(1.0, 0.92, 0.5, 1.0));
    }
    if beat < beats.len() && reply_t <= 0.0 {
        for (i, l) in beats[beat].0.iter().enumerate() {
            let yy = h - 118.0 + i as f32 * 26.0;
            if i == sel { draw_rectangle(bx + 10.0, yy - 18.0, bw - 20.0, 24.0, Color::new(0.3, 0.55, 0.9, 0.35)); }
            draw_text(&format!("{}  {l}", i + 1), bx + 20.0, yy, 19.0, WHITE);
        }
    }
    if eyes < 0.95 && reply_t <= 0.0 {
        let s = "E: open your eyes all the way";
        draw_text(s, bx + bw - measure_text(s, None, 14, 1.0).width - 14.0, h - 40.0, 14.0, Color::new(0.8, 0.8, 0.85, 0.7));
    }
}

fn window_box(x0: f32, w: f32, h: f32, title: &str) -> (f32, f32, f32, f32) {
    let (bw, bh) = (640.0, 430.0);
    let (bx, by) = (x0 + w / 2.0 - bw / 2.0, (h - bh) / 2.0 - 10.0);
    draw_rectangle(x0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.45));
    ui::window(bx, by, bw, bh);
    draw_text(title, bx + 40.0, by + 22.0, 17.0, WHITE);
    (bx, by + 36.0, bw, bh - 36.0)
}

fn draw_breakfast(x0: f32, w: f32, h: f32, phase: usize) {
    let (bx, by, bw, bh) = window_box(x0, w, h, "Breakfast - the toast");
    let (pick, built, dial, timer, bites) = with(|d| (d.pick, d.built, d.dial, d.timer, d.bites));
    let ink = Color::new(0.93, 0.94, 0.97, 1.0);
    let dim = Color::new(0.65, 0.68, 0.75, 1.0);
    // The recipe, ticked off.
    for (i, (what, how)) in RECIPE.iter().enumerate() {
        let y = by + 24.0 + i as f32 * 22.0;
        let done = i < built;
        let c = if done { Color::new(0.55, 0.92, 0.55, 1.0) } else if i == built { WHITE } else { dim };
        draw_text(&format!("{} {what}", if done { "+" } else if i == built { ">" } else { " " }), bx + 18.0, y, 17.0, c);
        if i == built { draw_text(how, bx + 190.0, y, 13.0, dim); }
    }
    // The toast itself: a stack that grows.
    let (px, py) = (bx + bw - 130.0, by + 110.0);
    draw_circle(px, py + 30.0, 74.0, Color::new(0.92, 0.92, 0.9, 1.0));
    let colors = [Color::new(0.88, 0.72, 0.45, 1.0), Color::new(0.93, 0.55, 0.55, 1.0), Color::new(0.93, 0.55, 0.55, 1.0), Color::new(1.0, 0.82, 0.3, 1.0),
        Color::new(1.0, 0.85, 0.35, 1.0), Color::new(1.0, 0.78, 0.25, 1.0), Color::new(1.0, 0.9, 0.55, 1.0), Color::new(0.95, 0.88, 0.7, 1.0),
        Color::new(0.8, 0.15, 0.08, 1.0), Color::new(0.75, 0.25, 0.1, 1.0), Color::new(0.2, 0.2, 0.2, 1.0)];
    let eaten = bites as f32 / 5.0;
    for i in 0..built.min(RECIPE.len()) {
        let ww = 120.0 * (1.0 - eaten * 0.9);
        draw_rectangle(px - ww / 2.0, py + 20.0 - i as f32 * 6.0, ww, if i == 0 { 14.0 } else { 6.0 }, colors[i]);
    }
    match phase {
        0 => {
            // The pantry: 3 x 3.
            for (i, it) in PANTRY.iter().enumerate() {
                let (cx, cy) = (bx + 18.0 + (i % 3) as f32 * 120.0, by + bh - 116.0 + (i / 3) as f32 * 34.0);
                if i == pick { draw_rectangle(cx - 4.0, cy - 20.0, 116.0, 28.0, Color::new(0.3, 0.55, 0.9, 0.45)); }
                draw_text(it, cx, cy, 15.0, ink);
            }
            draw_text("arrows: choose  ·  E: add it", bx + 18.0, by + bh - 10.0, 14.0, dim);
        }
        1 | 2 => {
            let shown = if phase == 1 { dial as f32 } else { timer.max(0.0) };
            let s = format!("{}:{:02}", shown as i32 / 60, shown as i32 % 60);
            draw_rectangle(bx + 18.0, by + 270.0, 260.0, 90.0, Color::new(0.12, 0.12, 0.14, 1.0));
            draw_text("TOASTER", bx + 30.0, by + 290.0, 14.0, dim);
            draw_text(&s, bx + 40.0, by + 345.0, 52.0, if phase == 2 { Color::new(1.0, 0.5, 0.2, 1.0) } else { WHITE });
            draw_text(if phase == 1 { "left/right: set it (it has to be 3:10)  ·  E: start" } else { "toasting..." }, bx + 18.0, by + bh - 10.0, 14.0, dim);
        }
        _ => { draw_text(&format!("E: take a bite  ({} left)", 5 - bites.min(5)), bx + 18.0, by + bh - 10.0, 16.0, WHITE); }
    }
}

fn draw_computer(x0: f32, w: f32, h: f32) {
    let (bx, by, bw, bh) = window_box(x0, w, h, "Minecraft");
    let (cur, mined, hits) = with(|d| (d.cur, d.mined.clone(), d.hits));
    let cell = (bw - 40.0) / GW as f32;
    let (ox, oy) = (bx + 20.0, by + 10.0);
    draw_rectangle(ox, oy, cell * GW as f32, cell * GH as f32, Color::new(0.45, 0.68, 0.95, 1.0));
    for y in 0..GH { for x in 0..GW {
        let b = if mined.contains(&(x, y)) { 9 } else { block(x, y) };
        let c = match b { 1 => Color::new(0.33, 0.62, 0.25, 1.0), 2 => Color::new(0.5, 0.34, 0.2, 1.0), 3 => Color::new(0.45, 0.45, 0.48, 1.0),
            4 => Color::new(0.45, 0.85, 0.9, 1.0), 9 => Color::new(0.12, 0.1, 0.1, 1.0), _ => continue };
        draw_rectangle(ox + x as f32 * cell, oy + y as f32 * cell, cell - 1.0, cell - 1.0, c);
    } }
    let (cx, cy) = (ox + cur.0 as f32 * cell, oy + cur.1 as f32 * cell);
    draw_rectangle_lines(cx, cy, cell, cell, 3.0, WHITE);
    for i in 0..hits { draw_line(cx + 4.0 + i as f32 * 6.0, cy + 4.0, cx + cell - 4.0, cy + cell - 6.0 - i as f32 * 4.0, 2.0, BLACK); }
    draw_text(&format!("blocks: {}/8   ·   arrows: move   ·   E (x3): dig   ·   Esc: later", mined.len()), bx + 20.0, by + bh - 12.0, 15.0, Color::new(0.85, 0.87, 0.92, 1.0));
}

fn draw_shop(x0: f32, w: f32, h: f32, phase: usize) {
    let (bx, by, bw, bh) = window_box(x0, w, h, "DEALS DEALS DEALS");
    let ink = Color::new(0.93, 0.94, 0.97, 1.0);
    // The bottle.
    let (px, py) = (bx + 110.0, by + 170.0);
    draw_rectangle(px - 40.0, py - 70.0, 80.0, 140.0, Color::new(0.95, 0.95, 0.97, 1.0));
    draw_rectangle(px - 44.0, py - 92.0, 88.0, 26.0, Color::new(0.15, 0.35, 0.85, 1.0));
    draw_rectangle(px - 40.0, py - 20.0, 80.0, 50.0, Color::new(0.1, 0.12, 0.2, 1.0));
    draw_text("SLEEP", px - 26.0, py, 18.0, WHITE);
    draw_text("MAX", px - 18.0, py + 22.0, 18.0, Color::new(0.5, 0.75, 1.0, 1.0));
    draw_text("HELIX", px - 20.0, py + 54.0, 13.0, Color::new(0.3, 0.3, 0.35, 1.0));
    let tx = bx + 220.0;
    draw_text("SLEEP MAX", tx, by + 50.0, 30.0, WHITE);
    draw_text("by Helix Dynamics", tx, by + 74.0, 16.0, Color::new(0.6, 0.75, 1.0, 1.0));
    for (i, l) in ["\"Sleep like you'll never wake up tired again.\"", "Clinically tested. Ships worldwide tomorrow.", "Take ONE tablet with water before bed.", "H$ 8  ·  today only"].iter().enumerate() {
        draw_text(l, tx, by + 120.0 + i as f32 * 28.0, 17.0, ink);
    }
    let s = if phase == 0 { "E: buy it   ·   Esc: walk away" } else { "It's in your pocket. E: go" };
    draw_text(s, bx + 20.0, by + bh - 14.0, 17.0, WHITE);
    let _ = bw;
}

fn draw_bed(x0: f32, w: f32, h: f32, phase: usize) {
    let (look, hold, fade) = with(|d| (d.look, d.hold, d.fade));
    // The ceiling, then the nightstand slides in from the left as you look over.
    draw_rectangle(x0, 0.0, w, h, Color::new(0.07, 0.07, 0.1, 1.0));
    let shift = look * w * 0.55;
    draw_circle(x0 + w * 0.6 + shift, h * 0.3, 60.0, Color::new(0.12, 0.12, 0.16, 1.0)); // the ceiling lamp
    let (nx, ny) = (x0 - w * 0.5 + shift + w * 0.3, h * 0.55);
    draw_rectangle(nx - 140.0, ny, 300.0, 200.0, Color::new(0.28, 0.2, 0.14, 1.0)); // the nightstand
    // A glass of water.
    draw_rectangle(nx + 70.0, ny - 70.0, 40.0, 70.0, Color::new(0.6, 0.75, 0.9, 0.35));
    if phase < 4 { draw_rectangle(nx + 72.0, ny - 50.0 + if phase == 3 { hold * 25.0 } else { 0.0 }, 36.0, 48.0 - if phase == 3 { hold * 25.0 } else { 0.0 }, Color::new(0.55, 0.75, 1.0, 0.45)); }
    // The bottle (in your hand once you've picked it up).
    let (bx, by) = if phase == 0 { (nx - 60.0, ny - 90.0) } else { (x0 + w / 2.0 - 40.0, h * 0.35) };
    draw_rectangle(bx, by + 20.0, 70.0, 90.0, Color::new(0.95, 0.95, 0.97, 1.0));
    if phase < 2 { draw_rectangle(bx - 4.0 + (hold * 30.0).sin() * 3.0, by, 78.0, 22.0, Color::new(0.15, 0.35, 0.85, 1.0)); }
    draw_text("SLEEP MAX", bx + 4.0, by + 66.0, 14.0, Color::new(0.1, 0.12, 0.2, 1.0));
    if phase == 3 { draw_circle(bx + 110.0, by + 60.0, 9.0, Color::new(0.9, 0.9, 1.0, 1.0)); }
    let s = if look < 1.0 { "Move your mouse to the left (or hold ←)" } else { match phase {
        0 => "E: pick up the bottle", 1 => "hold E: twist the cap off", 2 => "E: take ONE tablet", 3 => "hold E: drink the water", _ => "" } };
    if !s.is_empty() {
        let tw = measure_text(s, None, 22, 1.0).width;
        draw_text(s, x0 + w / 2.0 - tw / 2.0, h - 70.0, 22.0, Color::new(1.0, 0.92, 0.5, 1.0));
    }
    if phase >= 4 {
        eyelids(x0, w, h, 1.0 - fade * 1.4);
        if fade > 0.75 {
            let a = ((fade - 0.75) * 4.0).min(1.0);
            let t = "You sleep.";
            draw_text(t, x0 + w / 2.0 - measure_text(t, None, 30, 1.0).width / 2.0, h / 2.0, 30.0, Color::new(0.9, 0.88, 0.85, a));
        }
    }
}

/// The deal shop in the park, in 3D: a little stall with a striped awning.
pub fn draw3d(m: usize, t: f32) {
    if m != PARK || !matches!(step(), Step::Free | Step::Park | Step::Tired) { return; }
    let c = vec3(SHOP.x, 0.0, SHOP.y);
    draw_cube(c + vec3(0.0, 0.5, 0.0), vec3(1.4, 1.0, 0.7), None, Color::new(0.35, 0.25, 0.18, 1.0));
    for i in 0..6 {
        let col = if i % 2 == 0 { Color::new(0.85, 0.15, 0.15, 1.0) } else { Color::new(0.95, 0.95, 0.95, 1.0) };
        draw_cube(c + vec3(-0.6 + i as f32 * 0.24, 1.9, 0.0), vec3(0.24, 0.08, 1.0), None, col);
    }
    for dx in [-0.65, 0.65] { draw_cube(c + vec3(dx, 1.4, 0.45), vec3(0.06, 1.0, 0.06), None, Color::new(0.3, 0.3, 0.32, 1.0)); }
    // A row of white bottles with blue caps, and a sign that flickers.
    for i in 0..5 {
        let p = c + vec3(-0.5 + i as f32 * 0.25, 1.08, 0.0);
        draw_cube(p, vec3(0.1, 0.16, 0.1), None, Color::new(0.95, 0.95, 0.97, 1.0));
        draw_cube(p + vec3(0.0, 0.1, 0.0), vec3(0.11, 0.05, 0.11), None, Color::new(0.15, 0.35, 0.85, 1.0));
    }
    // The man behind the counter: a dark hood, head down. He never looks up.
    let v = c + vec3(0.0, 0.0, 0.62);
    draw_cube(v + vec3(0.0, 0.62, 0.0), vec3(0.42, 1.24, 0.3), None, Color::new(0.08, 0.08, 0.1, 1.0));
    view3d::sphere(v + vec3(0.0, 1.38, 0.04), 0.2, None, Color::new(0.06, 0.06, 0.08, 1.0));
    let on = if (t * 7.0).sin() > -0.85 { 1.0 } else { 0.3 };
    draw_cube(c + vec3(0.0, 2.15, 0.0), vec3(1.0, 0.3, 0.05), None, Color::new(0.2 * on, 0.5 * on, 1.0 * on, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toast_is_made_from_the_pantry() {
        for (what, _) in RECIPE { assert!(PANTRY.contains(&what), "{what} isn't in the pantry"); }
        assert_eq!(TOAST_SECS, 3 * 60 + 10);
        assert_eq!(RECIPE.iter().filter(|r| r.0 == "Ham").count(), 2);
        assert_eq!(RECIPE.iter().filter(|r| r.0 == "Cheese").count(), 3);
    }

    #[test]
    fn the_places_are_where_you_can_stand() {
        reset_world();
        for (m, p) in [(0, KITCHEN), (0, COMPUTER), (PARK, SHOP + vec2(0.0, -1.2)), (0, vec2(11.6, 4.6))] {
            assert!(!solid(m, p.x * T, p.y * T), "{p} on map {m} is blocked");
        }
    }
}
