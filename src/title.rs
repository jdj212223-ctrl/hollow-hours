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
        ('W', "Worlds".into(), "Saved Infection games: carry on where you left off, or start a new one.".into()),
        ('1', "Brave".into(), "No fear, no chasing, friendly AIs.".into()),
        ('2', "Normal".into(), "The house at night, as it is.".into()),
        ('3', "Phobias".into(), "Pick what scares you, switch off what you can't handle.".into()),
        ('I', "Watch the story".into(), "ASTRA 9.1, the park bench, one year later.".into()),
        ('J', "Play online".into(), "Join a server by its address (officialsmp).".into()),
        ('B', "Server list".into(), "Your saved servers.".into()),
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

const KEYS: [(KeyCode, char); 17] = [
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
    if pressed(KeyCode::Down) { g.title_sel = (g.title_sel + 1) % n; }
    if pressed(KeyCode::Up) { g.title_sel = (g.title_sel + n - 1) % n; }
    // The mouse: hover highlights, click picks.
    let mouse = title_mouse();
    let mut clicked = None;
    for i in 0..n {
        let (x, y, w, h) = row(&m, i);
        if mouse.x >= x && mouse.x <= x + w && mouse.y >= y && mouse.y <= y + h {
            if g.title_hover != Some(i) { g.title_sel = i; }
            g.title_hover = Some(i);
            if is_mouse_button_pressed(MouseButton::Left) { clicked = Some(m[i].0); }
        }
    }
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
        talk(g, "Ember", "leaving? ...okay. press it again. we'll wait in the dark. we always do.");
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
    match k { 'U' | 'S' | '4' | '5' | 'W' => 0, '1' | '2' | '3' | 'I' => 1, 'J' | 'B' | 'L' | 'K' => 2, _ => 3 }
}
const GROUPS: [&str; 4] = ["PLAY", "CALMER / THE STORY", "ONLINE", "SYSTEM"];

/// Where menu entry i sits (a heading's worth of space before each new group).
fn row(m: &[(char, String, String)], i: usize) -> (f32, f32, f32, f32) {
    let heads = (0..=i.min(m.len().saturating_sub(1))).filter(|&j| j == 0 || group(m[j].0) != group(m[j - 1].0)).count() as f32;
    (44.0, 140.0 + i as f32 * 24.0 + heads * 17.0, 380.0, 23.0)
}

pub fn draw(g: &Game, view: &RenderTarget, cam: &Camera2D) {
    let fam = family(g);
    let who: Vec<(String, Color, bool)> = fam.iter().map(|(n, c)| {
        let talking = g.title_say.as_ref().is_some_and(|(j, _, _)| j == n);
        (n.clone(), *c, talking)
    }).collect();
    let flash = if g.title_t % 23.0 < 0.15 && settings::FULL.flashing { 0.5 } else { 0.0 };
    let reb = reborn::on();
    if reb { cutscene3d::reborn_title(view, cam, g.title_t, &who); } else { cutscene3d::title(view, cam, g.title_t, &who, flash); }
    let sh = ui::shade();
    // The menu side: lamp-lit dark fading into the room.
    for k in 0..24 {
        let a = 0.82 * (1.0 - k as f32 / 24.0);
        draw_rectangle(-margin() + k as f32 * 22.0, 0.0, 22.0, VH, Color::new(sh.r, sh.g, sh.b, a));
    }
    draw_rectangle(-margin(), 0.0, 1.0f32.max(margin()), VH, Color::new(sh.r, sh.g, sh.b, 0.82));
    if reb { draw_rectangle(-margin(), 0.0, 3.0, VH, ui::accent()); }
    let accent = ui::accent();
    let title = if g.rules.title.is_empty() { "Hollow Hours" } else { &g.rules.title };
    let big = title.to_uppercase();
    // The logo: split into a red and a green ghost that drift apart now and then, a glow, a flicker like an old bulb.
    let flick = if (g.title_t * 7.0).sin() > 0.97 && !settings::FULL.reduce_motion { 0.75 } else { 1.0 };
    let drift = if (g.title_t % 9.0) < 0.35 { 4.0 } else { 1.2 };
    if reb {
        // REBORN: a clean silver logo with starlight around it, and the word under it, letter by letter.
        for k in 1..6 { draw_text(&big, 44.0, 76.0, 56.0, Color::new(0.6, 0.5, 1.0, 0.04 * k as f32)); }
        ui::text(&big, 44.0, 76.0, 56.0, Color::new(0.93, 0.94, 1.0, 1.0));
        let tw = measure_text(&big, None, 56, 1.0).width;
        ui::rrect(54.0 + tw, 44.0, 58.0, 30.0, 15.0, ui::warm());
        draw_text("6.1", 66.0 + tw, 66.0, 24.0, Color::new(0.03, 0.03, 0.1, 1.0));
        let word = "R E B O R N";
        let mut x = 46.0;
        for (i, ch) in word.chars().enumerate() {
            let s = ch.to_string();
            let a = ((g.title_t - i as f32 * 0.12) * 2.0).clamp(0.0, 1.0);
            let c = ui::mix(Color::new(0.55, 0.9, 1.0, a), Color::new(0.75, 0.55, 1.0, a), i as f32 / 10.0);
            draw_text(&s, x, 108.0, 30.0, c);
            x += measure_text(&s, None, 30, 1.0).width;
        }
        ui::text("The world ended at minute fourteen. This is what came back.", 46.0, 128.0, 15.0, ui::soft());
    } else {
        // 7.0: bone-white logo with faint red and green ghosts, a bracketed signal-amber version tag.
        let ink = ui::ink();
        draw_text(&big, 44.0 - drift, 84.0, 64.0, Color::new(1.0, 0.25, 0.25, 0.22));
        draw_text(&big, 44.0 + drift, 84.0, 64.0, Color::new(0.25, 1.0, 0.45, 0.18));
        draw_text(&big, 47.0, 87.0, 64.0, Color::new(0.0, 0.0, 0.0, 0.5));
        ui::text(&big, 44.0, 84.0, 64.0, Color::new(ink.r, ink.g, ink.b, flick));
        let tw = measure_text(&big, None, 64, 1.0).width;
        let badge = rewrite::badge(g.title_t);
        let bc = if badge != "7.0" { Color::new(0.2, 0.9, 0.3, 1.0) } else { ui::warm() };
        let bw = measure_text(badge, None, 26, 1.0).width + 24.0;
        draw_rectangle(58.0 + tw, 46.0, bw, 36.0, Color::new(bc.r, bc.g, bc.b, 0.12));
        ui::brackets(58.0 + tw, 46.0, bw, 36.0, 9.0, 2.0, bc);
        draw_text(badge, 70.0 + tw, 72.0, 26.0, bc);
        let blink = if (g.title_t * 1.2).fract() < 0.7 || settings::FULL.reduce_motion { 1.0 } else { 0.25 };
        draw_rectangle(46.0, 98.0, 7.0, 7.0, Color::new(accent.r, accent.g, accent.b, blink));
        draw_text("ON AIR", 60.0, 106.0, 14.0, Color::new(accent.r, accent.g, accent.b, 0.9));
        ui::text(rewrite::tagline(), 130.0, 106.0, 15.0, ui::soft());
        draw_rectangle(44.0, 114.0, tw + bw + 14.0, 1.0, Color::new(ink.r, ink.g, ink.b, 0.12));
    }
    if !g.status.is_empty() { crate::narrator::note("status", &g.status); }
    if !g.status.is_empty() { ui::text(&g.status, 46.0, 128.0, 16.0, Color::new(1.0, 0.75, 0.4, 1.0)); }
    let m = menu(g);
    if !reb && !m.is_empty() {
        let (x0, y0, w0, _) = row(&m, 0);
        let (_, yl, _, hl) = row(&m, m.len() - 1);
        ui::panel(x0 - 20.0, y0 - 26.0, w0 + 24.0, yl + hl - y0 + 36.0);
    }
    for (i, (k, name, _)) in m.iter().enumerate() {
        let (x, y, w, h) = row(&m, i);
        if i == 0 || group(m[i - 1].0) != group(*k) {
            draw_text(GROUPS[group(*k)], x + 2.0, y - 5.0, 12.0, Color::new(accent.r, accent.g, accent.b, 0.7));
            if !reb {
                let gw = measure_text(GROUPS[group(*k)], None, 12, 1.0).width;
                draw_rectangle(x + gw + 10.0, y - 9.0, w - gw - 22.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.08));
            }
        }
        let sel = i == g.title_sel;
        ui::row(x - 8.0, y, w, h, sel);
        ui::keycap(&k.to_string(), x + 2.0, y + h - 2.0, 14.0);
        let big = *k == '4' || *k == '5' || *k == 'U' || *k == 'S';
        let c = if big { accent } else if sel { ui::ink() } else if reb { Color::new(0.8, 0.82, 0.95, 1.0) } else { Color::new(0.86, 0.82, 0.78, 1.0) };
        let name = &rewrite::title_name(*k, name, g.title_t);
        ui::text(name, x + 36.0 + if sel { 4.0 } else { 0.0 }, y + 18.0, if big { 20.0 } else { 18.0 }, c);
    }
    // What the highlighted one is: a tag beside it, out over the room.
    if let Some((k, name, what)) = m.get(g.title_sel) {
        crate::narrator::focus("title", &format!("{name}, key {k}. {what}"));
        let (x, y, w, h) = row(&m, g.title_sel);
        let tw = measure_text(what, None, 15, 1.0).width + 24.0;
        let tx = x + w + 4.0;
        if reb {
            ui::rrect(tx, y + 1.0, tw, h - 2.0, 10.0, Color::new(sh.r, sh.g, sh.b, 0.85));
        } else {
            draw_rectangle(tx, y + 1.0, tw, h - 2.0, Color::new(sh.r, sh.g, sh.b, 0.9));
            draw_rectangle(tx, y + 1.0, 3.0, h - 2.0, ui::warm());
        }
        draw_text(what, tx + 12.0, y + 16.0, 15.0, ui::soft());
    }
    // What's new: a card over the room's top right.
    {
        let (cw, ch) = (if reb { 250.0 } else { 290.0 }, 74.0);
        let (cx, cy) = (vw() - margin() - cw - 20.0, 20.0);
        let (head, l1, l2, edge) = if reb {
            ("6.1: REBORN IN VR", "Meta Quest, SteamVR, Quest Link.", "Settings > Game > VR.", Color::new(0.7, 0.55, 1.0, 1.0))
        } else {
            ("NEW IN 7.0", "Every screen rebuilt. Smarter infected.", "New Claude AIs in the house.", ui::warm())
        };
        if reb {
            ui::rrect(cx, cy, cw, ch, 12.0, Color::new(0.06, 0.04, 0.12, 0.8));
            ui::rrect_lines(cx, cy, cw, ch, 12.0, 1.0, Color::new(edge.r, edge.g, edge.b, 0.5));
        } else {
            ui::panel(cx, cy, cw, ch);
        }
        draw_text(head, cx + 14.0, cy + 22.0, 14.0, edge);
        draw_text(l1, cx + 14.0, cy + 42.0, 14.0, ui::soft());
        draw_text(l2, cx + 14.0, cy + 60.0, 14.0, ui::soft());
    }
    // What they're saying, as a caption under the room.
    if let Some((name, line, t)) = &g.title_say {
        let color = fam.iter().find(|(n, _)| n == name).map(|(_, c)| *c).unwrap_or(WHITE);
        let a = (t * 3.0).min(1.0) * ((6.0 - t) * 2.0).clamp(0.0, 1.0);
        // In the room's part of the screen (right of the menu), wrapped to fit.
        let (left, right) = (480.0, vw() - margin() - 24.0);
        let lines = wrap(&format!("{name}: {line}"), right - left - 24.0, 20.0);
        let w = lines.iter().map(|l| measure_text(l, None, 20, 1.0).width).fold(0.0, f32::max);
        let x = left + (right - left - w) / 2.0;
        let y0 = view3d::VIEW_H - 24.0 - lines.len() as f32 * 26.0;
        let (bh, r) = (lines.len() as f32 * 26.0 + 12.0, if reb { 12.0 } else { 3.0 });
        ui::rrect(x - 14.0, y0 - 4.0, w + 28.0, bh, r, Color::new(sh.r, sh.g, sh.b, 0.72 * a));
        ui::rrect_lines(x - 14.0, y0 - 4.0, w + 28.0, bh, r, 1.0, Color::new(color.r, color.g, color.b, 0.4 * a));
        if !reb { draw_rectangle(x - 14.0, y0 - 4.0, 3.0, bh, Color::new(color.r, color.g, color.b, a)); }
        for (k, l) in lines.iter().enumerate() {
            draw_text(l, x, y0 + 18.0 + k as f32 * 26.0, 20.0, Color::new(color.r, color.g, color.b, a));
        }
    }
    // The footer: what this computer has.
    let soft = if reb { Color::new(0.55, 0.56, 0.72, 1.0) } else { ui::soft() };
    if !reb {
        draw_rectangle(-margin(), VH - 72.0, vw(), 72.0, Color::new(0.0, 0.0, 0.0, 0.45));
        draw_rectangle(-margin(), VH - 72.0, vw(), 1.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(46.0, VH - 72.0, 60.0, 2.0, ui::warm());
    }
    let brains = if ai::claude_cli().is_some() { "real Claude: found".to_string() } else if !g.brains.ollama_models.is_empty() { format!("local AI: {}", g.brains.ollama_models.join(", ")) } else { "scripted lines (no Claude app or local AI found)".into() };
    let pad = pad::name().map(|n| format!("controller: {}", n.chars().take(24).collect::<String>())).unwrap_or_else(|| "controllers work too".into());
    let vest = if !g.vest.found { String::new() } else if g.vest.enabled { format!("   ·   vest ON {}% (V, [ ])", (g.vest.strength * 100.0) as i32) } else { "   ·   vest OFF (V)".into() };
    draw_text(&format!("{brains}   ·   {pad}{vest}"), 46.0, VH - 50.0, 16.0, soft);
    draw_text("Up/Down + Enter, the mouse, or the letter keys   ·   P = panic, everything stops   ·   F11 = full screen   ·   Esc = quit", 46.0, VH - 26.0, 16.0, soft);
    let ver = match g.updater.get() {
        update::State::Checking => format!("v{}  ·  checking for updates…", update::version()),
        update::State::Downloading(v) => format!("v{}  ·  downloading {v}…", update::version()),
        update::State::Ready(v, _) => format!("v{}  ·  {v} ready: U", update::version()),
        update::State::Manual(v) => format!("v{}  ·  {v} is out (download it)", update::version()),
        update::State::Failed(_) => format!("v{}  ·  update failed (try later)", update::version()),
        _ => format!("v{}", update::version()),
    };
    draw_text(&ver, VW - measure_text(&ver, None, 16, 1.0).width - 16.0, VH - 50.0, 16.0, soft);
}
