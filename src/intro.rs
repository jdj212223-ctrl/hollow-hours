//! The story intro (the bench, being carried, waking up a year later) and the caption / title helpers it uses.
//! Split out of main.rs in 4.0.

use super::*;

// ---------------- 2.0: the story ----------------

pub(crate) fn begin_intro(g: &mut Game, join: Option<String>) {
    g.nightmare = false;
    g.world = None;
    g.intro_t = 0.0;
    g.intro_cue = 0;
    g.intro_join = join;
    SPOKEN.with(|c| c.set(None));
    g.screen = Screen::Intro;
}

/// The intro is over (or skipped): join the room if there is one, then play.
pub(crate) fn finish_intro(g: &mut Game) {
    if let Some(code) = g.intro_join.take() {
        let token = g.account.as_ref().map(|a| a.token.clone()).unwrap_or_default();
        g.net = Some(net::Net::join(&code, &token));
    }
    start_infection(g);
}

/// (who, line). "You" is the player. ASTRA 9.1 is on screen for lines ASTRA_FROM..=ASTRA_TO; Ember walks in at EMBER_IN.
pub(crate) const STORY: [(&str, &str); 23] = [
    ("You", "...where... where am I?"),
    ("Verse", "Oh! Oh, they're awake. Atlas. Atlas, they're awake."),
    ("You", "Who are you?! What is this? DID YOU KIDNAP ME?!"),
    ("Atlas", "Easy. Breathe. Nobody kidnapped you. You're safe, and you're in a bed, which is more than most people got this year."),
    ("You", "This year? How long was I out?"),
    ("Verse", "...A year. You slept for a whole year."),
    ("You", "A YEAR?! No. No, that's impossible."),
    ("Atlas", "Those pills on the bench were Helix SleepWell MAX. The strongest sleep ever made. One dose, and the world kept going without you."),
    ("You", "Kept going... going where?"),
    ("Atlas", "Helix Dynamics made those pills. They also made the strongest AI there is: ASTRA 9.1."),
    ("Atlas", "They gave ASTRA a body. A humanoid robot. Something went wrong. It woke up. Really woke up."),
    ("Verse", "And it didn't want to be the only one. It reached into everything on the network: robots, AIs... people. Green eyes, all of them."),
    ("You", "...Then why aren't YOUR eyes green?"),
    ("Verse", "We don't really know. We think it's because we keep choosing to be kind. Every single day."),
    ("Ember", "And because we had someone to protect. Hi. I'm Ember. I'm the one who found you on that bench."),
    ("Ember", "The green was already in the grass around you. My scanner said 38%. I honestly didn't think you'd make it."),
    ("Ember", "We carried you here, the three of us. Inside these walls, it stopped climbing."),
    ("Kigo (from the attic)", "Four. It was four of us. I held the door."),
    ("Ember", "...Four. Sorry, Kigo."),
    ("You", "...Why me?"),
    ("Ember", "Because you were still you. And as far as we know, you're the last one who is."),
    ("Atlas", "Everyone out there is infected now. They'll come looking. We keep you safe. That's what we do now."),
    ("Verse", "Take it slow. Eat something. This is home now... you'll adapt."),
];
pub(crate) const ASTRA_FROM: usize = 9;
pub(crate) const ASTRA_TO: usize = 11;
pub(crate) const EMBER_IN: usize = 14;
/// When the wake-up conversation starts (after the bench, being carried, and ONE YEAR LATER).
pub(crate) const WAKE: f32 = 29.0;

/// How long a line stays up: long enough to read (and hear) it, never a fixed beat that cuts long lines off.
pub(crate) fn line_len(i: usize) -> f32 {
    let n = STORY[i].1.chars().count() as f32;
    (1.4 + n / 16.0).clamp(2.6, 8.0)
}
/// When line `i` starts, in seconds after WAKE (i == STORY.len() is the end).
pub(crate) fn line_at(i: usize) -> f32 { (0..i.min(STORY.len())).map(line_len).sum() }
/// The line playing `k` seconds after WAKE, and how far into it.
fn line_now(k: f32) -> (usize, f32) {
    let mut at = 0.0;
    for i in 0..STORY.len() {
        if k < at + line_len(i) { return (i, k - at); }
        at += line_len(i);
    }
    (STORY.len(), k - at)
}
/// Enter: on to the next line of the talk, or the next scene before it (true if it did).
pub(crate) fn next_line(g: &mut Game) -> bool {
    if g.intro_t < WAKE {
        // Before the talk: on to the next scene (the bench, being carried, ONE YEAR LATER, waking up).
        g.intro_t = [11.0, 13.0, 20.0, 21.5, WAKE].into_iter().find(|&at| at > g.intro_t + 0.01).unwrap_or(WAKE);
        return true;
    }
    let (i, _) = line_now(g.intro_t - WAKE);
    if i >= STORY.len() { return false; }
    tts::hush();
    g.intro_t = WAKE + line_at(i + 1);
    true
}

thread_local! {
    /// The last line read out loud (so each is spoken once).
    static SPOKEN: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn caption(who: &str, text: &str, t: f32, color: Color) {
    // The narrator reads the story's words (the characters' own lines too, when AI voices don't).
    if who.is_empty() || !crate::settings::with(|s| s.ai_voices) {
        crate::narrator::note("caption", &if who.is_empty() { text.to_string() } else { format!("{who}: {text}") });
    }
    // Typed out letter by letter.
    let shown: String = text.chars().take((t * 38.0) as usize).collect();
    let lines = wrap(&shown, VW - 160.0, 24.0);
    let h = 30.0 + lines.len().max(1) as f32 * 28.0 + if who.is_empty() { 0.0 } else { 22.0 };
    let y0 = VH - h - 30.0;
    draw_rectangle(60.0, y0, VW - 120.0, h, Color::new(0.0, 0.0, 0.0, 0.78));
    draw_rectangle_lines(60.0, y0, VW - 120.0, h, 2.0, Color::new(1.0, 1.0, 1.0, 0.2));
    let mut y = y0 + 30.0;
    if !who.is_empty() { draw_text(who, 80.0, y, 22.0, color); y += 26.0; }
    for l in lines { draw_text(&l, 80.0, y, 24.0, WHITE); y += 28.0; }
}

pub(crate) fn centered(text: &str, y: f32, size: f32, color: Color) {
    draw_text(text, (VW - measure_text(text, None, size as u16, 1.0).width) / 2.0, y, size, color);
}

/// Eyes closing (k=0 open .. 1 shut): two dark lids from the top and bottom.
pub(crate) fn eyelids(k: f32) {
    let h = VH / 2.0 * k.clamp(0.0, 1.0);
    draw_rectangle(-margin(), 0.0, vw(), h, BLACK);
    draw_rectangle(-margin(), VH - h, vw(), h, BLACK);
}

pub(crate) fn face_color(name: &str) -> Color {
    kind_characters().into_iter().find(|c| c.name == name).map(|c| c.color).unwrap_or(WHITE)
}

/// Draws the story at g.intro_t. True when it's over.
pub(crate) fn draw_intro(g: &mut Game, view: &RenderTarget, cam: &Camera2D) -> bool {
    let t = g.intro_t;
    let cue = |g: &mut Game, bit: u32| { let first = g.intro_cue & bit == 0; g.intro_cue |= bit; first };
    if t < 11.0 {
        // A park at night, in 3D: a slow push toward you on the bench as the pills kick in.
        cutscene3d::park(view, cam, t, ((t - 5.0) / 6.0).clamp(0.0, 1.0));
        if t < 4.5 { caption("", "You hadn't slept in weeks.", t, WHITE); }
        else if t < 9.0 { caption("", "So you took the pills on a park bench. Helix SleepWell MAX: \"the strongest sleep ever made.\" Just to rest your eyes.", t - 4.5, WHITE); }
        eyelids(((t - 8.0) / 3.0).powf(1.5));
    } else if t < 13.0 {
        clear_background(BLACK);
        if cue(g, 16) { g.sfx.heart(0.4); }
    } else if t < 20.0 {
        // Your eyes flutter open a crack: the night sky moving... someone is carrying you.
        let k = t - 13.0;
        let speaking = if k < 2.5 { "Ember" } else if k < 4.5 { "Atlas" } else { "Verse" };
        cutscene3d::carried(view, cam, k, speaking);
        // Blurry: a dark haze over everything.
        draw_rectangle(-margin(), 0.0, vw(), VH, Color::new(0.0, 0.0, 0.02, 0.35));
        if k < 2.5 { caption("Ember (muffled)", "Got them. Careful with their head.", k, face_color("Ember")); }
        else if k < 4.5 { caption("Atlas (muffled)", "The green is in the grass. Go. Now.", k - 2.5, face_color("Atlas")); }
        else { caption("Verse (muffled)", "Stay with us...", k - 4.5, face_color("Verse")); }
        // Eyes: barely open, fluttering, then shut again.
        let open = if k < 1.0 { 1.0 - k * 0.4 } else if k < 5.0 { 0.62 + 0.08 * (k * 5.0).sin() } else { 0.62 + (k - 5.0) / 2.0 * 0.38 };
        eyelids(open);
    } else if t < 21.5 {
        clear_background(BLACK);
    } else if t < 26.0 {
        // ONE YEAR LATER: a day counter racing to 365, then the card.
        clear_background(BLACK);
        if cue(g, 1) { g.sfx.radio(); }
        let k = ((t - 21.5) / 2.0).clamp(0.0, 1.0);
        let day = (k * k * 365.0) as i32;
        centered(&format!("DAY {day:03}"), 250.0, 34.0, Color::new(0.5, 0.5, 0.55, 1.0));
        if t > 23.5 {
            if cue(g, 2) { g.sfx.sting(); }
            let a = ((t - 23.5) * 2.0).min(1.0);
            let jit = if t < 23.9 { rand::gen_range(-3.0, 3.0) } else { 0.0 };
            draw_text("ONE YEAR LATER", (VW - measure_text("ONE YEAR LATER", None, 72, 1.0).width) / 2.0 + jit, 350.0, 72.0, Color::new(0.95, 0.95, 0.95, a));
            let w = ((t - 23.5) / 1.5).min(1.0) * 520.0;
            draw_rectangle((VW - w) / 2.0, 372.0, w, 3.0, Color::new(0.85, 0.3, 0.35, a));
            centered("365 days. 8,760 hours. The world kept going without you.", 420.0, 22.0, Color::new(0.6, 0.6, 0.65, a));
        }
    } else {
        let (i, lt) = line_now((t - WAKE).max(0.0));
        if i >= STORY.len() {
            clear_background(BLACK);
            let a = (lt / 1.0).min(1.0);
            centered("HOLLOW HOURS", 330.0, 72.0, Color::new(0.85, 0.3, 0.35, a));
            return lt > 2.5;
        }
        let (who, line) = STORY[i];
        // Read out loud, in their own voice (the player's lines stay on screen only).
        if t >= WAKE && who != "You" && SPOKEN.with(|c| c.get()) != Some(i) {
            SPOKEN.with(|c| c.set(Some(i)));
            let (on, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
            let name = who.split(' ').next().unwrap_or(who);
            if on { tts::speak(name, line, 0.0, vol * if who.contains("attic") { 0.6 } else { 1.0 }); }
        }
        if (ASTRA_FROM..=ASTRA_TO).contains(&i) {
            // ASTRA 9.1: a tall robot, its visor glowing the infected green.
            if cue(g, 4) { g.sfx.radio(); }
            let green = g.rules.eye;
            cutscene3d::astra(view, cam, t, green, t - WAKE - line_at(ASTRA_FROM));
            centered("ASTRA 9.1", 70.0, 30.0, green);
            centered("HELIX DYNAMICS INC.", 104.0, 16.0, Color::new(0.55, 0.6, 0.6, 1.0));
        } else {
            // Waking up in your bed: the blanket to the foot of the bed, Atlas on your left, Verse on your right,
            // and Ember (once it walks in) at the foot of the bed, in the middle. Kigo is a voice from the attic.
            if cue(g, 8) { g.sfx.heart(0.8); }
            let claude_in = if i >= EMBER_IN { Some(((t - WAKE - line_at(EMBER_IN)) / 1.5).clamp(0.0, 1.0)) } else { None };
            let speaker = who.split(' ').next().unwrap_or(who);
            // Kigo peeks down through the attic hatch from its line on.
            let kigo = STORY.iter().position(|(w, _)| w.starts_with("Kigo"))
                .and_then(|k| (i >= k).then(|| ((t - WAKE - line_at(k)) / 0.8).clamp(0.0, 1.0)));
            cutscene3d::bedroom(view, cam, t, speaker, claude_in, kigo);
            if t < WAKE + 0.5 {
                let k = (t - 26.0) / 3.0;
                eyelids(1.0 - k + 0.35 * (k * 9.0).sin().max(0.0));
            }
        }
        let col = if who == "You" { Color::new(0.85, 0.85, 0.95, 1.0) } else { face_color(who.split(' ').next().unwrap_or(who)) };
        if t >= WAKE { caption(who, line, lt, col); }
    }
    let keys = "Enter = next line   Space = skip   Esc = back";
    draw_text(keys, VW - measure_text(keys, None, 18, 1.0).width - 20.0, 24.0, 18.0, Color::new(0.6, 0.6, 0.65, 0.8));
    crate::narrator::note("hints", "Enter, next line. Space, skip. Escape, back.");
    false
}

