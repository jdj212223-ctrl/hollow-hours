//! iPhone Duo (6.0). Apple's foldable: a 7.6" inner screen (2670 x 1878 in landscape) and a 5.4" outer one
//! (2034 x 1398), both the same shape as the game's own canvas (960 x 660, about 1.45 : 1), so the game fills
//! either screen edge to edge. Folding or unfolding keeps the shape and changes the size, which is how the game
//! notices: the window shrinks (or grows) by more than a third while its shape stays the same.
//!
//! A hidden easter egg: fold it, on the title or while playing, and Ember notices.
//!
//! Only on phones and tablets (a desktop window resized by hand never counts). HOLLOW_FOLD_ANY=1 lets any window
//! count, for testing.

use super::*;
use std::cell::Cell;

thread_local! {
    /// The window's size last frame (pixels).
    static LAST: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    /// How many times it's been folded this launch, and seconds since the last line (no spamming).
    static FOLDS: Cell<u32> = const { Cell::new(0) };
    static QUIET: Cell<f32> = const { Cell::new(99.0) };
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Change { Folded, Unfolded }

/// Was going from size `a` to size `b` a fold or an unfold? Same shape (within 10%), the area changed by over 35%.
pub fn change(a: (f32, f32), b: (f32, f32)) -> Option<Change> {
    if a.0 < 1.0 || a.1 < 1.0 || b.0 < 1.0 || b.1 < 1.0 { return None; }
    let (ra, rb) = (a.0 / a.1, b.0 / b.1);
    if (ra / rb - 1.0).abs() > 0.10 { return None; }
    let k = (b.0 * b.1) / (a.0 * a.1);
    if k < 1.0 / 1.35 { Some(Change::Folded) } else if k > 1.35 { Some(Change::Unfolded) } else { None }
}

fn foldable_here() -> bool {
    cfg!(any(target_os = "ios", target_os = "android")) || std::env::var("HOLLOW_FOLD_ANY").is_ok()
}

/// Every frame (from the main loop).
pub fn watch(g: &mut Game, dt: f32) {
    QUIET.with(|q| q.set(q.get() + dt));
    let now = (screen_width(), screen_height());
    let before = LAST.with(|l| l.replace(now));
    if !foldable_here() || before == now { return; }
    let Some(c) = change(before, now) else { return };
    if QUIET.with(|q| q.get()) < 4.0 { return; }
    QUIET.with(|q| q.set(0.0));
    let line = match c {
        Change::Folded => {
            let n = FOLDS.with(|f| { f.set(f.get() + 1); f.get() });
            match n {
                1 => "Cool, you have the most expensive iPhone. Aka the iPhone Duo.",
                2 => "You folded it again. Showing off? ...It's okay. It IS a very nice phone.",
                3 => "Careful with the hinge. That's a lot of money in your hand.",
                _ => "Fold, unfold, fold. Kigo is writing a haiku about it.",
            }
        }
        Change::Unfolded => "Oh, the big screen. Now I can see all of you.",
    };
    speak(g, line);
}

/// Ember says it: on the title as a caption, in the game over her head (or on the radio if she isn't here).
fn speak(g: &mut Game, line: &str) {
    let (voices, vol) = settings::with(|s| (s.ai_voices, s.master * s.voices));
    if g.screen == Screen::Title {
        g.title_say = Some(("Ember".into(), line.into(), 0.0));
    } else if let Some(c) = g.chars.iter_mut().find(|c| c.name == "Ember" && !c.infected) {
        c.bubble = line.into();
        c.bubble_t = 6.0;
        g.log.push(format!("Ember: {line}"));
    } else {
        g.log.push(format!("Ember (radio): {line}"));
    }
    if voices { tts::speak("Ember", line, 0.0, vol); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_an_iphone_duo_is_noticed_and_nothing_else_is() {
        let (inner, outer) = ((2670.0, 1878.0), (2034.0, 1398.0));
        assert_eq!(change(inner, outer), Some(Change::Folded));
        assert_eq!(change(outer, inner), Some(Change::Unfolded));
        // Rotating, or a window going full screen with another shape: not a fold.
        assert_eq!(change((1878.0, 2670.0), inner), None);
        assert_eq!(change((960.0, 660.0), (1920.0, 1080.0)), None);
        // A small resize: not a fold.
        assert_eq!(change(inner, (2500.0, 1760.0)), None);
    }
}
