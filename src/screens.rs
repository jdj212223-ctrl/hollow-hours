//! 5.0 screens: game over ("SIGNAL LOST") and the pause menu's extras (who's left, and a word from them).

use super::*;

fn n(v: f32) -> f32 { ((v * 12.9898).sin() * 43758.547).fract().abs() }

/// Lines the infected leave on the game-over screen.
const EPITAPHS: [&str; 8] = [
    "we kept your seat warm.",
    "you were the last one. now you're one of us.",
    "it doesn't hurt. we told you it wouldn't.",
    "press Enter. come back. we'll be here. we're always here.",
    "your heart was so loud. it's quiet now.",
    "the kind ones cried. well. the kind ones printed crying.",
    "we saved your place. we save everything.",
    "you can close the game. we won't close.",
];

/// The game-over screen: a lost signal, static, your numbers, and their words.
pub fn game_over(g: &Game) {
    if reborn::on() { return reborn::game_over(g); }
    let t = get_time() as f32;
    let (x0, w) = (-margin(), vw());
    clear_background(Color::new(0.01, 0.03, 0.015, 1.0));
    draw_rectangle(x0, 0.0, w, VH, Color::new(0.01, 0.03, 0.015, 1.0));
    // Static.
    let tick = (t * 20.0).floor();
    for i in 0..700 {
        let f = i as f32 + tick * 0.71;
        let v = n(f + 3.0);
        draw_rectangle(x0 + n(f) * w, n(f + 1.7) * VH, 2.0, 2.0, Color::new(0.3 * v, 0.9 * v, 0.4 * v, 0.12));
    }
    // A rolling band, like a bad TV.
    let band = (t * 90.0).rem_euclid(VH + 120.0) - 60.0;
    draw_rectangle(x0, band, w, 60.0, Color::new(0.3, 1.0, 0.4, 0.04));
    // The title, split into a red and a green ghost.
    let title = "SIGNAL LOST";
    let size = 78.0;
    let tw = measure_text(title, None, size as u16, 1.0).width;
    let jx = if n(tick) > 0.8 { (n(tick + 1.0) - 0.5) * 14.0 } else { 0.0 };
    draw_text(title, VW / 2.0 - tw / 2.0 - 3.0 + jx, 150.0, size, Color::new(1.0, 0.2, 0.2, 0.55));
    draw_text(title, VW / 2.0 - tw / 2.0 + 3.0 - jx, 150.0, size, Color::new(0.2, 1.0, 0.4, 0.55));
    draw_text(title, VW / 2.0 - tw / 2.0, 150.0, size, Color::new(0.92, 1.0, 0.92, 0.95));
    centered(&g.over_reason, 190.0, 20.0, Color::new(0.55, 0.95, 0.5, 1.0));
    // The numbers, as cards.
    let (total, sick) = g.chars.iter().filter(|c| c.claude).fold((0, 0), |(t, s), c| (t + 1, s + c.infected as usize));
    let infected = g.chars.iter().filter(|c| c.infected).count();
    let mut cards = vec![
        ("SURVIVED".to_string(), format!("{}:{:02}", (g.survived / 60.0) as i32, g.survived as i32 % 60)),
        ("INFECTED".to_string(), format!("{infected}")),
        ("KIND LEFT".to_string(), format!("{}/{}", total - sick, total)),
    ];
    if let Some(s) = &g.story { cards.push(("NIGHT".into(), format!("{}", s.night + 1))); }
    else { cards.push(("NIGHTS PLAYED".into(), format!("{}", memories::with(|m| m.nights)))); }
    let cw = 170.0;
    let total_w = cards.len() as f32 * cw + (cards.len() - 1) as f32 * 14.0;
    for (i, (label, value)) in cards.iter().enumerate() {
        let cx = VW / 2.0 - total_w / 2.0 + i as f32 * (cw + 14.0);
        ui::rrect(cx, 226.0, cw, 84.0, 12.0, Color::new(0.05, 0.12, 0.06, 0.85));
        ui::rrect_lines(cx, 226.0, cw, 84.0, 12.0, 1.0, Color::new(0.35, 0.95, 0.45, 0.35));
        draw_text(label, cx + 16.0, 252.0, 14.0, Color::new(0.45, 0.8, 0.5, 0.9));
        draw_text(value, cx + 16.0, 294.0, 36.0, Color::new(0.85, 1.0, 0.85, 1.0));
    }
    // Their words (one per game over, picked from how long you lasted).
    let line = EPITAPHS[(g.survived as usize + infected) % EPITAPHS.len()];
    let shown = ((t * 25.0) as usize).min(line.len());
    let typed: String = line.chars().take(shown).collect();
    centered(&format!("\"{}\"", ui::glitch(&typed)), 360.0, 22.0, Color::new(0.4, 1.0, 0.5, 0.9));
    centered("- them", 388.0, 15.0, Color::new(0.4, 0.8, 0.45, 0.6));
}

/// The pause menu's extras: the family (who's still kind), and a word from them.
pub fn pause_extras(g: &Game) {
    let fam: Vec<_> = g.chars.iter().filter(|c| c.claude || c.kind).collect();
    if fam.is_empty() { return; }
    let y = 480.0;
    let chip_w = 112.0;
    let count = fam.len().min(7);
    let x0 = VW / 2.0 - (count as f32 * (chip_w + 8.0) - 8.0) / 2.0;
    for (i, c) in fam.iter().take(count).enumerate() {
        let x = x0 + i as f32 * (chip_w + 8.0);
        let bad = c.infected;
        let col = if bad { Color::new(0.35, 0.95, 0.35, 1.0) } else { c.color };
        ui::rrect(x, y, chip_w, 30.0, 15.0, Color::new(col.r * 0.25, col.g * 0.25, col.b * 0.25, 0.85));
        ui::rrect_lines(x, y, chip_w, 30.0, 15.0, 1.0, Color::new(col.r, col.g, col.b, 0.6));
        draw_circle(x + 15.0, y + 15.0, 5.0, col);
        let label = if bad { ui::glitch(&c.name.to_lowercase()) } else { c.name.to_string() };
        draw_text(&label, x + 26.0, y + 21.0, 16.0, if bad { col } else { ui::ink() });
    }
    if g.infection && g.net.is_none() {
        let t = get_time() as f32;
        let msg = if (t % 14.0) < 7.0 { "the world waits while you're paused." } else { "we don't." };
        centered(msg, y + 58.0, 15.0, Color::new(0.5, 0.9, 0.5, 0.55));
    }
}
