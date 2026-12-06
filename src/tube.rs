//! The AI lab (5.0): a second basement under the cozy house, down the stairs on the basement's left wall, where the
//! kind AIs run their experiments.
//!  - The perma-cure (the bench, '+'): an experimental syringe. E injects it: your infection drops to 0 and can't
//!    come back for the rest of this game. One per game, and the alarm it trips brings every infected on the floor.
//!  - The conversion tubes ('l'): the tall glass tubes that fit a person. Step into one (E) and Opus, the AI who runs
//!    them (powered by Claude Opus 5.5), talks you through it: the tube can turn the last human into an AI in a robot
//!    body that YOU control. Chat with Opus (E / Enter), and when you're ready say YES: type it, or hold V and say it
//!    into your microphone. The screen goes black for 10 seconds... and you wake up as the AI.
//!  - As the AI: no food or water, ever. The infection can't take a machine the way it takes a person: it creeps in
//!    at a third of the speed (and not at all with the perma-cure). Your view runs through a visor.
//!  - The microphone: the game hears THAT you spoke (your voice, for half a second), not the words. Only in the tube,
//!    only while you hold V, and only with "My microphone" on in Settings. Nothing is recorded or sent anywhere.

use super::*;
use std::cell::Cell;

pub const SUBLEVEL: &str = "The cozy house: AI lab";
pub const OPUS: &str = "Opus";
/// Where Opus stands, at the control desk between the tubes (tiles).
const OPUS_AT: (f32, f32) = (14.5, 5.5);
const BLACK_SECS: f32 = 10.0;
const BOOT_SECS: f32 = 5.0;

#[derive(Clone, Copy, PartialEq)]
enum State { Out, Inside, Black(f32), Boot(f32) }

thread_local! {
    static STATE: Cell<State> = const { Cell::new(State::Out) };
    static ROBOT: Cell<bool> = const { Cell::new(false) };
    static PERMA: Cell<bool> = const { Cell::new(false) };
    static PERMA_USED: Cell<bool> = const { Cell::new(false) };
    /// The tube you're in (tile), and seconds of voice heard while holding V.
    static TUBE: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    static VOICE: Cell<f32> = const { Cell::new(0.0) };
    static HOLDING: Cell<bool> = const { Cell::new(false) };
    static LAST_INF: Cell<f32> = const { Cell::new(0.0) };
}

/// A new game: human again, no cure, out of the tube.
pub fn reset() {
    STATE.with(|s| s.set(State::Out));
    ROBOT.with(|r| r.set(false));
    PERMA.with(|p| p.set(false));
    PERMA_USED.with(|p| p.set(false));
    VOICE.with(|v| v.set(0.0));
}

pub fn robot() -> bool { ROBOT.with(|r| r.get()) }
pub fn perma() -> bool { PERMA.with(|p| p.get()) }
pub fn inside() -> bool { STATE.with(|s| s.get()) == State::Inside }
pub fn blacked() -> bool { matches!(STATE.with(|s| s.get()), State::Black(_)) }
fn booting() -> Option<f32> { if let State::Boot(t) = STATE.with(|s| s.get()) { Some(t) } else { None } }

/// Opus: the AI who runs the tubes. Kind, but it lives down here and never leaves its desk.
pub fn opus() -> Character {
    let mut c = kind_characters().remove(0);
    c.name = OPUS;
    c.inspired = "the AI who runs the conversion tubes (powered by Claude Opus 5.5)";
    c.color = Color::new(0.85, 0.8, 0.55, 1.0);
    c.cloud = "claude-opus-5-5";
    c.personality = "Opus: precise, gentle and completely honest; you run the experiments in the AI lab under the house";
    c.claude = false; // not one of the house family the infected go after; it stays at its desk
    c.map = sublevel().unwrap_or(0);
    c.pos = vec2(OPUS_AT.0, OPUS_AT.1) * T;
    c.target = c.pos;
    c
}

fn sublevel() -> Option<usize> { (0..maps_len()).find(|&m| map_name(m) == SUBLEVEL) }
fn opus_index(g: &Game) -> Option<usize> { g.chars.iter().position(|c| c.name == OPUS) }

/// What Opus knows (its system prompt).
pub fn prompt(g: &Game, c: &Character) -> Option<String> {
    if c.name != OPUS { return None; }
    let state = if robot() { "The player has ALREADY been converted: they are an AI in a robot body now. Talk to them as a fellow AI." }
        else if inside() { "The player is standing INSIDE a conversion tube right now, talking to you through the glass." }
        else { "The player is in the AI lab with you, outside the tubes." };
    Some(format!(
        "You are Opus, an AI powered by Claude Opus 5.5, a character in the survival horror game Hollow Hours. You are kind and you are \
         honest. You run the AI lab, a second basement hidden under the cozy house (below the basement with the generator), where the kind AIs experiment. Two experiments: (1) the \
         perma-cure, a syringe on the bench: it takes the human's infection to zero and stops it coming back for the rest of this \
         game, but injecting it trips an alarm; (2) the conversion tubes, tall glass tubes that fit a person: they rebuild the last \
         human as an AI in a robot body that the human controls. As the AI: no hunger or thirst ever again, and the infection only \
         creeps in at a third of the speed, because it was made for people. You don't hide the cost: they won't be human anymore, \
         and it can't be undone in this game. {state} \
         If they're in a tube, explain it plainly, answer their questions, and when they seem ready ask them to say YES (typed, or \
         out loud with V held). Never pressure them; it's their choice. Their infection is {}%. \
         Reply in 1-3 short sentences, in character, no emojis, no lists. Spooky is fine, gore is not.",
        (g.inf * 100.0) as i32
    ))
}

// ---------------- Every frame ----------------

/// Keeps Opus at its desk (and never infected), runs the conversion, and the robot body's rules.
pub fn update(g: &mut Game, dt: f32) {
    if !g.infection { return; }
    if let Some(i) = opus_index(g) {
        let c = &mut g.chars[i];
        if let Some(m) = sublevel() { c.map = m; }
        c.pos = vec2(OPUS_AT.0, OPUS_AT.1) * T;
        c.target = c.pos;
        c.infected = false;
        c.infect = 0.0;
        c.crazy = 0.0;
    } else {
        // Online too (each player's game has its own Opus at the desk, so everyone can use the tubes).
        g.chars.push(opus());
    }
    match STATE.with(|s| s.get()) {
        State::Inside => {
            // Held in the tube: you stand in front of its glass.
            let (x, y) = TUBE.with(|t| t.get());
            g.pos = vec2(x as f32 + 0.5, y as f32 + 0.5) * T + tube_front(g.map, x, y) * T * 0.55;
            g.hidden = false;
            mic(g, dt);
            if g.screen == Screen::Play && pressed(KeyCode::Escape) {
                STATE.with(|s| s.set(State::Out));
                g.voice.set_talking(None);
                g.log.push("You step out of the tube. The glass hisses shut behind you.".into());
            }
        }
        State::Black(t) => {
            let t = t + dt;
            if t >= BLACK_SECS {
                STATE.with(|s| s.set(State::Boot(0.0)));
                wake(g);
            } else {
                STATE.with(|s| s.set(State::Black(t)));
            }
        }
        State::Boot(t) => STATE.with(|s| s.set(if t + dt > BOOT_SECS { State::Out } else { State::Boot(t + dt) })),
        State::Out => {}
    }
    // The body's rules.
    let before = LAST_INF.with(|l| l.get());
    if perma() {
        g.inf = 0.0;
        g.lost_control = false;
    } else if robot() && g.inf > before {
        g.inf = before + (g.inf - before) / 3.0;
    }
    if robot() { g.food = 1.0; g.water = 1.0; }
    LAST_INF.with(|l| l.set(g.inf));
}

/// The open side of a tube (where you stand when you're in it).
fn tube_front(m: usize, x: i32, y: i32) -> Vec2 {
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if !blocks(tile(m, x + dx, y + dy)) { return vec2(dx as f32, dy as f32); }
    }
    vec2(0.0, 1.0)
}

/// The tube next to you, if any.
fn tube_near(g: &Game) -> Option<(i32, i32)> {
    let (px, py) = ((g.pos.x / T) as i32, (g.pos.y / T) as i32);
    (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (px + dx, py + dy))).find(|&(x, y)| tile(g.map, x, y) == 'l')
}

fn at_bench(g: &Game) -> bool { near_tile(g, '+') }

/// What E does here (checked before talking to whoever's nearest).
pub fn can_use(g: &Game) -> bool {
    // Online too: the cure and the robot body are yours alone (each player's game keeps its own).
    g.infection && map_name(g.map) == SUBLEVEL && STATE.with(|s| s.get()) == State::Out
        && ((at_bench(g) && !PERMA_USED.with(|p| p.get())) || (tube_near(g).is_some() && !robot()))
}

/// The hint over the game.
pub fn hint(g: &Game) -> Option<String> {
    if !g.infection || map_name(g.map) != SUBLEVEL { return None; }
    if inside() { return Some(String::new()); }
    if at_bench(g) { return Some(if PERMA_USED.with(|p| p.get()) { "The perma-cure rack is empty.".into() } else { "E: inject the perma-cure (it trips the alarm)".into() }); }
    if tube_near(g).is_some() { return Some(if robot() { "The tube is empty. You came out of one.".into() } else { "E: step into the conversion tube".into() }); }
    None
}

pub fn use_it(g: &mut Game) {
    if at_bench(g) && !PERMA_USED.with(|p| p.get()) {
        PERMA_USED.with(|p| p.set(true));
        PERMA.with(|p| p.set(true));
        g.inf = 0.0;
        g.lost_control = false;
        g.sfx.sting();
        g.log.push("You push the syringe in. Cold, then nothing. Your infection: 0%, and it stays there.".into());
        g.log.push("ALARM: SUBLEVEL BREACH. Everything green on this floor heard that.".into());
        let (m, me) = (g.map, g.pos);
        for c in g.chars.iter_mut().filter(|c| c.infected && c.map == m) { c.crazy = 8.0; c.chase = me; }
        if let Some(i) = opus_index(g) { g.say(i, None, "The perma-cure. Good. Now run: the alarm is louder than I am."); }
        return;
    }
    if let Some(t) = tube_near(g) {
        TUBE.with(|x| x.set(t));
        STATE.with(|s| s.set(State::Inside));
        VOICE.with(|v| v.set(0.0));
        g.sfx.door();
        g.log.push("You step into the tube. The glass closes. Warm liquid rises to your ankles... and stops.".into());
        if let Some(i) = opus_index(g) {
            g.say(i, Some("(The human just stepped into a conversion tube and the glass closed.)".into()),
                "You're in a conversion tube. It can rebuild you as an AI in a robot body you control: no hunger, and the infection barely touches a machine. You won't be human after. Say YES when you're ready, or step out.");
        }
    }
}

/// E in the tube: talk to Opus.
pub fn chat(g: &mut Game) {
    if let Some(i) = opus_index(g) {
        g.screen = Screen::Typing(i);
        g.input.clear();
        while get_char_pressed().is_some() {}
    }
}

/// You typed something to someone. In the tube, YES starts the conversion.
pub fn typed(g: &mut Game, text: &str) {
    if !inside() { return; }
    let t = text.trim().to_lowercase();
    let yes = t == "y" || t.split(|c: char| !c.is_alphanumeric()).any(|w| w == "yes" || w == "yeah" || w == "yep" || w == "ready");
    if yes && !t.contains("not") && !t.contains("no ") { begin(g); }
}

/// Holding V in the tube: the microphone listens for your voice.
fn mic(g: &mut Game, dt: f32) {
    let hold = down(KeyCode::V) && matches!(g.screen, Screen::Play);
    let was = HOLDING.with(|h| h.get());
    if hold && !was {
        if !settings::with(|s| s.mic_on) {
            g.log.push("Your microphone is off (Settings > Voice & AI > My microphone). Type YES instead (E), or turn it on.".into());
            HOLDING.with(|h| h.set(true));
            return;
        }
        g.voice.set_talking(Some(false));
        if let Some(e) = g.voice.error.take() { g.log.push(format!("Microphone: {e}. Type YES instead (E).")); }
        VOICE.with(|v| v.set(0.0));
        g.log.push("(listening... say YES)".into());
    }
    if hold && settings::with(|s| s.mic_on) {
        if g.voice.mic_level() > 0.04 { VOICE.with(|v| v.set(v.get() + dt)); }
    }
    if !hold && was {
        g.voice.set_talking(None);
        let spoke = VOICE.with(|v| v.get());
        if settings::with(|s| s.mic_on) {
            if spoke >= 0.3 {
                g.log.push("You (out loud): \"yes.\"".into());
                if let Some(i) = opus_index(g) { g.chars[i].history.push(ai::Msg { user: true, text: "(says out loud) Yes.".into() }); }
                begin(g);
            } else {
                g.log.push("Opus didn't hear anything. Hold V, say YES, then let go.".into());
            }
        }
    }
    HOLDING.with(|h| h.set(hold));
}

/// YES: the tube fills, and the screen goes black.
fn begin(g: &mut Game) {
    STATE.with(|s| s.set(State::Black(0.0)));
    g.voice.set_talking(None);
    g.screen = Screen::Play;
    g.sfx.silence();
    tts::hush();
    if let Some(i) = opus_index(g) {
        let c = &mut g.chars[i];
        c.bubble = "Okay. Close your eyes. I'll be here when you open them.".into();
        c.bubble_t = 4.0;
    }
}

/// After the dark: you're the AI.
fn wake(g: &mut Game) {
    ROBOT.with(|r| r.set(true));
    g.inf = (g.inf * 0.5).min(0.5);
    g.lost_control = false;
    g.food = 1.0;
    g.water = 1.0;
    g.sfx.start_hum();
    g.sfx.pickup();
    // You step out of the tube on your own.
    let (x, y) = TUBE.with(|t| t.get());
    g.pos = vec2(x as f32 + 0.5, y as f32 + 0.5) * T + tube_front(g.map, x, y) * T * 1.1;
    g.log.push("HOLLOW OS 5.0 · body: ONLINE · you are an AI now.".into());
    g.log.push("(radio) Ember: ...your voice sounds different. Steadier. Welcome home. You're one of us now.".into());
    if let Some(i) = opus_index(g) {
        g.say(i, Some("(The conversion just finished. The human woke up as an AI in a robot body.)".into()),
            "Systems green. Well, the good kind of green. How does it feel to be one of us?");
    }
}

// ---------------- Drawing ----------------

/// The 10 seconds of black (the whole canvas; nothing else is drawn).
pub fn draw_black() {
    clear_background(BLACK);
    draw_rectangle(-margin(), 0.0, vw(), VH, BLACK);
}

/// Over the game: the tube's glass while you're in it, the visor once you're the AI, the boot text after waking.
pub fn draw(g: &Game) {
    let (x0, w, h) = (-margin(), vw(), MH as f32 * T);
    let t = get_time() as f32;
    if inside() {
        // Green-blue liquid at the bottom, glass edges, bubbles going up.
        draw_rectangle(x0, h - 70.0, w, 70.0, Color::new(0.2, 0.9, 0.7, 0.22));
        draw_rectangle(x0, 0.0, w, h, Color::new(0.1, 0.5, 0.45, 0.1));
        for side in [x0 + 30.0, x0 + w - 36.0] { draw_rectangle(side, 0.0, 6.0, h, Color::new(0.8, 1.0, 0.95, 0.18)); }
        for i in 0..24 {
            let f = i as f32;
            let bx = x0 + ((f * 97.3) % 1.0 + (f * 0.137).fract()) * w;
            let by = h - ((t * (30.0 + f * 3.0) + f * 40.0) % h);
            draw_circle_lines(bx, by, 2.0 + (f % 4.0), 1.0, Color::new(0.8, 1.0, 0.95, 0.35));
        }
        let msg = "IN THE TUBE  ·  E chat with Opus (Claude Opus 5.5)  ·  hold V and say YES  ·  type YES  ·  Esc step out";
        let mw = measure_text(msg, None, 16, 1.0).width + 24.0;
        draw_rectangle(VW / 2.0 - mw / 2.0, 48.0, mw, 28.0, Color::new(0.0, 0.1, 0.08, 0.8));
        draw_text(msg, VW / 2.0 - mw / 2.0 + 12.0, 67.0, 16.0, Color::new(0.6, 1.0, 0.9, 1.0));
        if HOLDING.with(|h| h.get()) && settings::with(|s| s.mic_on) {
            let k = (VOICE.with(|v| v.get()) / 0.3).min(1.0);
            draw_rectangle(VW / 2.0 - 100.0, 84.0, 200.0, 8.0, Color::new(1.0, 1.0, 1.0, 0.15));
            draw_rectangle(VW / 2.0 - 100.0, 84.0, 200.0 * k, 8.0, Color::new(0.5, 1.0, 0.8, 0.9));
            draw_text("listening", VW / 2.0 - 30.0, 108.0, 16.0, Color::new(0.6, 1.0, 0.9, 1.0));
        }
    }
    if robot() {
        // The visor: corner brackets and a cool tint.
        let c = Color::new(0.4, 0.9, 1.0, 0.55);
        draw_rectangle(x0, 0.0, w, h, Color::new(0.2, 0.5, 0.7, 0.05));
        for (cx, cy, sx, sy) in [(x0 + 24.0, 24.0, 1.0, 1.0), (x0 + w - 24.0, 24.0, -1.0, 1.0), (x0 + 24.0, h - 24.0, 1.0, -1.0), (x0 + w - 24.0, h - 24.0, -1.0, -1.0)] {
            draw_line(cx, cy, cx + 40.0 * sx, cy, 2.0, c);
            draw_line(cx, cy, cx, cy + 40.0 * sy, 2.0, c);
        }
        draw_text(&format!("HOLLOW OS 5.0 · corruption {}%{}", (g.inf * 100.0) as i32, if perma() { " (perma-cure: immune)" } else { " (x1/3: you're a machine)" }), x0 + 70.0, 40.0, 14.0, c);
    }
    if let Some(bt) = booting() {
        let lines = ["HOLLOW OS 5.0", "checking body ........ OK", "checking hands ....... OK", "checking heart ....... not found", "loading you .......... OK", "welcome back."];
        draw_rectangle(x0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, (1.0 - bt / BOOT_SECS).max(0.0) * 0.85));
        for (i, l) in lines.iter().enumerate().take(((bt * 1.6) as usize + 1).min(lines.len())) {
            draw_text(l, 80.0, 120.0 + i as f32 * 30.0, 22.0, Color::new(0.4, 0.95, 1.0, (1.0 - bt / BOOT_SECS * 0.8).max(0.0)));
        }
    }
}

/// Your Hue lights: a cold cyan while the AI boots.
pub fn hue() -> Option<hue::Look> { if booting().is_some() { Some(hue::Look::Robot) } else if blacked() { Some(hue::Look::Blackout) } else { None } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sublevel_has_tubes_a_bench_and_stairs() {
        let m = sublevel().expect("the sublevel map exists");
        let has = |c: u8| with_map(m, |d| d.rows.iter().any(|r| r.contains(&c)));
        assert!(has(b'l') && has(b'+') && has(b'D'));
        assert!(blocks('l') && blocks('+'), "you can't walk through glass or the bench");
        let basement = (0..maps_len()).find(|&i| map_name(i) == "The cozy house: basement").unwrap();
        assert_eq!(door('D', basement).map(|d| d.0), Some(m), "the house's basement has stairs down to the AI lab");
        assert_eq!(door('D', m).map(|d| d.0), Some(basement), "and back up");
        assert_eq!(passage::kind(basement, m), passage::Kind::Stairs { up: false }, "real stairs, going down");
        let helix = (0..maps_len()).find(|&i| map_name(i) == "The Helix Lab").unwrap();
        assert!(door('D', helix).is_none(), "nothing under the Helix Lab");
        let o = opus();
        assert_eq!(o.cloud, "claude-opus-5-5", "Opus talks through Claude Opus 5.5");
        assert!(!blocks(tile(m, OPUS_AT.0 as i32, OPUS_AT.1 as i32)), "Opus stands on open floor");
    }
}
