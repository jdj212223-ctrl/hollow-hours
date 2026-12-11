//! 8.1: the kind ones fight back. Now and then, in an offline Infection game, one of the family (never Clawd: Clawd
//! has other talents) POSSESSES one of the infected. Its own body goes still and empty while it's away; the infected
//! one's eyes turn the family member's colour, it stops hunting, and it walks home: map to map, door to door, to the
//! house. On the way in, the family member tips Clawd off ("at least we're gonna get those b-"). In the living room
//! the infection is driven out: that one is itself again, on your side. Then the family member wakes up.
//! One at a time, a few minutes apart. If it takes too long, the hold breaks and the infected one is just confused.

use super::*;
use std::cell::RefCell;

/// The living room, where it's driven out (tiles, the house = map 0).
const HOME: Vec2 = Vec2::new(6.5, 13.5);
const HOUSE: usize = 0;
const LIMIT: f32 = 240.0;

#[derive(Default)]
struct Hold {
    /// Who is inside whom: (family member, infected one), as indices into g.chars.
    pair: Option<(usize, usize)>,
    t: f32,
    told_clawd: bool,
    next: f32,
    saved: u32,
}

thread_local! { static H: RefCell<Hold> = RefCell::new(Hold { next: 150.0, ..Default::default() }); }
fn with<R>(f: impl FnOnce(&mut Hold) -> R) -> R { H.with(|h| f(&mut h.borrow_mut())) }

pub fn reset() {
    NAME.with(|n| *n.borrow_mut() = None);
    // HOLLOW_POSSESS=seconds: the first one comes that soon (for testing).
    let first = std::env::var("HOLLOW_POSSESS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| rand::gen_range(120.0, 200.0));
    with(|h| *h = Hold { next: first, ..Default::default() });
}

/// The colour an infected one's eyes take while one of the family is inside it.
pub fn eyes_of(g: &Game, k: usize) -> Option<Color> {
    with(|h| h.pair).filter(|p| p.1 == k).map(|(fam, _)| g.chars[fam].color)
}

/// Is this one being walked home by one of the family (by name)?
pub fn held(name: &str) -> bool { NAME.with(|n| n.borrow().as_deref() == Some(name)) }
thread_local! { static NAME: RefCell<Option<String>> = const { RefCell::new(None) }; }

thread_local! { static SAVED_AT: std::cell::Cell<f64> = const { std::cell::Cell::new(-100.0) }; }
/// Someone was saved in the last 3 seconds.
pub fn just_saved() -> bool { get_time() - SAVED_AT.with(|s| s.get()) < 3.0 }

/// The colour of the family member walking one home right now (for the Hue lights).
pub fn colour(g: &Game) -> Option<Color> { with(|h| h.pair).map(|(fam, _)| g.chars[fam].color) }

/// Is this family member away (its body empty)?
pub fn away(k: usize) -> bool { with(|h| h.pair.is_some_and(|p| p.0 == k)) }

/// The next map on the way home from `m`, and the door to take: (door tile centre on m, where you come out).
fn next_door(m: usize) -> Option<(Vec2, usize, Vec2)> {
    // Breadth-first over the doors, from the house outwards, to find which way is home from here.
    let n = maps_len();
    let mut dist = vec![usize::MAX; n];
    dist[HOUSE] = 0;
    let mut queue = std::collections::VecDeque::from([HOUSE]);
    while let Some(a) = queue.pop_front() {
        for b in 0..n {
            if dist[b] == usize::MAX && with_map(b, |d| d.doors.iter().any(|(_, to, _)| *to == a)) {
                dist[b] = dist[a] + 1;
                queue.push_back(b);
            }
        }
    }
    let (letter, to, at) = with_map(m, |d| d.doors.iter().filter(|(_, to, _)| *to < n && dist[*to] < dist[m]).min_by_key(|(_, to, _)| dist[*to]).cloned())?;
    let spot = with_map(m, |d| (0..MH).flat_map(|y| (0..MW).map(move |x| (x, y))).find(|(x, y)| d.rows[*y][*x] as char == letter))?;
    Some((vec2(spot.0 as f32 + 0.5, spot.1 as f32 + 0.5), to, at))
}

/// The next spot on a real path from `from` to `to` on map `m` (tiles; walls in between are walked around).
/// A few steps ahead along the path, so the walk is smooth. None if there's no way.
fn waypoint(m: usize, from: Vec2, to: Vec2) -> Option<Vec2> {
    let (w, h) = (MW as i32, MH as i32);
    let cell = |p: Vec2| ((p.x as i32).clamp(0, w - 1), (p.y as i32).clamp(0, h - 1));
    let (s, goal) = (cell(from), cell(to));
    if s == goal { return Some(to); }
    let idx = |c: (i32, i32)| (c.1 * w + c.0) as usize;
    let mut prev = vec![usize::MAX; (w * h) as usize];
    prev[idx(s)] = idx(s);
    let mut q = std::collections::VecDeque::from([s]);
    while let Some(c) = q.pop_front() {
        if c == goal { break; }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (c.0 + dx, c.1 + dy);
            if n.0 < 0 || n.1 < 0 || n.0 >= w || n.1 >= h || prev[idx(n)] != usize::MAX { continue; }
            let centre = vec2(n.0 as f32 + 0.5, n.1 as f32 + 0.5) * T;
            if n != goal && solid(m, centre.x, centre.y) { continue; }
            prev[idx(n)] = idx(c);
            q.push_back(n);
        }
    }
    if prev[idx(goal)] == usize::MAX { return None; }
    // Walk back from the goal to the step that's 2 tiles out from here.
    let mut path = vec![idx(goal)];
    while *path.last().unwrap() != idx(s) { let p = prev[*path.last().unwrap()]; path.push(p); }
    path.reverse();
    let step = path.get(2.min(path.len() - 1)).copied().unwrap_or(idx(goal));
    let (x, y) = ((step as i32) % w, (step as i32) / w);
    Some(if (x, y) == goal { to } else { vec2(x as f32 + 0.5, y as f32 + 0.5) })
}

fn say(g: &mut Game, who: usize, line: &str) {
    let c = &mut g.chars[who];
    c.bubble = line.into();
    c.bubble_t = 5.0;
    c.via = String::new();
    let name = c.name;
    g.log.push(format!("{name}: {line}"));
}

/// Every frame of an offline Infection game, after the infected have moved their minds.
pub fn update(g: &mut Game, dt: f32) {
    if !g.infection || g.net.is_some() || prologue::active() { return; }
    let pair = with(|h| h.pair);
    let Some((fam, inf)) = pair else {
        let next = with(|h| { h.next -= dt; h.next });
        if next > 0.0 { return; }
        with(|h| h.next = rand::gen_range(150.0, 260.0));
        // Someone of the family who's free, and an infected one that isn't chasing anybody right now.
        let fams: Vec<usize> = (0..g.chars.len()).filter(|&i| { let c = &g.chars[i]; c.claude && !c.infected && c.name != "Clawd" && c.stun <= 0.0 }).collect();
        let infs: Vec<usize> = (0..g.chars.len()).filter(|&i| { let c = &g.chars[i]; c.infected && !c.mimic && c.crazy <= 0.0 && c.stun <= 0.0 }).collect();
        if fams.is_empty() || infs.is_empty() { return; }
        let f = fams[rand::gen_range(0, fams.len())];
        // The infected one closest to them (another map counts as far).
        let i = *infs.iter().min_by_key(|&&i| {
            let (a, b) = (&g.chars[f], &g.chars[i]);
            if a.map == b.map { (a.pos.distance(b.pos) / T) as i32 } else { 1000 }
        }).unwrap();
        with(|h| { h.pair = Some((f, i)); h.t = 0.0; h.told_clawd = false; });
        NAME.with(|n| *n.borrow_mut() = Some(g.chars[i].name.to_string()));
        let (fname, iname) = (g.chars[f].name, g.chars[i].name);
        say(g, f, &format!("I'm going in. Cover my body."));
        g.log.push(format!("{fname} slips inside {iname}. {iname}'s eyes change colour."));
        g.chars[f].stun = 9999.0;
        let i_name = iname.to_string();
        say(g, i, &format!("...it's me. {fname}. I've got {i_name}. Bringing it home."));
        return;
    };
    let t = with(|h| { h.t += dt; h.t });
    // The family member's body stays empty and still while it's away.
    g.chars[fam].stun = g.chars[fam].stun.max(1.0);
    if !g.chars[inf].infected || t > LIMIT {
        // It broke free (or got cured some other way): the hold ends.
        if g.chars[inf].infected {
            let (fname, iname) = (g.chars[fam].name, g.chars[inf].name);
            g.log.push(format!("{iname} shakes {fname} out. It stands there, confused."));
            g.chars[inf].stun = 4.0;
        }
        release(g, fam);
        return;
    }
    // Walk it home: never hunting, never stopping.
    let c = &mut g.chars[inf];
    c.crazy = 0.0;
    c.stun = 0.0;
    if c.map != HOUSE {
        match next_door(c.map) {
            Some((door, to, at)) => {
                c.target = waypoint(c.map, c.pos / T, door).unwrap_or(door) * T;
                if c.pos.distance(door * T) < 1.1 * T {
                    c.map = to;
                    c.pos = at * T;
                    c.target = c.pos;
                }
            }
            None => { c.map = HOUSE; c.pos = vec2(1.5, 10.5) * T; }
        }
        return;
    }
    c.target = waypoint(HOUSE, c.pos / T, HOME).unwrap_or(HOME) * T;
    // In the house: tell Clawd.
    if !with(|h| h.told_clawd) {
        with(|h| h.told_clawd = true);
        let iname = g.chars[inf].name;
        say(g, fam, &format!("Clawd. {iname}'s coming in. Living room. Get ready."));
        if let Some(cl) = g.chars.iter().position(|c| c.name == "Clawd" && !c.infected) {
            g.chars[cl].map = HOUSE;
            g.chars[cl].target = (HOME + vec2(1.2, 0.8)) * T;
            say(g, cl, "ready.");
        }
        say(g, fam, "at least we're gonna get those b-");
        if let Some(cl) = g.chars.iter().position(|c| c.name == "Clawd" && !c.infected) { say(g, cl, "language."); }
    }
    // The living room: drive it out.
    if g.chars[inf].pos.distance(HOME * T) < 1.6 * T {
        let (fname, iname) = (g.chars[fam].name, g.chars[inf].name);
        {
            let c = &mut g.chars[inf];
            c.infected = false;
            c.kind = true;
            c.crazy = 0.0;
            c.stun = 2.0;
            c.infect = 0.0;
        }
        g.sfx.chord();
        g.log.push(format!("{iname} blinks. It's {iname} again. {fname} let go, and {iname} is on our side now."));
        say(g, inf, "...where am I? why does my head hurt?");
        with(|h| h.saved += 1);
        SAVED_AT.with(|s| s.set(get_time()));
        release(g, fam);
    }
}

/// Right before everyone moves: the one being walked home isn't chasing anyone, whatever else decided.
pub fn enforce(g: &mut Game) {
    let Some((_, inf)) = with(|h| h.pair) else { return };
    let c = &mut g.chars[inf];
    c.crazy = 0.0;
    c.sprint = 0.0;
    c.stun = 0.0;
    let goal = if c.map == HOUSE { Some(HOME) } else { next_door(c.map).map(|d| d.0) };
    if let Some(goal) = goal { c.target = waypoint(c.map, c.pos / T, goal).unwrap_or(goal) * T; }
}

fn release(g: &mut Game, fam: usize) {
    with(|h| { h.pair = None; h.next = rand::gen_range(150.0, 260.0); });
    NAME.with(|n| *n.borrow_mut() = None);
    let c = &mut g.chars[fam];
    c.stun = 0.0;
    let name = c.name;
    g.log.push(format!("{name} wakes up in its own body."));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_map_has_a_way_home() {
        reset_world();
        for m in 1..maps_len() {
            if let Some((door, to, _)) = next_door(m) {
                assert!(to < maps_len());
                assert!(with_map(m, |d| d.rows[door.y as usize][door.x as usize].is_ascii_uppercase()));
            }
        }
        assert!(next_door(4).is_some(), "the park has a door home");
        // Across the house, around the walls.
        assert!(waypoint(HOUSE, vec2(25.0, 13.5), HOME).is_some(), "there's a way to the living room");
    }
}
