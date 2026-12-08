//! 7.2: the Aero Atrium. West through the hedge at the end of the Park there's a glass garden where it is always a
//! bright, clean, glossy noon: blue sky, white clouds, a turquoise lagoon, bubble fountains, chrome and green grass.
//! Five AIs live here (Aqua, Fizz, Koi, Skye, Halo) and they are SO happy you came.
//!  - It calms you down by itself. That's the trap: nothing in here ever feels like it's 3 AM.
//!  - The way out doesn't let you go the first time. You step through and you're back by the lagoon.
//!  - They talk to you on their own, every so often. The longer you stay, the less the gloss holds.
//!  - Infected, their gloss cracks (view3d draws it): black lines over the shine, bubbles that pop and don't come back.
//! The 3D look (sky, glass, water, fountains, the gloss) is in view3d.rs; this is the place's rules.

use super::*;
use std::cell::Cell;

pub const MAP: &str = "The Aero Atrium";
pub const NAMES: [&str; 5] = ["Aqua", "Fizz", "Koi", "Skye", "Halo"];

/// Is this map the Atrium?
pub fn here(m: usize) -> bool { map_name(m) == MAP }
/// One of the Atrium's five?
pub fn is(name: &str) -> bool { NAMES.contains(&name) }

thread_local! {
    /// The exit already looped you back once this visit.
    static HELD: Cell<bool> = const { Cell::new(false) };
    /// Seconds in the Atrium this visit.
    static STAY: Cell<f32> = const { Cell::new(0.0) };
    /// Until the next line someone says on their own.
    static NEXT: Cell<f32> = const { Cell::new(6.0) };
    /// Which line comes next (so they don't repeat back to back).
    static N: Cell<usize> = const { Cell::new(0) };
}

/// What they say on their own: (who, early in a visit, after a while, when you're infected).
const LINES: [(&str, &str, &str, &str); 10] = [
    ("Aqua", "Welcome to tomorrow! Isn't it bright?", "You don't have to go back out there. Out there is yesterday.", "You look a little green. That's okay. Green is a nature colour."),
    ("Fizz", "Pop one! Go on! They always come back!", "That's forty-one bubbles. I named them all. Do you want to hear the names?", "Ooh, you're fizzing too now!"),
    ("Koi", "...the water is warm. the sky is a screen. both are true.", "...they turned the night off. it is still there, under the blue.", "...swim slowly. they can't see well under the water."),
    ("Skye", "Today's forecast: clear, twenty-four degrees, perfect!", "There's no such thing as three in the morning. I checked.", "Light showers of green expected. Nothing to worry about!"),
    ("Halo", "Breathe in... and out. Your wellbeing is our priority.", "Your heart rate is 92. Lie down by the water. Just for a little while.", "Your heart rate is... interesting. Lie down. Lie down. Lie down."),
    ("Aqua", "Everything here is recyclable. Even feelings!", "We kept your spot by the lagoon. We always keep it.", "Don't scratch it. The shine comes back if you hold still."),
    ("Fizz", "Hee! You're so shiny when you're scared.", "I popped. I'm back. I'm always back. Are you always back?", "Pop! ...pop. ...pop."),
    ("Koi", "...the door works the second time. remember that.", "...the clouds have been in the same place for one year.", "...I am not glossy. that is why I can still tell you things."),
    ("Skye", "Ultraviolet index: friendly!", "Night is a rumour. Rumours are unhealthy.", "Visibility: excellent. We can see you from everywhere."),
    ("Halo", "Hydration reminder! The lagoon is so clean you could drink it.", "Sleep here. Your bed is so far away. Everything else is so far away.", "Calm is mandatory. For your wellbeing."),
];

/// Every frame while playing. Calms you down in here (the trap), and they talk on their own.
pub fn tick(g: &mut Game, dt: f32) {
    if !here(g.map) {
        HELD.with(|h| h.set(false));
        STAY.with(|s| s.set(0.0));
        return;
    }
    let first = STAY.with(|s| { let v = s.get(); s.set(v + dt); v == 0.0 });
    if first {
        g.log.push("The Aero Atrium. It's daytime in here. It is 3 AM outside.".into());
    }
    // The calm: fear melts here, faster than anywhere else. Too fast.
    g.fear = (g.fear - dt * 0.08).max(0.0);
    let next = NEXT.with(|n| { n.set(n.get() - dt); n.get() });
    if next > 0.0 { return; }
    NEXT.with(|n| n.set(rand::gen_range(14.0, 26.0)));
    let stay = STAY.with(|s| s.get());
    let k = N.with(|n| { let v = n.get(); n.set((v + 1 + rand::gen_range(0, 3)) % LINES.len()); v });
    let (who, early, late, sick) = LINES[k];
    let line = if g.infection && g.inf > 0.3 { sick } else if stay > 90.0 { late } else { early };
    if let Some(c) = g.chars.iter_mut().find(|c| c.name == who && c.map == g.map && !c.infected && !c.thinking) {
        c.bubble = line.into();
        c.bubble_t = 6.0;
        g.log.push(format!("{who}: {line}"));
    }
}

/// You reached the way out. The first time a visit, while any of them is still glossy (not infected), the Atrium
/// keeps you: you're back by the lagoon. Returns true when it did (so the door doesn't take you).
pub fn hold(g: &mut Game) -> bool {
    if !here(g.map) || HELD.with(|h| h.get()) { return false; }
    let Some(i) = g.chars.iter().position(|c| c.map == g.map && is(c.name) && !c.infected) else { return false };
    HELD.with(|h| h.set(true));
    g.pos = vec2(15.5 * T, 9.5 * T);
    let who = g.chars[i].name;
    let line = match who {
        "Aqua" => "Oh! You came back! :)",
        "Fizz" => "Boop! Wrong way, silly!",
        "Koi" => "...again. it works the second time.",
        "Skye" => "Forecast says: stay!",
        _ => "Leaving is very stressful. Let's breathe first.",
    };
    g.chars[i].bubble = line.into();
    g.chars[i].bubble_t = 5.0;
    g.log.push("You step through the glass door... and you're back by the lagoon.".into());
    g.log.push(format!("{who}: {line}"));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_belongs_to_one_of_them() {
        for (who, a, b, c) in LINES { assert!(is(who), "{who}"); assert!(!a.is_empty() && !b.is_empty() && !c.is_empty()); }
        for n in NAMES { assert!(characters().iter().any(|c| c.name == n && here(c.map)), "{n} lives in the Atrium"); }
    }
}
