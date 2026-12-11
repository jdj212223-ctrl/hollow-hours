//! hh-sdk: the Hollow Hours SDK. Make mods (and your own version of the game) from a terminal or any IDE.
//!
//!   hh-sdk new <name> [--map | --script]   a new mod folder, ready for IntelliJ IDEA, Visual Studio, VS Code
//!   hh-sdk check [folder]                  checks a mod exactly the way the game will (errors and warnings)
//!   hh-sdk pack [folder]                   makes <name>.hh, ready to upload on the website or share
//!   hh-sdk play [folder]                   installs it into your game's local mods and starts the game
//!   hh-sdk fork                            how to make your own version of the whole game
//!   hh-sdk ide [folder]                    (re)writes the IDE files: .vscode/, .idea/, the schemas' links
//!
//! Every file it writes is plain JSON / Python / XML you can read and change.

#[path = "../platform.rs"]
mod platform;

use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SCHEMA_BASE: &str = "https://raw.githubusercontent.com/jdj212223-ctrl/hollow-hours/main/sdk/schema";
const MAP_W: usize = 30;
const MAP_H: usize = 18;
const TILES: &str = "#.,~bLd";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let folder = |i: usize| PathBuf::from(args.get(i).filter(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| ".".into()));
    let r = match cmd {
        "new" => match args.get(1).filter(|a| !a.starts_with("--")) {
            Some(name) => new_mod(name, if args.iter().any(|a| a == "--map") { "map" } else if args.iter().any(|a| a == "--script") { "script" } else { "rules" }),
            None => Err("hh-sdk new <name> [--map | --script]".into()),
        },
        "check" => check(&folder(1)).map(|(e, w)| report(e, w)),
        "pack" => pack(&folder(1)),
        "play" => play(&folder(1)),
        "fork" => { print!("{}", FORK); Ok(()) }
        "ide" => ide_files(&folder(1)).map(|_| println!("IDE files written: .vscode/ and .idea/ (IntelliJ IDEA), and $schema links (Visual Studio).")),
        "--version" | "version" => { println!("hh-sdk {}", env!("CARGO_PKG_VERSION")); Ok(()) }
        _ => { print!("{}", HELP); Ok(()) }
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("hh-sdk: {e}"); ExitCode::FAILURE }
    }
}

const HELP: &str = "hh-sdk: the Hollow Hours SDK

  hh-sdk new <name> [--map | --script]   a new mod folder (rules by default; --map adds a map to paint, --script a Python script)
  hh-sdk check [folder]                  check it exactly the way the game will
  hh-sdk pack [folder]                   make <name>.hh (upload it on the website, or share it)
  hh-sdk play [folder]                   install it into your game's local mods and start the game
  hh-sdk ide [folder]                    write the IDE files (.vscode/, .idea/) again
  hh-sdk fork                            how to make your own version of the whole game

Open a mod folder in IntelliJ IDEA, Visual Studio or VS Code: autocomplete and checking come with it.
";

const FORK: &str = "Your own version of Hollow Hours

  1. Fork https://github.com/jdj212223-ctrl/hollow-hours on GitHub (it's MIT licensed).
  2. Change anything: the game is Rust (src/), built with `cargo run --release`.
  3. Push to your fork's main branch: its GitHub Actions build every platform and publish a release by
     themselves (public repositories build for free).
  4. Players of your version: in the game, Settings > Updates > Update source, put your-name/your-fork.
     Their game then updates from your releases instead of the official ones.

  Keep the release file names the same (Hollow-Hours-macOS.zip, Hollow-Hours-Windows.zip, ...): the updater looks for them.
";

// ---------------- new ----------------

fn new_mod(name: &str, kind: &str) -> Result<(), String> {
    let slug: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    if slug.is_empty() { return Err("give the mod a name made of letters and digits".into()); }
    let dir = PathBuf::from(&slug);
    if dir.exists() { return Err(format!("{} already exists", dir.display())); }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let hh = json!({"$schema": format!("{SCHEMA_BASE}/hh.schema.json"), "name": name, "version": "1.0",
        "description": "What my mod does, in a sentence.", "author": ""});
    let mut content = json!({
        "$schema": format!("{SCHEMA_BASE}/content.schema.json"),
        "intro": format!("{name} is on. Good luck tonight."),
        "rules": { "infected_speed": 2.6, "food_minutes": 6 },
        "characters": [ { "name": "Moth", "color": "#c8b27a", "personality": "drawn to every light, apologises constantly", "infected": true, "map": 0, "x": 20, "y": 12 } ]
    });
    if kind == "map" {
        let mut rows = vec!["#".repeat(MAP_W)];
        for y in 1..MAP_H - 1 {
            let mut r: Vec<char> = std::iter::once('#').chain(std::iter::repeat('.').take(MAP_W - 2)).chain(std::iter::once('#')).collect();
            if y == 4 { r[4] = 'b'; r[5] = 'b'; }
            if y == 8 { r[14] = 'L'; }
            if y == 9 { r[0] = 'A'; }
            rows.push(r.into_iter().collect());
        }
        rows.push("#".repeat(MAP_W));
        content["maps"] = json!([{ "name": format!("{name}'s place"), "rows": rows, "doors": { "A": { "to": 0, "x": 2, "y": 10 } },
            "dark": 0.5, "liminal": 0.3, "floor": "#5a4a3c", "wall": "#2a2630" }]);
    }
    write_json(&dir.join("hh.json"), &hh)?;
    write_json(&dir.join("content.json"), &content)?;
    if kind == "script" {
        std::fs::write(dir.join("script.py"), SCRIPT).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("hollowhours.pyi"), include_str!("../../sdk/python/hollowhours.pyi")).map_err(|e| e.to_string())?;
    }
    std::fs::write(dir.join("README.md"), format!("# {name}\n\nA Hollow Hours mod.\n\n- `hh-sdk check` checks it the way the game will.\n- `hh-sdk play` installs it and starts the game.\n- `hh-sdk pack` makes `{slug}.hh` to share or upload.\n")).map_err(|e| e.to_string())?;
    ide_files(&dir)?;
    println!("Made {}/ ({kind} mod). Next:\n  cd {slug}\n  hh-sdk play\nOpen the folder in IntelliJ IDEA, Visual Studio or VS Code for autocomplete.", dir.display());
    Ok(())
}

const SCRIPT: &str = r#"# A Hollow Hours mod script. It runs sandboxed: no files, no network, no other programs.
# Your editor autocompletes say / log / give / credits / fear / item and the game's fields from hollowhours.pyi.
try:
    from hollowhours import *  # only your editor uses this; inside the game it's skipped and the game provides them
except Exception:
    pass

def on_start(game):
    return [say("Ember", "A mod? For me?")]

def on_tick(game):  # every 2 seconds in Infection: game["food"], game["infection"], game["near"], ...
    if game.get("food", 1) < 0.2:
        return [log("Your stomach growls."), item("food")]
    return []
"#;

// ---------------- IDE files ----------------

/// .vscode (settings + tasks), .idea (JSON schema mapping + run configurations), so a mod folder works the moment
/// it's opened in VS Code or IntelliJ IDEA. Visual Studio reads the "$schema" line inside each JSON file.
fn ide_files(dir: &Path) -> Result<(), String> {
    let vs = dir.join(".vscode");
    std::fs::create_dir_all(&vs).map_err(|e| e.to_string())?;
    write_json(&vs.join("settings.json"), &json!({
        "json.schemas": [
            { "fileMatch": ["hh.json"], "url": format!("{SCHEMA_BASE}/hh.schema.json") },
            { "fileMatch": ["content.json"], "url": format!("{SCHEMA_BASE}/content.schema.json") }
        ],
        "files.associations": { "*.hh": "zip" }
    }))?;
    let task = |label: &str, cmd: &str, group: Value| json!({ "label": label, "type": "shell", "command": "hh-sdk", "args": [cmd], "group": group, "problemMatcher": [] });
    write_json(&vs.join("tasks.json"), &json!({ "version": "2.0.0", "tasks": [
        task("Hollow Hours: check", "check", json!("test")),
        task("Hollow Hours: play", "play", json!({ "kind": "build", "isDefault": true })),
        task("Hollow Hours: pack", "pack", json!("build")),
    ]}))?;
    write_json(&vs.join("extensions.json"), &json!({ "recommendations": ["hollow-hours.hollow-hours-sdk"] }))?;
    let idea = dir.join(".idea");
    std::fs::create_dir_all(idea.join("runConfigurations")).map_err(|e| e.to_string())?;
    std::fs::write(idea.join("jsonSchemas.xml"), format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<project version="4">
  <component name="JsonSchemaMappingsProjectConfiguration">
    <state><map>
      <entry key="Hollow Hours hh.json"><value><SchemaInfo><option name="name" value="Hollow Hours hh.json" /><option name="relativePathToSchema" value="{SCHEMA_BASE}/hh.schema.json" /><option name="patterns"><list><Item><option name="path" value="hh.json" /></Item></list></option></SchemaInfo></value></entry>
      <entry key="Hollow Hours content.json"><value><SchemaInfo><option name="name" value="Hollow Hours content.json" /><option name="relativePathToSchema" value="{SCHEMA_BASE}/content.schema.json" /><option name="patterns"><list><Item><option name="path" value="content.json" /></Item></list></option></SchemaInfo></value></entry>
    </map></state>
  </component>
</project>
"#)).map_err(|e| e.to_string())?;
    for cmd in ["check", "play", "pack"] {
        std::fs::write(idea.join("runConfigurations").join(format!("hh_{cmd}.xml")), format!(r#"<component name="ProjectRunConfigurationManager">
  <configuration default="false" name="Hollow Hours: {cmd}" type="ShConfigurationType">
    <option name="SCRIPT_TEXT" value="hh-sdk {cmd}" />
    <option name="INDEPENDENT_SCRIPT_PATH" value="true" />
    <option name="SCRIPT_PATH" value="" />
    <option name="SCRIPT_OPTIONS" value="" />
    <option name="INDEPENDENT_SCRIPT_WORKING_DIRECTORY" value="true" />
    <option name="SCRIPT_WORKING_DIRECTORY" value="$PROJECT_DIR$" />
    <option name="INDEPENDENT_INTERPRETER_PATH" value="true" />
    <option name="INTERPRETER_PATH" value="" />
    <option name="INTERPRETER_OPTIONS" value="" />
    <option name="EXECUTE_IN_TERMINAL" value="true" />
    <option name="EXECUTE_SCRIPT_FILE" value="false" />
    <envs />
    <method v="2" />
  </configuration>
</component>
"#)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------------- check ----------------

fn read_json(p: &Path) -> Result<Value, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: not valid JSON: {e}", p.display()))
}

fn write_json(p: &Path, v: &Value) -> Result<(), String> {
    std::fs::write(p, serde_json::to_string_pretty(v).unwrap_or_default() + "\n").map_err(|e| format!("{}: {e}", p.display()))
}

fn is_color(v: &Value) -> bool { v.as_str().is_some_and(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())) }

/// The mod's problems: (errors that stop the game using a part, warnings about values it will change).
pub fn check(dir: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut e, mut w) = (vec![], vec![]);
    let hh = read_json(&dir.join("hh.json"))?;
    let c = read_json(&dir.join("content.json"))?;
    if hh["name"].as_str().is_none_or(|s| s.trim().is_empty()) { e.push("hh.json: \"name\" is missing".into()); }
    if hh["version"].as_str().is_none() { w.push("hh.json: no \"version\"".into()); }
    let ranges: [(&str, f64, f64); 16] = [("infected_speed", 1.0, 4.0), ("player_speed", 2.0, 5.0), ("sneak_speed", 0.8, 2.5), ("sight_tiles", 3.0, 14.0),
        ("hearing_tiles", 2.0, 12.0), ("infect_touch", 0.05, 1.0), ("infect_near", 0.0, 0.2), ("claude_infect", 0.05, 1.0), ("food_minutes", 1.0, 30.0),
        ("water_minutes", 1.0, 30.0), ("supplies_per_map", 0.0, 12.0), ("supply_amount", 0.1, 1.0), ("tornado_min", 20.0, 600.0),
        ("tornado_max", 20.0, 900.0), ("tornado_speed", 1.0, 6.0), ("tornado_radius", 0.5, 4.0)];
    if let Some(r) = c["rules"].as_object() {
        for (k, v) in r {
            match ranges.iter().find(|x| x.0 == k) {
                None => w.push(format!("rules.{k}: the game doesn't know this rule (ignored)")),
                Some((_, lo, hi)) => match v.as_f64() {
                    None => e.push(format!("rules.{k}: must be a number")),
                    Some(x) if x < *lo || x > *hi => w.push(format!("rules.{k} = {x}: outside {lo}..{hi}, the game will use {}", x.clamp(*lo, *hi))),
                    _ => {}
                },
            }
        }
    }
    for (i, ch) in c["characters"].as_array().into_iter().flatten().enumerate() {
        let at = format!("characters[{i}]");
        let name = ch["name"].as_str().unwrap_or("");
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " ._-".contains(c)) || name.chars().count() > 16 {
            e.push(format!("{at}: \"name\" must be 1-16 letters, digits, spaces, . _ -"));
        }
        if !is_color(&ch["color"]) { e.push(format!("{at} ({name}): \"color\" must look like #7a3cff (the character is skipped without it)")); }
        for (k, hi) in [("x", 28.0), ("y", 16.0)] {
            if let Some(v) = ch[k].as_f64() { if !(1.0..=hi).contains(&v) { w.push(format!("{at} ({name}): {k} = {v} is off the map (1..{hi})")); } }
        }
    }
    if c["characters"].as_array().is_some_and(|a| a.len() > 12) { w.push("characters: only the first 12 are used".into()); }
    let maps = c["maps"].as_array().cloned().unwrap_or_default();
    if maps.len() > 8 { w.push("maps: only the first 8 are used".into()); }
    for (i, m) in maps.iter().enumerate() {
        let at = format!("maps[{i}] ({})", m["name"].as_str().unwrap_or("unnamed"));
        let rows: Vec<&str> = m["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_str()).collect();
        if rows.len() != MAP_H { e.push(format!("{at}: needs {MAP_H} rows, has {} (the map is skipped)", rows.len())); }
        for (y, r) in rows.iter().enumerate() {
            if r.len() != MAP_W { e.push(format!("{at}: row {y} is {} tiles wide, needs {MAP_W}", r.len())); }
            if let Some((x, bad)) = r.chars().enumerate().find(|(_, ch)| !TILES.contains(*ch) && !ch.is_ascii_uppercase()) {
                e.push(format!("{at}: row {y}, column {x}: '{bad}' isn't a tile (use {TILES} or a door letter A-Z)"));
            }
        }
        let used: std::collections::BTreeSet<char> = rows.iter().flat_map(|r| r.chars()).filter(|c| c.is_ascii_uppercase() && *c != 'L').collect();
        let doors = m["doors"].as_object().cloned().unwrap_or_default();
        for l in &used { if !doors.contains_key(&l.to_string()) { w.push(format!("{at}: door '{l}' is in the rows but not in \"doors\" (it won't lead anywhere)")); } }
        for (k, d) in &doors {
            if !used.contains(&k.chars().next().unwrap_or(' ')) { w.push(format!("{at}: door '{k}' isn't anywhere in the rows")); }
            if d["to"].as_u64().is_none() { e.push(format!("{at}: door '{k}' needs \"to\" (a map number)")); }
        }
        if rows.first().is_some_and(|r| r.chars().any(|c| c == '.' || c == ',')) { w.push(format!("{at}: the top row has floor in it: you could walk off the map")); }
        for k in ["floor", "wall"] { if !m[k].is_null() && !is_color(&m[k]) { e.push(format!("{at}: \"{k}\" must look like #5a4a3c")); } }
    }
    for k in ["infected_eye", "kind_halo", "hud"] {
        if !c["theme"][k].is_null() && !is_color(&c["theme"][k]) { e.push(format!("theme.{k}: must look like #ff3030")); }
    }
    if dir.join("script.py").exists() {
        let s = std::fs::read_to_string(dir.join("script.py")).unwrap_or_default();
        for bad in ["import os", "import sys", "import subprocess", "import socket", "open("] {
            if s.contains(bad) { w.push(format!("script.py: `{bad}` is blocked in the game's sandbox (the script will stop there)")); }
        }
        if !["def on_start", "def on_tick", "def on_night", "def on_over"].iter().any(|f| s.contains(f)) {
            w.push("script.py: no on_start / on_tick / on_night / on_over, so it never runs".into());
        }
    }
    Ok((e, w))
}

fn report(e: Vec<String>, w: Vec<String>) {
    for x in &e { println!("error: {x}"); }
    for x in &w { println!("warning: {x}"); }
    if e.is_empty() && w.is_empty() { println!("All good: the game will load this mod as it is."); }
    else { println!("{} error(s), {} warning(s).", e.len(), w.len()); }
    if !e.is_empty() { std::process::exit(1); }
}

// ---------------- pack / play ----------------

fn mod_name(dir: &Path) -> Result<String, String> {
    let hh = read_json(&dir.join("hh.json"))?;
    let n: String = hh["name"].as_str().unwrap_or("mod").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    Ok(if n.is_empty() { "mod".into() } else { n })
}

fn pack(dir: &Path) -> Result<(), String> {
    let (e, w) = check(dir)?;
    if !e.is_empty() { report(e, w.clone()); }
    let out = PathBuf::from(format!("{}.hh", mod_name(dir)?));
    let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(f);
    let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for name in ["hh.json", "content.json", "script.py"] {
        let p = dir.join(name);
        if !p.exists() { continue; }
        // The $schema lines are only for editors: the game doesn't need them.
        let mut bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
        if name.ends_with(".json") {
            if let Ok(mut v) = serde_json::from_slice::<Value>(&bytes) {
                if let Some(o) = v.as_object_mut() { o.remove("$schema"); }
                bytes = serde_json::to_vec(&v).unwrap_or(bytes);
            }
        }
        z.start_file(name, o).map_err(|e| e.to_string())?;
        z.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    z.finish().map_err(|e| e.to_string())?;
    println!("Made {} ({} warning(s)). Upload it on the website's Mods page, or drop it in the game's mods/local folder.", out.display(), w.len());
    Ok(())
}

fn play(dir: &Path) -> Result<(), String> {
    let (e, w) = check(dir)?;
    if !e.is_empty() { report(e, w.clone()); }
    let dest = platform::data_dir().join("mods").join("local").join(mod_name(dir)?);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    for name in ["hh.json", "content.json", "script.py"] {
        let p = dir.join(name);
        if p.exists() { std::fs::copy(&p, dest.join(name)).map_err(|e| e.to_string())?; }
    }
    println!("Installed into {}.", dest.display());
    // The game: next to hh-sdk (it ships beside it), else the usual places.
    let me = std::env::current_exe().ok();
    let here = me.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default();
    let cands = [here.join("hollow-hours"), here.join("hollow-hours-game"), here.join("Hollow Hours.exe"),
        PathBuf::from("/Applications/Hollow Hours.app/Contents/MacOS/hollow-hours-game")];
    match cands.iter().find(|p| p.is_file()) {
        Some(g) => { std::process::Command::new(g).spawn().map_err(|e| e.to_string())?; println!("Starting Hollow Hours: choose INFECTION (4). Your mod is on."); }
        None => println!("Start Hollow Hours and choose INFECTION (4): your mod is on."),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_mod_passes_its_own_check() {
        let tmp = std::env::temp_dir().join(format!("hhsdk-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::env::set_current_dir(&tmp).unwrap();
        new_mod("Test Map", "map").unwrap();
        let (e, w) = check(Path::new("TestMap")).unwrap();
        assert!(e.is_empty(), "{e:?}");
        assert!(w.is_empty(), "{w:?}");
        // Break it: a row too short and a bad colour.
        let mut c = read_json(Path::new("TestMap/content.json")).unwrap();
        c["maps"][0]["rows"][3] = json!("#....");
        c["characters"][0]["color"] = json!("purple");
        write_json(Path::new("TestMap/content.json"), &c).unwrap();
        let (e, _) = check(Path::new("TestMap")).unwrap();
        assert!(e.iter().any(|x| x.contains("row 3")) && e.iter().any(|x| x.contains("color")), "{e:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn the_official_mods_pass() {
        for m in ["FastInfected", "KindRadio", "NightMall"] {
            let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("mods").join(m);
            let (e, _) = check(&d).unwrap();
            assert!(e.is_empty(), "{m}: {e:?}");
        }
    }
}
