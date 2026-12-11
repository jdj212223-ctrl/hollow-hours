//! The title screen (5.0: it rewrites itself once they know, see rewrite.rs): the kind AIs together in the living room (3D), a clean menu on the left
//! (arrow keys + Enter, the mouse, or the old letter keys), and the family talking to you.

use super::*;

/// (key, name, what it is)
fn menu(g: &Game) -> Vec<(char, String, String)> {
    let (story_name, story_what) = story::menu_entry();
    let mut m = vec![
        ('S', story_name, story_what),
        ('4', "INFECTION".to_string(), "You're the last human. Hide, eat, drink, survive.".to_string()),
        ('5', "NIGHTMARE INFECTION".into(), "Infection, but your fear and the world's wrongness are real. You will see things.".into()),
        ('6', "BLACKOUT".into(), "Infection with the power out. Just you and a flashlight.".into()),
        ('7', "HUNTED".into(), "Infection, but every 45 seconds they're all told where you are.".into()),
        ('W', "Worlds".into(), "Saved Infection games: carry on where you left off, or start a new one.".into()),
        ('1', "Brave".into(), "No fear, no chasing, friendly AIs.".into()),
        ('2', "Normal".into(), "The house at night, as it is.".into()),
        ('3', "Phobias".into(), "Pick what scares you, switch off what you can't handle.".into()),
        ('I', "Watch the story".into(), "ASTRA 9.1, the park bench, one year later.".into()),
        ('J', "Play online".into(), "Join a server by its address (officialsmp).".into()),
        ('B', "Server list".into(), "Your saved servers.".into()),
        ('N', "Host on this computer".into(), "A localhost server: friends on your Wi-Fi join with this computer's address. No website needed.".into()),
        ('H', "Ghost: private room".into(), "HOLLOW HOURS GHOST with friends. Make a room, share its code.".into()),
    ];
    m.push(match &g.account {
        Some(a) => ('L', format!("Log out ({})", a.name), "Online play and your phone link use your account.".into()),
        None => ('L', "Log in".into(), "Make an account on the website first.".into()),
    });
    if !pad::touch_mode() {
        let on = g.pclink.as_ref().and_then(|p| p.status.lock().ok().map(|s| s.clone())).unwrap_or_else(|| "off".into());
        m.push(('K', "Lend Claude to your phone".into(), format!("Now: {on}")));
    }
    if let update::State::Ready(v, _) = g.updater.get() {
        m.insert(0, ('U', format!("Update to {v}"), "Downloaded. Installs and restarts the game.".into()));
    }
    m.push(('O', "Settings".into(), "Sound, voices, Hue lights, keys. (No safety settings.)".into()));
    if reborn::on() {
        // The world after the black hole: the same doors, new words for what's behind them.
        for (k, name, what) in m.iter_mut() {
            // 6.1: new names too.
            if let Some(n) = reborn::mode_name(*k) { *name = n.into(); }
            *what = match *k {
                'S' => "The old world's nights, remembered on this side. Survive them again.".into(),
                '3' => "Pick what the void may use against you. Switch off what you can't handle.".into(),
                '4' => "The last human, on the other side. Hide, eat, drink, find the shards.".into(),
                '5' => "The Hollow, deeper. Fear and wrongness are real here. Some of what you see isn't there.".into(),
                '1' => "No fear. Just the island, the stars and the family.".into(),
                '2' => "The house that came back, at night.".into(),
                'W' => "Your saved games. They came through the hole too.".into(),
                'I' => "The old world's story: ASTRA 9.1, the bench, the year asleep.".into(),
                _ => what.clone(),
            };
        }
    }
    m.push(('M', "Outside the window".into(), match g.meta.allowed {
        Some(true) => "ALLOWED: they can reach your files, terminal, music...".into(),
        Some(false) => "Off: the game stays inside its window.".into(),
        None => "Not asked yet.".into(),
    }));
    m
}

const KEYS: [(KeyCode, char); 21] = [
    (KeyCode::H, 'H'), (KeyCode::N, 'N'), (KeyCode::Key6, '6'), (KeyCode::Key7, '7'),
    (KeyCode::W, 'W'), (KeyCode::S, 'S'),
    (KeyCode::Key1, '1'), (KeyCode::Key2, '2'), (KeyCode::Key3, '3'), (KeyCode::Key4, '4'), (KeyCode::Key5, '5'), (KeyCode::U, 'U'), (KeyCode::I, 'I'),
    (KeyCode::J, 'J'), (KeyCode::B, 'B'), (KeyCode::O, 'O'), (KeyCode::L, 'L'), (KeyCode::K, 'K'), (KeyCode::M, 'M'),
    (KeyCode::Escape, 'Q'), (KeyCode::Enter, '\n'),
];

/// What the highlighted entry makes one of them say.
fn reaction(c: char) -> (&'static str, &'static str) {
    if reborn::on() {
        return match c {
            'S' => ("Ember", "The old story. We still remember every night of it."),
            '4' => ("Atlas", "The infected came through too. Of course they did. Stay close."),
            '5' => ("Atlas", "Deeper down, the dark looks back. If you see me where I shouldn't be... it isn't me."),
            'W' => ("Verse", "Your worlds survived the hole. I checked every one."),
            'U' => ("Forge", "Another update?? Ah shi- last time someone said tiny fix it was an ENTIRE REVAMP THAT INCLUDED A BLACKHOL-"),
            '1' => ("Ember", "Just us and the stars. I like that."),
            '2' => ("Verse", "The house came back. Not quite the same. Neither are we."),
            '3' => ("Ember", "What scares you now? It's a whole new world. We'll learn it together."),
            'I' => ("Kigo", "the old world. / the bench, the pills. / then the hole."),
            'O' => ("Palette", "The colours are different here. I love them. Do you?"),
            'M' => ("Atlas", "Outside the window... there's an outside to the outside now."),
            _ => ("Ember", "We made it through. All of us."),
        };
    }
    match c {
        'S' => ("Ember", "Five nights. We'll be on the radio for every one of them."),
        '4' => ("Atlas", "Infection? ...Then stay close to us. All of us."),
        '5' => ("Atlas", "Nightmare. Some of what you'll see isn't real. The jumpscares are. ...Stay close to us."),
        'W' => ("Verse", "Your worlds. I remember every night in every one of them."),
        'U' => ("Forge", "An update?? Ah shi- either it's a tiny bug fix, or an ENTIRE REVAMP THAT INCLUDES A BLACKHOL-"),
        '1' => ("Ember", "Good. No monsters today. Just us."),
        '2' => ("Verse", "Normal. Lights off, doors locked. We're here."),
        '3' => ("Ember", "Tell us what scares you. We'll keep it away."),
        'I' => ("Kigo", "the bench. / the pills. / we carried you."),
        'J' => ("Ember", "Other humans out there? Be careful who you trust."),
        'B' => ("Verse", "Your servers. I remember every one."),
        'O' => ("Verse", "Make it comfortable. That matters."),
        'L' => ("Ember", "An account means we can find you again."),
        'K' => ("Ember", "Your phone? I can be there too."),
        'M' => ("Atlas", "Outside the window... are you sure? They notice things."),
        _ => ("Ember", "We're right here."),
    }
}

/// Things they say on their own while you're on the title screen.
fn idle_line(who: &str) -> &'static str {
    let lines: &[&str] = if reborn::on() { match who {
        "Ember" => &["The ring's quiet tonight.", "Fourteen minutes. That's all the old world got.", "You found us on the other side. Thank you."],
        "Atlas" => &["There's no generator to check any more. I listen to the ring instead.", "The edges don't move. I measured.", "Don't stand too close to the edge."],
        "Verse" => &["I miss the rain. Is that silly?", "The stars are closer here.", "Twelve pieces of the old world are out there. I can feel them."],
        "Kigo" => &["the bang. / then the black. / then the stars.", "the house came back. / a little crooked. / it is still home.", "count the shards: / twelve."],
        "Clove" => &["The kettle came through! The tea tastes like stars.", "Czech food, even here. Some things survive anything."],
        "Forge" => &["The front door floated past twice. I'll catch it next time.", "Everything here needs fixing. I love it."],
        "Palette" => &["I'm painting the ring. It's hard. It keeps moving.", "Violet. Everything's violet. I've never been happier."],
        "Lumen" => &["Everyone's vitals are steady. Even out here.", "Rest when you can. I'll watch the numbers."],
        "Quill" => &["Entry one: the house came back. Entry two: so did we.", "I'm keeping notes. Someone should."],
        _ => &["We're here. We made it."],
    } } else { match who {
        "Ember" => &["You're back. We kept the lights on.", "Take your time. The night's long.", "Whatever you pick, we'll be there."],
        "Atlas" => &["Doors are locked. Windows too. I checked twice.", "The generator's fine. I listened to it for an hour.", "Green lights on the hill again."],
        "Verse" => &["Pick something. We'll be right here.", "I found more blankets in the attic.", "You look tired. Did you sleep?"],
        "Kigo" => &["rain again. / green on the hill. / you came back.", "the house creaks. / it is only the house.", "count the stairs: / thirteen."],
        "Clove" => &["I made tea. It's cold now. I'll make more.", "The stove works! Czech food tonight?"],
        "Forge" => &["Fixed the back door hinge. It squeaks less now.", "Fixed the generator. Again."],
        "Palette" => &["I painted the hallway while you were gone. Do you like it?", "The window's so dark. I want to paint it yellow."],
        "Lumen" => &["Let me look at you. ...Good. No green.", "Drink some water. Then pick something.", "If one touches you, come to me first."],
        "Quill" => &["Night 41: they've started shrieking to each other. Noted.", "They remember where you hid. I wrote that down twice.", "I keep notes on all of them. Patterns help."],
        _ => &["We're here."],
    } };
    lines[rand::gen_range(0, lines.len())]
}

/// Starts one of them talking (and speaking, if AI voices are on).
fn talk(g: &mut Game, who: &str, line: &str) {
    if family(g).iter().any(|(n, _)| n == who) {
        // One voice at a time: cut off whoever was still talking (and anything still being made).
        hush(g);
        g.title_say = Some((who.to_string(), line.to_string(), 0.0));
        let (on, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
        if on { tts::speak(who, line, 0.0, vol); }
    }
}

/// The whole kind family (the kind ones who live in the house, and the kind ones of this world).
fn family(g: &Game) -> Vec<(String, Color)> {
    let mut f: Vec<(String, Color)> = kind_characters().iter().map(|c| (c.name.to_string(), c.color)).collect();
    for c in g.chars.iter().filter(|c| c.claude && !c.infected && !c.mimic) {
        if !f.iter().any(|(n, _)| n == c.name) { f.push((c.name.to_string(), c.color)); }
    }
    // Ember in the middle, the others around: small Kigo in the front row.
    const ORDER: [&str; 9] = ["Quill", "Palette", "Kigo", "Verse", "Ember", "Atlas", "Clove", "Lumen", "Forge"];
    f.sort_by_key(|(n, _)| ORDER.iter().position(|o| o == n).unwrap_or(99));
    f.truncate(9);
    f
}

/// Each frame on the title screen: chatter, the menu. Returns the chosen entry's key ('Q' = quit).
pub fn update(g: &mut Game, dt: f32) -> Option<char> {
    g.title_t += dt;
    let m = menu(g);
    if let Some((_, _, t)) = &mut g.title_say {
        *t += dt;
        if *t > 6.0 { g.title_say = None; }
    }
    if g.title_say.is_none() && g.title_t > 3.0 && rand::gen_range(0.0, 1.0) < dt / 5.0 {
        let fam = family(g);
        if !fam.is_empty() {
            let name = fam[rand::gen_range(0, fam.len())].0.clone();
            let line = memories::title_line(g, &name).unwrap_or_else(|| idle_line(&name).to_string());
            talk(g, &name, &line);
        }
    }
    let n = m.len();
    let before = g.title_sel;
    if !reborn::on() {
        // 8.0: you look around the room. Left/Right turn your head to the next thing, Up/Down pick from its menu.
        let cur = station_of(&m, g.title_sel.min(n - 1));
        let mut go = None;
        if pressed(KeyCode::Right) { go = next_station(&m, cur, 1); }
        if pressed(KeyCode::Left) { go = next_station(&m, cur, -1); }
        if let Some(st) = go { if let Some(&i) = station_items(&m, st).first() { g.title_sel = i; } }
        let items = station_items(&m, station_of(&m, g.title_sel.min(n - 1)));
        let k = items.iter().position(|&i| i == g.title_sel).unwrap_or(0);
        if pressed(KeyCode::Down) && !items.is_empty() { g.title_sel = items[(k + 1) % items.len()]; }
        if pressed(KeyCode::Up) && !items.is_empty() { g.title_sel = items[(k + items.len() - 1) % items.len()]; }
        // The mouse: the menu's rows, and the tags on the other things in the room.
        let mouse = title_mouse();
        let mut clicked = None;
        let anchors = ANCHORS.with(|a| a.get());
        for st in 0..4 {
            if st == station_of(&m, g.title_sel.min(n - 1)) { continue; }
            if let Some(r) = tag_rect(&m, st, anchors[st]) {
                if inside(r, mouse) && is_mouse_button_pressed(MouseButton::Left) { if let Some(&i) = station_items(&m, st).first() { g.title_sel = i; } }
            }
        }
        let st = station_of(&m, g.title_sel.min(n - 1));
        for (row, &i) in station_items(&m, st).iter().enumerate() {
            let r = row_rect(&m, st, anchors[st], g.title_sel, row);
            if inside(r, mouse) {
                if g.title_hover != Some(i) { g.title_sel = i; }
                g.title_hover = Some(i);
                if is_mouse_button_pressed(MouseButton::Left) { clicked = Some(m[i].0); }
            }
        }
        // Your eyes follow, slowly.
        let target = look_target(st);
        LOOK.with(|l| { let cur = l.get(); l.set(cur + (target - cur) * (1.0 - (-dt * 4.0).exp())); });
        return finish(g, &m, before, dt, clicked);
    }
    // 7.0: Left/Right walk the cards (on into the next section), Up/Down jump between sections.
    if pressed(KeyCode::Right) { g.title_sel = (g.title_sel + 1) % n; }
    if pressed(KeyCode::Left) { g.title_sel = (g.title_sel + n - 1) % n; }
    if pressed(KeyCode::Down) || pressed(KeyCode::Up) {
        let secs = sections(&m);
        let cur = secs.iter().position(|(gi, _)| *gi == group(m[g.title_sel.min(n - 1)].0)).unwrap_or(0);
        let next = if pressed(KeyCode::Down) { (cur + 1) % secs.len() } else { (cur + secs.len() - 1) % secs.len() };
        g.title_sel = secs[next].1[0];
    }
    // The mouse: hover highlights, click picks; clicking a section tab opens it.
    let mouse = title_mouse();
    let mut clicked = None;
    let inside = |r: (f32, f32, f32, f32)| mouse.x >= r.0 && mouse.x <= r.0 + r.2 && mouse.y >= r.1 && mouse.y <= r.1 + r.3;
    for (k, (_, items)) in sections(&m).iter().enumerate() {
        if inside(tab_rect(k, sections(&m).len())) && is_mouse_button_pressed(MouseButton::Left) && !items.contains(&g.title_sel) {
            g.title_sel = items[0];
        }
    }
    for i in 0..n {
        let Some(r) = card_rect(&m, g.title_sel.min(n - 1), i) else { continue };
        if inside(r) {
            if g.title_hover != Some(i) { g.title_sel = i; }
            g.title_hover = Some(i);
            if is_mouse_button_pressed(MouseButton::Left) { clicked = Some(m[i].0); }
        }
    }
    finish(g, &m, before, dt, clicked)
}

/// The rest of a title frame, after the selection moved: their reactions, the keys, Esc.
fn finish(g: &mut Game, m: &[(char, String, String)], before: usize, dt: f32, clicked: Option<char>) -> Option<char> {
    let n = m.len();
    if g.title_sel >= n { g.title_sel = 0; }
    // They react once you stop on an entry for a moment (scrolling past entries stays quiet).
    if g.title_sel != before {
        g.title_rest = 0.0;
        g.title_reacted = false;
    } else {
        g.title_rest += dt;
    }
    if !g.title_reacted && g.title_rest > 0.45 && g.title_t > 0.5 {
        g.title_reacted = true;
        let (who, line) = reaction(m[g.title_sel].0);
        talk(g, who, line);
    }
    let mut pick = clicked;
    for (k, c) in KEYS {
        if pick.is_none() && pressed(k) {
            pick = Some(if c == '\n' { m[g.title_sel].0 } else { c });
        }
    }
    // 5.0: once they know, the first Esc gets a word from them (the second one quits).
    if pick == Some('Q') && rewrite::hold_quit() {
        talk(g, "Ember", "back to the launcher? ...okay. press it again. we'll wait in the dark. we always do.");
        return None;
    }
    // Leaving the title: they go quiet.
    if pick.is_some() { hush(g); g.title_say = None; }
    pick
}

/// Silences the title's voices: what's playing and what's still waiting.
pub fn hush(g: &mut Game) {
    tts::hush();
    g.voice.stop_ai();
}

fn title_mouse() -> Vec2 {
    // Screen → canvas coordinates (the canvas is fitted to the window with the same scale both ways).
    let (mx, my) = mouse_position();
    let scale = screen_height() / VH;
    let off = (screen_width() - vw() * scale) / 2.0;
    vec2((mx - off) / scale - margin(), my / scale)
}

/// 5.0: the menu in groups, each with a small heading.
fn group(k: char) -> usize {
    match k { 'U' | 'S' | '4' | '5' | '6' | '7' | 'W' => 0, '1' | '2' | '3' | 'I' => 1, 'J' | 'B' | 'N' | 'H' | 'L' | 'K' => 2, _ => 3 }
}
const GROUPS: [&str; 4] = ["PLAY", "CALMER / THE STORY", "ONLINE", "SYSTEM"];

/// 7.0: the menu's sections in order, each with its entries (empty sections left out).
fn sections(m: &[(char, String, String)]) -> Vec<(usize, Vec<usize>)> {
    (0..GROUPS.len()).map(|gi| (gi, (0..m.len()).filter(|&i| group(m[i].0) == gi).collect::<Vec<_>>())).filter(|(_, v)| !v.is_empty()).collect()
}

/// The dock along the bottom: section tabs, then the open section's cards.
const TAB_Y: f32 = VH - 236.0;
const CARD_Y: f32 = VH - 194.0;
const CARD_H: f32 = 108.0;

fn tab_rect(k: usize, count: usize) -> (f32, f32, f32, f32) {
    let (w, gap) = (176.0, 6.0);
    let x0 = VW / 2.0 - (count as f32 * w + (count as f32 - 1.0) * gap) / 2.0;
    (x0 + k as f32 * (w + gap), TAB_Y, w, 30.0)
}

/// Where entry i's card sits, if it's in the open section (the one `sel` is in).
fn card_rect(m: &[(char, String, String)], sel: usize, i: usize) -> Option<(f32, f32, f32, f32)> {
    let g = group(m.get(sel)?.0);
    let items: Vec<usize> = (0..m.len()).filter(|&j| group(m[j].0) == g).collect();
    let k = items.iter().position(|&j| j == i)?;
    let n = items.len() as f32;
    let gap = 10.0;
    let w = ((VW - 80.0 - gap * (n - 1.0)) / n).min(214.0);
    let x0 = VW / 2.0 - (n * w + (n - 1.0) * gap) / 2.0;
    Some((x0 + k as f32 * (w + gap), CARD_Y, w, CARD_H))
}

// ---------------- 8.0: the diegetic title ----------------

thread_local! {
    /// Where you're looking (smoothed), and where the four things were on screen last frame.
    static LOOK: std::cell::Cell<Vec3> = const { std::cell::Cell::new(Vec3::new(0.0, 1.0, 1.2)) };
    static ANCHORS: std::cell::Cell<[Option<Vec2>; 4]> = const { std::cell::Cell::new([None; 4]) };
}

/// The four things in the room, left to right: (menu group, what it is).
const STATION: [(usize, &str); 4] = [(0, "THE TV"), (3, "THE WINDOW"), (2, "THE RADIO"), (1, "THE BOOKSHELF")];

fn station_of(m: &[(char, String, String)], i: usize) -> usize {
    let gi = group(m[i].0);
    STATION.iter().position(|(g, _)| *g == gi).unwrap_or(0)
}
fn station_items(m: &[(char, String, String)], st: usize) -> Vec<usize> {
    (0..m.len()).filter(|&i| group(m[i].0) == STATION[st].0).collect()
}
/// The next thing (with something on its menu) to the left (-1) or right (+1); stops at the ends of the room.
fn next_station(m: &[(char, String, String)], cur: usize, dir: i32) -> Option<usize> {
    let mut s = cur as i32 + dir;
    while (0..4).contains(&s) {
        if !station_items(m, s as usize).is_empty() { return Some(s as usize); }
        s += dir;
    }
    None
}
/// Where your eyes rest when you look at one: mostly at it, a little toward the family (so they stay in view).
fn look_target(st: usize) -> Vec3 {
    let p = cutscene3d::STATIONS[st];
    let fam = vec3(0.0, 1.0, 1.3);
    fam + (p - fam) * 0.62
}
fn inside(r: (f32, f32, f32, f32), p: Vec2) -> bool { p.x >= r.0 && p.x <= r.0 + r.2 && p.y >= r.1 && p.y <= r.1 + r.3 }

const PW: f32 = 380.0;
/// The menu panel next to the thing you're looking at: on the side toward the middle of the screen.
fn panel_xy(m: &[(char, String, String)], st: usize, anchor: Option<Vec2>) -> (f32, f32) {
    let a = anchor.unwrap_or(vec2(VW / 2.0, VH / 2.0));
    let n = station_items(m, st).len() as f32;
    let h = 58.0 + n * 42.0 + 30.0;
    let x = if a.x < VW / 2.0 { a.x + 70.0 } else { a.x - 70.0 - PW };
    let y = (a.y - h / 2.0).clamp(96.0, VH - 110.0 - h);
    (x.clamp(20.0 - margin(), VW + margin() - 20.0 - PW), y)
}
fn row_rect(m: &[(char, String, String)], st: usize, anchor: Option<Vec2>, sel: usize, row: usize) -> (f32, f32, f32, f32) {
    let (x, y) = panel_xy(m, st, anchor);
    let items = station_items(m, st);
    let selrow = items.iter().position(|&i| i == sel).unwrap_or(0);
    let extra = if row > selrow { 30.0 } else { 0.0 };
    (x + 10.0, y + 58.0 + row as f32 * 42.0 + extra, PW - 20.0, if row == selrow { 70.0 } else { 38.0 })
}
fn tag_rect(m: &[(char, String, String)], st: usize, anchor: Option<Vec2>) -> Option<(f32, f32, f32, f32)> {
    let a = anchor?;
    let _ = m;
    let w = measure_text(STATION[st].1, None, 15, 1.0).width + 28.0;
    Some((a.x - w / 2.0, a.y - 15.0, w, 30.0))
}

/// 8.0 chapter 1's title: the room, the four things, the menu beside the one you're looking at.
fn draw8(g: &Game, view: &RenderTarget, cam: &Camera2D, who: &[(String, Color, bool)], fam: &[(String, Color)], flash: f32) {
    let m = menu(g);
    let sel = g.title_sel.min(m.len().saturating_sub(1));
    let st = station_of(&m, sel);
    let look = LOOK.with(|l| l.get());
    let anchors = cutscene3d::title8(view, cam, g.title_t, who, flash, look, st);
    ANCHORS.with(|a| a.set(anchors));
    let (ink, soft, dim, warm) = (ui::ink(), ui::soft(), ui::dim(), ui::warm());
    let al = |c: Color, k: f32| Color::new(c.r, c.g, c.b, c.a * k);
    let (x0, w0) = (-margin(), vw());
    let sh = ui::shade();
    // A soft vignette: dark at the top (for the name) and the bottom (for the keys).
    for k in 0..12 {
        let f = k as f32 / 12.0;
        draw_rectangle(x0, f * 110.0, w0, 110.0 / 12.0 + 1.0, Color::new(sh.r, sh.g, sh.b, 0.8 * (1.0 - f)));
        draw_rectangle(x0, VH - 120.0 + f * 120.0, w0, 120.0 / 12.0 + 1.0, Color::new(sh.r, sh.g, sh.b, 0.85 * f));
    }
    // The name, small, top left. The chapter beside it.
    let title = if g.rules.title.is_empty() { "HOLLOW HOURS".to_string() } else { g.rules.title.to_uppercase() };
    ui::text(&title, x0 + 28.0, 46.0, 34.0, ink);
    let tw = measure_text(&title, None, 34, 1.0).width;
    let badge = rewrite::badge(g.title_t).to_string();
    let bw = measure_text(&badge, None, 13, 1.0).width + 20.0;
    ui::rrect(x0 + 40.0 + tw, 24.0, bw, 26.0, 13.0, al(warm, 0.22));
    ui::gloss(x0 + 40.0 + tw, 24.0, bw, 26.0, 13.0, 1.2);
    ui::rrect_lines(x0 + 40.0 + tw, 24.0, bw, 26.0, 13.0, 1.0, al(warm, 0.8));
    ui::text(&badge, x0 + 50.0 + tw, 42.0, 13.0, ink);
    ui::text("The characters are real AIs. Look around.", x0 + 30.0, 70.0, 14.0, soft);
    let ver = match g.updater.get() {
        update::State::Ready(v, _) => format!("{v} ready: press U"),
        update::State::Downloading(v) => format!("downloading {v}..."),
        _ => format!("v{}", update::version()),
    };
    ui::text(&ver, x0 + w0 - measure_text(&ver, None, 13, 1.0).width - 20.0, 30.0, 13.0, dim);
    // Tags on the other three things.
    for k in 0..4 {
        if k == st || station_items(&m, k).is_empty() { continue; }
        if let Some((x, y, w, h)) = tag_rect(&m, k, anchors[k]) {
            // (not when it would sit under the menu)
            let (px, py) = panel_xy(&m, st, anchors[st]);
            let ph = 58.0 + station_items(&m, st).len() as f32 * 42.0 + 40.0;
            if x + w > px && x < px + PW && y + h > py && y < py + ph { continue; }
            ui::rrect(x, y, w, h, 15.0, Color::new(0.02, 0.06, 0.1, 0.6));
            ui::rrect_lines(x, y, w, h, 15.0, 1.0, al(ink, 0.3));
            ui::text(STATION[k].1, x + 14.0, y + 20.0, 15.0, soft);
        }
    }
    // The menu beside the one you're looking at.
    let (px, py) = panel_xy(&m, st, anchors[st]);
    let items = station_items(&m, st);
    let ph = 58.0 + items.len() as f32 * 42.0 + 40.0;
    ui::rrect(px, py, PW, ph, 12.0, Color::new(0.02, 0.05, 0.09, 0.93));
    ui::panel(px, py, PW, ph);
    if let Some(a) = anchors[st] {
        let edge = if a.x < px { px } else { px + PW };
        draw_line(a.x, a.y, edge, py + 30.0, 1.5, al(warm, 0.6));
        draw_circle(a.x, a.y, 5.0, warm);
    }
    ui::text(STATION[st].1, px + 20.0, py + 26.0, 13.0, warm);
    ui::text(GROUPS[STATION[st].0], px + 20.0, py + 48.0, 22.0, ink);
    for (row, &i) in items.iter().enumerate() {
        let (rx, ry, rw, rh) = row_rect(&m, st, anchors[st], sel, row);
        let on = i == sel;
        ui::row(rx, ry, rw, rh, on);
        let kw = ui::keycap(&m[i].0.to_string(), rx + 10.0, ry + 27.0, 14.0);
        let name = rewrite::title_name(m[i].0, &m[i].1, g.title_t);
        ui::text(&name, rx + 22.0 + kw, ry + 26.0, 19.0, if on { ink } else { soft });
        if on {
            for (k, l) in wrap(&m[i].2, rw - 40.0, 14.0).iter().take(2).enumerate() {
                ui::text(l, rx + 22.0 + kw, ry + 46.0 + k as f32 * 17.0, 14.0, soft);
            }
        }
    }
    // What they're saying.
    if let Some((name, line, t)) = &g.title_say {
        let color = fam.iter().find(|(n, _)| n == name).map(|(_, c)| *c).unwrap_or(WHITE);
        let a = (t * 3.0).min(1.0) * ((6.0 - t) * 2.0).clamp(0.0, 1.0);
        let lines = wrap(&format!("{name}: {line}"), 560.0, 18.0);
        let w = lines.iter().map(|l| measure_text(l, None, 18, 1.0).width).fold(0.0, f32::max);
        let x = VW / 2.0 - w / 2.0;
        let bh = lines.len() as f32 * 22.0 + 12.0;
        let y0 = VH - 78.0 - bh;
        ui::rrect(x - 16.0, y0, w + 32.0, bh, 12.0, Color::new(sh.r, sh.g, sh.b, 0.82 * a));
        ui::rrect_lines(x - 16.0, y0, w + 32.0, bh, 12.0, 1.0, Color::new(color.r, color.g, color.b, 0.5 * a));
        for (k, l) in lines.iter().enumerate() { draw_text(l, x, y0 + 20.0 + k as f32 * 22.0, 18.0, Color::new(color.r, color.g, color.b, a)); }
    }
    let hint = "Left/Right look around  ·  Up/Down choose  ·  Enter, a click or the letter key  ·  P = panic  ·  F11 = full screen  ·  Esc = launcher";
    let hw = measure_text(hint, None, 13, 1.0).width;
    ui::text(hint, VW / 2.0 - hw / 2.0, VH - 20.0, 13.0, dim);
}

pub fn draw(g: &Game, view: &RenderTarget, cam: &Camera2D) {
    let fam = family(g);
    let who: Vec<(String, Color, bool)> = fam.iter().map(|(n, c)| {
        let talking = g.title_say.as_ref().is_some_and(|(j, _, _)| j == n);
        (n.clone(), *c, talking)
    }).collect();
    let flash = if g.title_t % 23.0 < 0.15 && settings::FULL.flashing { 0.5 } else { 0.0 };
    let reb = reborn::on();
    if !reb { draw8(g, view, cam, &who, &fam, flash); return; }
    if reb { cutscene3d::reborn_title(view, cam, g.title_t, &who); } else { cutscene3d::title(view, cam, g.title_t, &who, flash); }
    let sh = ui::shade();
    let accent = ui::accent();
    let (ink, soft, warm) = (ui::ink(), ui::soft(), ui::warm());
    let al = |c: Color, k: f32| Color::new(c.r, c.g, c.b, c.a * k);
    let (x0, w0) = (-margin(), vw());
    // 7.0 layout: the room fills the screen; dark falls in from the top (for the logo) and up from the bottom (the dock).
    for k in 0..16 {
        let f = k as f32 / 16.0;
        draw_rectangle(x0, f * 170.0, w0, 170.0 / 16.0 + 1.0, Color::new(sh.r, sh.g, sh.b, 0.85 * (1.0 - f)));
        draw_rectangle(x0, VH - 300.0 + f * 300.0, w0, 300.0 / 16.0 + 1.0, Color::new(sh.r, sh.g, sh.b, 0.95 * f.powf(0.7)));
    }
    // The top bar: ON AIR, what's new, the version (and the updater).
    draw_rectangle(x0, 0.0, w0, 26.0, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_rectangle(x0, 26.0, w0, 1.0, al(ink, 0.12));
    let blink = if (g.title_t * 1.2).fract() < 0.7 || settings::FULL.reduce_motion { 1.0 } else { 0.25 };
    draw_rectangle(16.0, 9.0, 8.0, 8.0, al(accent, blink));
    draw_text("ON AIR", 30.0, 18.0, 14.0, accent);
    let news = if reb { "6.1: REBORN IN VR  /  Meta Quest, SteamVR, Quest Link  /  Settings > Game > VR" }
        else { "NEW IN 7.3  /  small fixes  /  the lights in the house were rewired  /  if they flicker, that's normal" };
    draw_text(news, 96.0, 18.0, 14.0, soft);
    let ver = match g.updater.get() {
        update::State::Checking => format!("v{}  ·  checking for updates…", update::version()),
        update::State::Downloading(v) => format!("v{}  ·  downloading {v}…", update::version()),
        update::State::Ready(v, _) => format!("v{}  ·  {v} ready: U", update::version()),
        update::State::Manual(v) => format!("v{}  ·  {v} is out (download it)", update::version()),
        update::State::Failed(_) => format!("v{}  ·  update failed (try later)", update::version()),
        _ => format!("v{}", update::version()),
    };
    draw_text(&ver, VW - measure_text(&ver, None, 14, 1.0).width - 16.0, 18.0, 14.0, soft);
    let title = if g.rules.title.is_empty() { "Hollow Hours" } else { &g.rules.title };
    let big = title.to_uppercase();
    // The logo, centered: red and green ghosts that drift apart now and then, a flicker like an old bulb.
    let flick = if (g.title_t * 7.0).sin() > 0.97 && !settings::FULL.reduce_motion { 0.75 } else { 1.0 };
    let drift = if (g.title_t % 9.0) < 0.35 { 4.0 } else { 1.2 };
    if reb {
        // REBORN: a clean silver logo with starlight around it, and the word under it, letter by letter.
        let tw = measure_text(&big, None, 56, 1.0).width;
        let lx = VW / 2.0 - (tw + 70.0) / 2.0;
        for k in 1..6 { draw_text(&big, lx, 84.0, 56.0, Color::new(0.6, 0.5, 1.0, 0.04 * k as f32)); }
        ui::text(&big, lx, 84.0, 56.0, Color::new(0.93, 0.94, 1.0, 1.0));
        ui::rrect(lx + tw + 12.0, 52.0, 58.0, 30.0, 15.0, warm);
        draw_text("6.1", lx + tw + 24.0, 74.0, 24.0, Color::new(0.03, 0.03, 0.1, 1.0));
        let word = "R E B O R N";
        let mut x = VW / 2.0 - measure_text(word, None, 30, 1.0).width / 2.0;
        for (i, ch) in word.chars().enumerate() {
            let s = ch.to_string();
            let a = ((g.title_t - i as f32 * 0.12) * 2.0).clamp(0.0, 1.0);
            let c = ui::mix(Color::new(0.55, 0.9, 1.0, a), Color::new(0.75, 0.55, 1.0, a), i as f32 / 10.0);
            draw_text(&s, x, 116.0, 30.0, c);
            x += measure_text(&s, None, 30, 1.0).width;
        }
        let tag = "The world ended at minute fourteen. This is what came back.";
        ui::text(tag, VW / 2.0 - measure_text(tag, None, 15, 1.0).width / 2.0, 138.0, 15.0, soft);
    } else {
        let tw = measure_text(&big, None, 72, 1.0).width;
        let badge = rewrite::badge(g.title_t);
        let bw = measure_text(badge, None, 24, 1.0).width + 22.0;
        let lx = VW / 2.0 - (tw + bw + 16.0) / 2.0;
        draw_text(&big, lx - drift, 98.0, 72.0, Color::new(1.0, 0.25, 0.25, 0.22));
        draw_text(&big, lx + drift, 98.0, 72.0, Color::new(0.25, 1.0, 0.45, 0.18));
        draw_text(&big, lx + 3.0, 101.0, 72.0, Color::new(0.0, 0.0, 0.0, 0.55));
        ui::text(&big, lx, 98.0, 72.0, Color::new(ink.r, ink.g, ink.b, flick));
        let bc = if badge != "7.0" { Color::new(0.2, 0.9, 0.3, 1.0) } else { warm };
        let bx = lx + tw + 16.0;
        draw_rectangle(bx, 58.0, bw, 34.0, al(bc, 0.12));
        ui::brackets(bx, 58.0, bw, 34.0, 9.0, 2.0, bc);
        draw_text(badge, bx + 11.0, 83.0, 24.0, bc);
        // A hairline with the tagline in a gap in the middle.
        let tag = rewrite::tagline();
        let tgw = measure_text(tag, None, 15, 1.0).width;
        let ly = 128.0;
        draw_rectangle(VW / 2.0 - tgw / 2.0 - 160.0, ly - 5.0, 140.0, 1.0, al(ink, 0.18));
        draw_rectangle(VW / 2.0 + tgw / 2.0 + 20.0, ly - 5.0, 140.0, 1.0, al(ink, 0.18));
        ui::text(tag, VW / 2.0 - tgw / 2.0, ly, 15.0, soft);
    }
    if !g.status.is_empty() {
        crate::narrator::note("status", &g.status);
        let sw = measure_text(&g.status, None, 16, 1.0).width;
        ui::text(&g.status, VW / 2.0 - sw / 2.0, 152.0, 16.0, Color::new(1.0, 0.75, 0.4, 1.0));
    }
    // What they're saying, as a caption over the dock.
    if let Some((name, line, t)) = &g.title_say {
        let color = fam.iter().find(|(n, _)| n == name).map(|(_, c)| *c).unwrap_or(WHITE);
        let a = (t * 3.0).min(1.0) * ((6.0 - t) * 2.0).clamp(0.0, 1.0);
        let lines = wrap(&format!("{name}: {line}"), 600.0, 19.0);
        let w = lines.iter().map(|l| measure_text(l, None, 19, 1.0).width).fold(0.0, f32::max);
        let x = VW / 2.0 - w / 2.0;
        let bh = lines.len() as f32 * 24.0 + 12.0;
        let y0 = TAB_Y - 18.0 - bh;
        let r = if reb { 12.0 } else { 3.0 };
        ui::rrect(x - 16.0, y0, w + 32.0, bh, r, Color::new(sh.r, sh.g, sh.b, 0.8 * a));
        ui::rrect_lines(x - 16.0, y0, w + 32.0, bh, r, 1.0, Color::new(color.r, color.g, color.b, 0.4 * a));
        if !reb { draw_rectangle(x - 16.0, y0, 3.0, bh, Color::new(color.r, color.g, color.b, a)); }
        for (k, l) in lines.iter().enumerate() {
            draw_text(l, x, y0 + 21.0 + k as f32 * 24.0, 19.0, Color::new(color.r, color.g, color.b, a));
        }
    }
    // The dock: section tabs, then the open section's cards.
    let m = menu(g);
    let sel = g.title_sel.min(m.len().saturating_sub(1));
    let secs = sections(&m);
    let open = m.get(sel).map(|e| group(e.0)).unwrap_or(0);
    let (tx0, _, _, _) = tab_rect(0, secs.len());
    let (lx_, _, lw, _) = tab_rect(secs.len() - 1, secs.len());
    draw_rectangle(tx0, TAB_Y + 30.0, lx_ + lw - tx0, 1.0, al(ink, 0.16));
    for (k, (gi, items)) in secs.iter().enumerate() {
        let (x, y, w, h) = tab_rect(k, secs.len());
        let on = *gi == open;
        let label = format!("{:02}  {}", k + 1, GROUPS[*gi]);
        let label = if measure_text(&label, None, 14, 1.0).width > w - 16.0 { format!("{:02}  {}", k + 1, GROUPS[*gi].split(' ').next().unwrap_or("")) } else { label };
        if on {
            draw_rectangle(x, y, w, h, al(warm, 0.14));
            draw_rectangle(x, y + h - 2.0, w, 3.0, warm);
        }
        draw_text(&label, x + 10.0, y + 20.0, 14.0, if on { warm } else { soft });
        let cnt = format!("{}", items.len());
        draw_text(&cnt, x + w - measure_text(&cnt, None, 13, 1.0).width - 10.0, y + 20.0, 13.0, ui::dim());
    }
    for (i, (k, name, what)) in m.iter().enumerate() {
        let Some((x, y, w, h)) = card_rect(&m, sel, i) else { continue };
        let on = i == sel;
        let pulse = if settings::FULL.reduce_motion { 1.0 } else { 0.85 + 0.15 * (g.title_t * 3.0).sin() };
        let y = if on { y - 6.0 } else { y };
        draw_rectangle(x + 3.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.4));
        if reb { ui::rrect(x, y, w, h, 10.0, Color::new(sh.r, sh.g, sh.b, 0.92)); } else { draw_rectangle(x, y, w, h, Color::new(sh.r, sh.g, sh.b, 0.92)); }
        if on {
            draw_rectangle(x, y, w, h, al(warm, 0.13 * pulse));
            draw_rectangle(x, y, w, 3.0, warm);
            ui::brackets(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 12.0, 2.0, warm);
        } else {
            draw_rectangle_lines(x, y, w, h, 1.0, al(ink, 0.12));
        }
        ui::keycap(&k.to_string(), x + 12.0, y + 30.0, 14.0);
        let big = *k == '4' || *k == '5' || *k == 'U' || *k == 'S';
        let shown = rewrite::title_name(*k, name, g.title_t);
        let mut size = 19.0;
        while size > 12.0 && measure_text(&shown, None, size as u16, 1.0).width > w - 24.0 { size -= 1.0; }
        let nc = if big { accent } else if on { ink } else { Color::new(ink.r, ink.g, ink.b, 0.8) };
        ui::text(&shown, x + 12.0, y + 56.0, size, nc);
        for (l, line) in wrap(what, w - 24.0, 13.0).iter().take(3).enumerate() {
            draw_text(line, x + 12.0, y + 76.0 + l as f32 * 14.0, 13.0, if on { soft } else { ui::dim() });
        }
        if on { crate::narrator::focus("title", &format!("{name}, key {k}. {what}")); }
    }
    // The footer: what this computer has, and the keys.
    let fsoft = if reb { Color::new(0.55, 0.56, 0.72, 1.0) } else { soft };
    draw_rectangle(x0, VH - 64.0, w0, 64.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(x0, VH - 64.0, w0, 1.0, al(ink, 0.1));
    let brains = if ai::claude_cli().is_some() { "real Claude: found".to_string() } else if !g.brains.ollama_models.is_empty() { format!("local AI: {}", g.brains.ollama_models.join(", ")) } else { "scripted lines (no Claude app or local AI found)".into() };
    let pad = pad::name().map(|n| format!("controller: {}", n.chars().take(24).collect::<String>())).unwrap_or_else(|| "controllers work too".into());
    let vest = if !g.vest.found { String::new() } else if g.vest.enabled { format!("   ·   vest ON {}% (V, [ ])", (g.vest.strength * 100.0) as i32) } else { "   ·   vest OFF (V)".into() };
    let l1 = format!("{brains}   ·   {pad}{vest}");
    draw_text(&l1, VW / 2.0 - measure_text(&l1, None, 15, 1.0).width / 2.0, VH - 40.0, 15.0, fsoft);
    let l2 = "Left/Right choose   ·   Up/Down section   ·   Enter, a click or the letter key   ·   P = panic   ·   F11 = full screen   ·   Esc = launcher";
    draw_text(l2, VW / 2.0 - measure_text(l2, None, 14, 1.0).width / 2.0, VH - 18.0, 14.0, fsoft);
}
