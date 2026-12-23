//! The characters' brains. Each one talks through a real AI:
//!   - "ollama": a model running on this computer (offline, free), e.g. qwen3:4b-instruct or deepseek-r1:1.5b
//!   - "anthropic" / "openai" / "gemini": a cloud API, used only if its key is set (ANTHROPIC_API_KEY, OPENAI_API_KEY,
//!     GEMINI_API_KEY); otherwise that character falls back to Ollama
//!   - if nothing answers, a scripted line, so the game always works
//! Requests run on a background thread; the answer comes back through a channel.

use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

pub const OLLAMA: &str = "http://127.0.0.1:11434";

#[derive(Clone)]
pub struct Msg {
    pub user: bool,
    pub text: String,
}

pub struct Reply {
    pub who: usize,
    pub text: String,
    /// Where it came from, shown small under the bubble: "qwen3 (local)", "Claude API", "scripted"...
    pub via: String,
}

pub struct Brains {
    tx: Sender<Reply>,
    pub rx: Receiver<Reply>,
    pub ollama_models: Vec<String>,
}

impl Brains {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        let ollama_models = crate::tls::get(&format!("{OLLAMA}/api/tags"))
            .timeout(Duration::from_millis(800))
            .call()
            .ok()
            .and_then(|r| r.into_json::<Value>().ok())
            .map(|v| v["models"].as_array().cloned().unwrap_or_default().iter().filter_map(|m| m["name"].as_str().map(String::from)).collect())
            .unwrap_or_default();
        Brains { tx, rx, ollama_models }
    }

    /// The local model to use for a character that wants `preferred` (falls back to any chat model installed).
    pub fn local_model(&self, preferred: &str) -> Option<String> {
        let has = |m: &str| self.ollama_models.iter().any(|x| x.starts_with(m));
        if has(preferred) {
            return self.ollama_models.iter().find(|x| x.starts_with(preferred)).cloned();
        }
        ["qwen3:4b-instruct", "qwen", "llama", "gemma", "mistral", "phi", "deepseek"]
            .iter()
            .find_map(|p| self.ollama_models.iter().find(|x| x.starts_with(p)).cloned())
    }

    /// Asks character `who` for a reply in the background.
    /// `cloud`: the exact cloud model for this character (e.g. "claude-opus-5-5"), or "" for the default.
    pub fn ask(&self, who: usize, name: &str, backend: &str, cloud: &str, model: String, system: String, history: Vec<Msg>, fallback: String) {
        let tx = self.tx.clone();
        let name = name.to_string();
        let backend = backend.to_string();
        let cloud = cloud.to_string();
        crate::platform::spawn(move || {
            // A cloud brain that fails (no key, offline, unknown model) falls back to the local one.
            let (text, via) = match talk(&name, &backend, &cloud, &model, &system, &history).or_else(|| talk(&name, "ollama", "", &model, &system, &history)) {
                Some(r) => r,
                None => (fallback, "scripted (no AI answered)".into()),
            };
            let _ = tx.send(Reply { who, text: tidy(&text), via });
        });
    }
}

/// Short and clean for a speech bubble: no reasoning blocks, no markdown, at most ~3 sentences.
fn tidy(t: &str) -> String {
    let mut s = t.to_string();
    while let (Some(a), Some(b)) = (s.find("<think>"), s.find("</think>")) {
        if b < a { break; }
        s.replace_range(a..b + 8, "");
    }
    let s = s.replace(['*', '#', '`'], "").replace("\n\n", " ").replace('\n', " ");
    // The game's font has no emoji: keep letters and normal punctuation only.
    let s: String = s.replace(['’', '‘'], "'").replace(['“', '”'], "\"").replace('…', "...").replace(['—', '–'], "-")
        .chars().filter(|c| (*c as u32) < 0x2000).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim().trim_matches('"').to_string();
    if s.chars().count() <= 300 { return s; }
    // Too long for a bubble: end at the last whole sentence that fits, or at least at a whole word
    // (cutting mid-word once turned "a piece of furniture" into "a piece of fu...").
    let head: String = s.chars().take(300).collect();
    if let Some(i) = head.rfind(['.', '!', '?']).filter(|&i| i > 80) {
        return head[..=i].to_string();
    }
    match head.rfind(' ') {
        Some(i) => format!("{}...", head[..i].trim_end_matches([',', ';', ':'])),
        None => head,
    }
}

/// The `claude` command (Claude Code, on its own or from the Claude app): Claude characters talk through it (your own
/// Claude account, no API key needed). Looks everywhere it's usually installed, then on PATH, then (Mac/Linux) asks
/// your login shell, because apps opened from the Dock or a menu don't get your terminal's PATH (nvm installs etc.).
/// HOLLOW_CLAUDE_CLI=/path/to/claude points at it directly.
pub fn claude_cli() -> Option<String> {
    if let Ok(p) = std::env::var("HOLLOW_CLAUDE_CLI") {
        if std::path::Path::new(&p).is_file() { return Some(p); }
    }
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    find_claude(&crate::platform::home(), &env("PATH"), &env("APPDATA"), &env("LOCALAPPDATA"))
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(claude_from_login_shell)
}

/// The places `claude` gets installed, in order: PATH, the official installer, npm / Homebrew, node version managers,
/// and the copy the Claude desktop app downloads for itself. The newest version wins where there are several.
fn find_claude(home: &std::path::Path, path_var: &str, appdata: &str, localappdata: &str) -> Option<std::path::PathBuf> {
    use std::path::{Path, PathBuf};
    let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    let h = |p: &str| home.join(p);
    let mut dirs: Vec<PathBuf> = std::env::split_paths(path_var).collect();
    dirs.extend([h(".local/bin"), h(".claude/local"), h(".claude/bin"), PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"), PathBuf::from("/usr/bin"), h(".npm-global/bin"), h(".npm/bin"), h(".bun/bin"),
        h(".volta/bin"), h(".yarn/bin"), h(".local/share/pnpm"), h("Library/pnpm"), h(".asdf/shims"),
        h(".local/share/mise/shims"), h(".nix-profile/bin")]);
    for base in [appdata, localappdata].iter().filter(|b| !b.is_empty()) {
        let b = Path::new(base);
        dirs.extend([b.join("npm"), b.join("pnpm"), b.join("Programs").join("claude"), b.join("Volta").join("bin")]);
    }
    // Version folders: the newest first.
    let versions = |dir: PathBuf, inner: &str| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir).map(|r| r.flatten().map(|e| e.path().join(inner)).collect()).unwrap_or_default();
        v.sort(); v.reverse(); v
    };
    dirs.extend(versions(h(".nvm/versions/node"), "bin"));
    dirs.extend(versions(h(".local/share/fnm/node-versions"), "installation/bin"));
    dirs.extend(versions(h("Library/Application Support/fnm/node-versions"), "installation/bin"));
    if !appdata.is_empty() { dirs.extend(versions(Path::new(appdata).join("nvm"), "")); }
    // The Claude desktop app's own Claude Code.
    dirs.extend(versions(h("Library/Application Support/Claude/claude-code"), ""));
    dirs.extend(versions(h(".config/Claude/claude-code"), ""));
    if !appdata.is_empty() { dirs.extend(versions(Path::new(appdata).join("Claude").join("claude-code"), "")); }
    dirs.into_iter().filter(|d| !d.as_os_str().is_empty())
        .flat_map(|d| names.iter().map(move |n| d.join(n)).collect::<Vec<_>>())
        .find(|p| p.is_file())
}

/// Last resort on Mac and Linux: ask your login shell where `claude` is (it knows your nvm/PATH setup). Asked once,
/// in the background (a slow shell never holds up the game); until it answers, this says "not found".
fn claude_from_login_shell() -> Option<String> {
    use std::sync::{Arc, Mutex, OnceLock};
    if cfg!(windows) { return None; }
    // None: still asking. Some(answer): asked.
    static FOUND: OnceLock<Arc<Mutex<Option<Option<String>>>>> = OnceLock::new();
    let cell = FOUND.get_or_init(|| {
        let cell = Arc::new(Mutex::new(None));
        let out = cell.clone();
        crate::platform::spawn(move || {
            let found = ask_login_shell();
            if let Ok(mut g) = out.lock() { *g = Some(found); }
        });
        cell
    });
    cell.lock().ok().and_then(|g| g.clone().flatten())
}

fn ask_login_shell() -> Option<String> {
    use std::io::Read;
    use std::time::{Duration, Instant};
    let shell = std::env::var("SHELL").unwrap_or_else(|_| if cfg!(target_os = "macos") { "/bin/zsh".into() } else { "/bin/bash".into() });
    let mut c = std::process::Command::new(&shell)
        .args(["-ilc", "command -v claude"])
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
        .spawn().ok()?;
    // Give up on a shell that hangs.
    let start = Instant::now();
    loop {
        match c.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < Duration::from_secs(6) => std::thread::sleep(Duration::from_millis(50)),
            _ => { let _ = c.kill(); let _ = c.wait(); return None; }
        }
    }
    let mut out = String::new();
    c.stdout.take()?.read_to_string(&mut out).ok()?;
    out.lines().rev().map(str::trim).find(|l| l.starts_with('/') && std::path::Path::new(l).is_file()).map(String::from)
}

/// Where Hollow Hours keeps its own things (and where the Claude sessions run, so they can always be resumed).
fn home_dir() -> std::path::PathBuf {
    // Tests: a folder of their own that doesn't move when other tests change HOME (Claude finds a session by the
    // folder it was started in).
    if let Ok(d) = std::env::var("HOLLOW_CLAUDE_DIR") { let _ = std::fs::create_dir_all(&d); return d.into(); }
    crate::platform::data_dir()
}

fn sessions_file() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("HOLLOW_SESSIONS_FILE") { return p.into(); } // tests
    home_dir().join("claude_sessions.json")
}

/// One Claude session per character that carries on from game to game: the first time you talk to Sonnet 4.6 a
/// session named "Hollow Hours: Sonnet 4.6" starts, and every later game continues that same session (so it
/// remembers you). Saved in ~/Library/Application Support/Hollow Hours/claude_sessions.json; `claude --resume` lists them.
fn sessions() -> &'static std::sync::Mutex<std::collections::HashMap<String, String>> {
    static S: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, String>>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let saved = std::fs::read_to_string(sessions_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        std::sync::Mutex::new(saved)
    })
}

fn save_sessions(map: &std::collections::HashMap<String, String>) {
    let file = sessions_file();
    if std::fs::write(&file, serde_json::to_string_pretty(map).unwrap_or_default()).is_ok() {
        crate::platform::private(&file);
    }
}

fn remember_session(name: &str, id: Option<String>) {
    if let Ok(mut m) = sessions().lock() {
        match id { Some(id) => { m.insert(name.to_string(), id); } None => { m.remove(name); } }
        save_sessions(&m);
    }
}

fn new_uuid() -> String {
    let mut b: [u8; 16] = crate::platform::random_bytes();
    b[6] = (b[6] & 0x0f) | 0x40; // version 4
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// The website and your login, for asking your computer's Claude from a phone (None = not logged in).
fn phone_link() -> &'static std::sync::Mutex<Option<(String, String)>> {
    static L: std::sync::OnceLock<std::sync::Mutex<Option<(String, String)>>> = std::sync::OnceLock::new();
    L.get_or_init(Default::default)
}

pub fn set_phone_link(site: &str, token: Option<String>) {
    if let Ok(mut l) = phone_link().lock() { *l = token.map(|t| (site.to_string(), t)); }
}

/// A phone asks your own computer (the website connects the two, only within your account).
fn via_your_computer(name: &str, cloud: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    let (site, token) = phone_link().lock().ok()?.clone()?;
    let hist: Vec<Value> = history.iter().rev().take(12).rev().map(|m| json!({"user": m.user, "text": m.text})).collect();
    let v: Value = crate::tls::post(&format!("{site}/api/pc/ask"))
        .timeout(Duration::from_secs(95))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(json!({"name": name, "cloud": cloud, "system": system, "history": hist}))
        .ok()?
        .into_json()
        .ok()?;
    Some((v["text"].as_str()?.to_string(), v["via"].as_str().unwrap_or("real Claude on your computer").to_string()))
}

/// Your phone asked this computer (see pclink.rs): answered the same way as the game here, same sessions.
pub fn ask_claude_here(name: &str, cloud: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    via_claude_cli(name, cloud, system, history)
}

/// Asks real Claude through the Claude app's command line (`claude -p`), with the right model, continuing this
/// character's session.
fn via_claude_cli(name: &str, cloud: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    let r = ask_claude_cli(name, cloud, system, history);
    if r.is_some() { return r; }
    // The saved session is gone (deleted, or made on another Mac): forget it and start a fresh one.
    if sessions().lock().ok()?.contains_key(name) {
        remember_session(name, None);
        return ask_claude_cli(name, cloud, system, history);
    }
    None
}

fn ask_claude_cli(name: &str, cloud: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    let cli = claude_cli()?;
    // Each character's own model. No model set means the quick default (Haiku), like the API path: it used to
    // become Opus here, so Clove, Forge and Palette (and anyone else without one) all quietly ran on Opus.
    let model = if cloud.is_empty() { std::env::var("HOLLOW_CLAUDE_MODEL").unwrap_or_else(|_| "claude-haiku-5-5".into()) } else { cloud.to_string() };
    let alias = cli_alias(&model);
    let existing = sessions().lock().ok()?.get(name).cloned();
    let last = history.iter().rev().find(|m| m.user).map(|m| m.text.clone()).unwrap_or_default();
    // A new session gets the character and the story so far; a continued one remembers, so it only needs the fresh
    // situation and the player's new line.
    let prompt = match &existing {
        None => {
            let mut convo = String::new();
            for m in history.iter().rev().take(8).rev() {
                convo += &format!("{}: {}\n", if m.user { "Player" } else { "You" }, m.text);
            }
            format!("{system}\n\nThe conversation so far:\n{convo}\nWrite only your next line (1-3 short sentences), nothing else.")
        }
        Some(_) => format!("{system}\n\nThe player says: {last}\nWrite only your next line (1-3 short sentences), nothing else."),
    };
    let mut args: Vec<String> = vec!["-p".into(), "--model".into(), model.clone(), "--output-format".into(), "text".into()];
    match &existing {
        Some(id) => args.extend(["--resume".into(), id.clone()]),
        None => {
            let id = new_uuid();
            args.extend(["--session-id".into(), id.clone(), "--name".into(), format!("Hollow Hours: {name}")]);
            remember_session(name, Some(id));
        }
    }
    args.extend(["--tools".into(), String::new()]);
    // The prompt goes in through stdin (--tools takes a list and would swallow it as an argument).
    use std::io::Write;
    let mut child = std::process::Command::new(cli)
        .args(&args)
        .current_dir(home_dir()) // always the same folder, so every session can be resumed next time
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(prompt.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() && model != alias && existing.is_none() {
        // That exact model isn't offered to this account (an older one retired, say): the same family's latest.
        remember_session(name, None);
        return ask_claude_cli(name, alias, system, history);
    }
    (out.status.success() && !text.is_empty()).then(|| (text, format!("real Claude ({model}) via the Claude app")))
}

/// The Claude app's short name for a model's family: "haiku", "sonnet", "fable" or "opus".
fn cli_alias(model: &str) -> &'static str {
    if model.contains("haiku") { "haiku" } else if model.contains("sonnet") { "sonnet" } else if model.contains("fable") { "fable" } else { "opus" }
}

/// The Gemini CLI (`npm install -g @google/gemini-cli`, signed in with your Google account: AI Pro limits apply).
pub fn gemini_cli() -> Option<String> {
    let home = crate::platform::home().to_string_lossy().to_string();
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let mut paths = vec![std::env::var("HOLLOW_GEMINI_CLI").unwrap_or_default(), "/opt/homebrew/bin/gemini".into(),
        "/usr/local/bin/gemini".into(), format!("{home}/.npm-global/bin/gemini"), format!("{home}/.local/bin/gemini"),
        format!("{appdata}/npm/gemini.cmd")];
    paths.retain(|p| !p.is_empty());
    paths.into_iter().find(|p| std::path::Path::new(p).is_file())
}

/// Asks Gemini through the Gemini CLI: one line, no tools, from Hollow Hours' own folder.
fn via_gemini_cli(name: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    let cli = gemini_cli()?;
    let mut prompt = format!("{system}\n\n");
    for m in history.iter().rev().take(12).rev() {
        prompt.push_str(&format!("{}: {}\n", if m.user { "The player" } else { name }, m.text));
    }
    prompt.push_str(&format!("\nWrite only {name}'s next line (1-3 short sentences), nothing else."));
    let mut args = vec!["-p".to_string(), prompt];
    if let Ok(m) = std::env::var("HOLLOW_GEMINI_MODEL") { args.extend(["-m".into(), m]); }
    let out = std::process::Command::new(cli)
        .args(&args)
        .current_dir(home_dir())
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then(|| (text, "real Gemini via the Gemini CLI".into()))
}

/// Gemini mode: the Claude family becomes Gemini's family (our own names), with Gemini brains.
pub fn gemini_family(chars: &mut [crate::Character]) {
    const NAMES: [(&str, &str, &str); 9] = [
        ("Ember", "Nova", "a warm, steady AI (powered by Gemini)"),
        ("Atlas", "Orbit", "a big, careful AI (powered by Gemini)"),
        ("Verse", "Prism", "a quick, bright AI (powered by Gemini)"),
        ("Kigo", "Glint", "a small, fast AI (powered by Gemini)"),
        ("Clove", "Aura", "a thoughtful, honest assistant AI (powered by Gemini)"),
        ("Forge", "Rivet", "a coding agent AI (powered by Gemini)"),
        ("Palette", "Hue", "a design AI (powered by Gemini)"),
        ("Lumen", "Beacon", "a gentle medic AI (powered by Gemini)"),
        ("Quill", "Ledger", "a quiet record-keeping AI (powered by Gemini)"),
    ];
    for c in chars.iter_mut() {
        if let Some((old, new, inspired)) = NAMES.iter().find(|(old, _, _)| *old == c.name) {
            c.name = new;
            // Their personality line names them ("Ember: calm, ..."): give it the new name (a few bytes, once a run).
            if c.personality.contains(old) { c.personality = Box::leak(c.personality.replace(old, new).into_boxed_str()); }
            c.inspired = inspired;
            c.backend = "gemini";
            c.cloud = "";
            // Gemini's colours: each its own shade of blue, violet or teal.
            let k = NAMES.iter().position(|(o, _, _)| o == old).unwrap_or(0);
            let (r, g, b) = [(0.38, 0.52, 0.98), (0.58, 0.45, 0.95), (0.3, 0.75, 0.95), (0.45, 0.85, 0.85),
                             (0.7, 0.55, 0.98), (0.3, 0.45, 0.8), (0.8, 0.6, 0.95), (0.55, 0.8, 1.0), (0.5, 0.5, 0.9)][k];
            c.color = macroquad::prelude::Color::new(r, g, b, 1.0);
        }
    }
}

fn key(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|k| !k.trim().is_empty())
}

fn talk(name: &str, backend: &str, cloud: &str, model: &str, system: &str, history: &[Msg]) -> Option<(String, String)> {
    let msgs: Vec<Value> = history.iter().map(|m| json!({"role": if m.user { "user" } else { "assistant" }, "content": m.text})).collect();
    let t = Duration::from_secs(40);
    match backend {
        "anthropic" if key("ANTHROPIC_API_KEY").is_some() => {
            let model = if cloud.is_empty() { std::env::var("HOLLOW_CLAUDE_MODEL").unwrap_or_else(|_| "claude-haiku-5-5".into()) } else { cloud.to_string() };
            let v: Value = crate::tls::post("https://api.anthropic.com/v1/messages")
                .timeout(t)
                .set("x-api-key", &key("ANTHROPIC_API_KEY")?)
                .set("anthropic-version", "2023-06-01")
                .send_json(json!({"model": model, "max_tokens": 160, "system": system, "messages": msgs}))
                .ok()?
                .into_json()
                .ok()?;
            Some((v["content"][0]["text"].as_str()?.to_string(), format!("Claude API ({model})")))
        }
        // Phones and tablets: real Claude from your own computer, if it lends it (K on its title screen).
        "anthropic" if cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32")) => via_your_computer(name, cloud, system, history),
        "anthropic" => via_claude_cli(name, cloud, system, history),
        "openai" if key("OPENAI_API_KEY").is_some() => {
            let model = std::env::var("HOLLOW_OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into());
            let mut all = vec![json!({"role": "system", "content": system})];
            all.extend(msgs);
            let v: Value = crate::tls::post("https://api.openai.com/v1/chat/completions")
                .timeout(t)
                .set("Authorization", &format!("Bearer {}", key("OPENAI_API_KEY")?))
                .send_json(json!({"model": model, "max_tokens": 160, "messages": all}))
                .ok()?
                .into_json()
                .ok()?;
            Some((v["choices"][0]["message"]["content"].as_str()?.to_string(), "OpenAI API".into()))
        }
        "gemini" if key("GEMINI_API_KEY").is_none() && gemini_cli().is_some() => via_gemini_cli(name, system, history),
        "gemini" if key("GEMINI_API_KEY").is_some() => {
            let model = std::env::var("HOLLOW_GEMINI_MODEL").unwrap_or_else(|_| if cloud.is_empty() { "gemini-2.5-flash".into() } else { cloud.into() });
            let contents: Vec<Value> = history.iter().map(|m| json!({"role": if m.user { "user" } else { "model" }, "parts": [{"text": m.text}]})).collect();
            let v: Value = crate::tls::post(&format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"))
                .timeout(t)
                .set("x-goog-api-key", &key("GEMINI_API_KEY")?)
                .send_json(json!({"systemInstruction": {"parts": [{"text": system}]}, "contents": contents}))
                .ok()?
                .into_json()
                .ok()?;
            Some((v["candidates"][0]["content"]["parts"][0]["text"].as_str()?.to_string(), "Gemini API".into()))
        }
        _ if model.is_empty() => None,
        _ => {
            // Local: Ollama.
            let mut all = vec![json!({"role": "system", "content": system})];
            all.extend(msgs);
            let v: Value = crate::tls::post(&format!("{OLLAMA}/api/chat"))
                .timeout(Duration::from_secs(90))
                .send_json(json!({"model": model, "messages": all, "stream": false, "options": {"num_predict": 140, "temperature": 0.8}}))
                .ok()?
                .into_json()
                .ok()?;
            let short = model.split(':').next().unwrap_or(model).to_string();
            Some((v["message"]["content"].as_str()?.to_string(), format!("{short} (local, offline)")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_model_is_not_opus() {
        assert_eq!(cli_alias("claude-haiku-5-5"), "haiku");
        assert_eq!(cli_alias("claude-sonnet-4-6"), "sonnet");
        assert_eq!(cli_alias("claude-opus-5-5"), "opus");
        assert_eq!(cli_alias("claude-fable-5-2"), "fable");
    }

    /// Claude Code is found wherever it's installed, not just in the few places the game used to look.
    #[cfg(unix)]
    #[test]
    fn claude_is_found_wherever_it_is_installed() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("hh-find-claude-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let put = |rel: &str| {
            let p = home.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            p
        };
        let none = |home: &std::path::Path| find_claude(home, "", "", "");
        // Nowhere (and /usr/local/bin etc. don't count here unless this machine really has claude there).
        std::fs::create_dir_all(&home).unwrap();
        let system = ["/opt/homebrew/bin/claude", "/usr/local/bin/claude", "/usr/bin/claude"].iter().any(|p| std::path::Path::new(p).is_file());
        if !system { assert_eq!(none(&home), None); }
        // A folder called "claude" isn't the command.
        std::fs::create_dir_all(home.join(".local/bin/claude")).unwrap();
        if !system { assert_eq!(none(&home), None); }
        // nvm: the newest Node's copy.
        put(".nvm/versions/node/v18.0.0/bin/claude");
        let newest = put(".nvm/versions/node/v22.11.0/bin/claude");
        if !system { assert_eq!(none(&home), Some(newest)); }
        // The Claude desktop app's own Claude Code (Mac).
        let _ = std::fs::remove_dir_all(home.join(".nvm"));
        let app = put("Library/Application Support/Claude/claude-code/2.1.0/claude");
        if !system { assert_eq!(none(&home), Some(app)); }
        // PATH comes first.
        let on_path = put("somewhere/bin/claude");
        assert_eq!(find_claude(&home, &home.join("somewhere/bin").to_string_lossy(), "", ""), Some(on_path));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Only your shell knows (nvm set up in .bashrc), and the game was opened from a menu with a bare PATH.
    /// Changes HOME and PATH, so it runs on its own: cargo test -- --ignored login_shell
    #[cfg(unix)]
    #[test]
    #[ignore]
    fn login_shell_finds_claude_the_menu_cant() {
        use std::os::unix::fs::PermissionsExt;
        let home = std::env::temp_dir().join(format!("hh-shell-claude-{}", std::process::id()));
        let bin = home.join("odd place/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("claude"), "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(bin.join("claude"), std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(home.join(".bashrc"), format!("export PATH=\"{}:$PATH\"\n", bin.display())).unwrap();
        std::fs::write(home.join(".bash_profile"), ". ~/.bashrc\n").unwrap();
        std::env::set_var("HOME", &home);
        std::env::set_var("SHELL", "/bin/bash");
        std::env::set_var("PATH", "/usr/bin:/bin");
        assert_eq!(find_claude(&home, "/usr/bin:/bin", "", ""), None, "not findable without the shell");
        assert_eq!(ask_login_shell(), Some(bin.join("claude").to_string_lossy().into_owned()));
        // And through claude_cli: the first call starts asking, a moment later it's found.
        let _ = claude_cli();
        let t = std::time::Instant::now();
        while claude_cli().is_none() && t.elapsed().as_secs() < 8 { std::thread::sleep(std::time::Duration::from_millis(50)); }
        assert_eq!(claude_cli(), Some(bin.join("claude").to_string_lossy().into_owned()));
        let _ = std::fs::remove_dir_all(&home);
    }

    /// Tests keep their sessions in their own file, never the player's.
    fn test_sessions_file() {
        let f = std::env::temp_dir().join("hh-test-claude-sessions.json");
        unsafe {
            std::env::set_var("HOLLOW_SESSIONS_FILE", &f);
            std::env::set_var("HOLLOW_CLAUDE_DIR", std::env::temp_dir().join("hh-test-claude"));
        }
    }

    /// The whole phone -> website -> your computer -> claude -> back trip. Needs a running website and a login:
    /// HOLLOW_TEST_SERVER=ws://127.0.0.1:8799 HOLLOW_TEST_TOKEN=... cargo test --release phone_asks -- --ignored --nocapture
    #[test]
    #[ignore]
    fn phone_asks_your_computer() {
        test_sessions_file();
        let (base, token) = (std::env::var("HOLLOW_TEST_SERVER").unwrap(), std::env::var("HOLLOW_TEST_TOKEN").unwrap());
        let link = crate::pclink::start(&base, &token);
        for _ in 0..50 {
            if link.status.lock().unwrap().starts_with("on") { break; }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        assert!(link.status.lock().unwrap().starts_with("on"), "the computer connected: {}", link.status.lock().unwrap());
        let site = base.replacen("ws://", "http://", 1).replacen("wss://", "https://", 1);
        set_phone_link(&site, Some(token));
        let (text, via) = via_your_computer("Haiku 4.5 (phone test)", "claude-haiku-4-5", "You are Haiku 4.5, the lookout. Very short sentences.",
            &[Msg { user: true, text: "Haiku, I'm on my phone. Can you hear me?".into() }]).expect("an answer came back");
        println!("phone got: {text}  ({via})");
        assert!(via.contains("your computer"));
    }

    /// A character's session is saved, so the next game continues it instead of starting a new one.
    #[test]
    fn sessions_carry_on_between_games() {
        test_sessions_file();
        remember_session("Sonnet 4.6 (test)", Some("11111111-2222-4333-8444-555555555555".into()));
        let saved: std::collections::HashMap<String, String> = serde_json::from_str(&std::fs::read_to_string(sessions_file()).unwrap()).unwrap();
        assert_eq!(saved.get("Sonnet 4.6 (test)").map(String::as_str), Some("11111111-2222-4333-8444-555555555555"), "written to disk");
        remember_session("Sonnet 4.6 (test)", None);
        let saved: std::collections::HashMap<String, String> = serde_json::from_str(&std::fs::read_to_string(sessions_file()).unwrap()).unwrap();
        assert!(!saved.contains_key("Sonnet 4.6 (test)"), "and forgotten again");
    }

    /// Long answers end at a whole sentence, never mid-word ("a piece of fu...").
    #[test]
    fn long_bubbles_end_cleanly() {
        let sonnet = "Honestly, probably not on purpose, but I wouldn't be surprised if they ignored warnings. Right now the tornado is 15 tiles south-east, so stay low and keep the house between you and it, with Opus 5.5 and Haiku 4.5 right next to you. Press H at a piece of furniture to get down behind something solid.";
        let t = tidy(sonnet);
        assert!(t.ends_with('.') && !t.contains("piece of fu…") && !t.ends_with("fu..."), "{t}");
        let words = "word ".repeat(100);
        let t = tidy(&words);
        assert!(t.ends_with("word...") && t.chars().count() <= 303, "{t}");
        assert_eq!(tidy("Short and fine."), "Short and fine.");
    }

    /// Needs Ollama running with a chat model; skips quietly otherwise.
    #[test]
    fn a_local_character_answers() {
        let b = Brains::new();
        let Some(model) = b.local_model("qwen3:4b-instruct") else { return };
        let r = talk("Clove", "ollama", "", &model, "You are Clove, a warm character in a spooky game. Reply in one short sentence.",
            &[Msg { user: true, text: "Hi Clove, is this house haunted?".into() }]);
        let (text, via) = r.expect("ollama answered");
        let text = tidy(&text);
        println!("Clove ({via}): {text}");
        assert!(!text.is_empty() && !text.contains("<think>"));
    }

    /// Needs the Claude app and its `claude` command; skips quietly otherwise.
    #[test]
    fn claude_answers_through_the_claude_app() {
        test_sessions_file();
        if claude_cli().is_none() { return; }
        let r = via_claude_cli("Haiku 4.5 (test)", "claude-haiku-4-5", "You are Haiku 4.5, the lookout in a survival game. Very short sentences.",
            &[Msg { user: true, text: "Haiku, is it safe to go outside?".into() }]);
        let (text, via) = r.expect("the Claude app answered");
        println!("Haiku ({via}): {}", tidy(&text));
        // The second message continues the same session, so Haiku remembers the first one.
        let id = sessions().lock().unwrap().get("Haiku 4.5 (test)").cloned().unwrap();
        let (again, _) = via_claude_cli("Haiku 4.5 (test)", "claude-haiku-4-5", "You are Haiku 4.5, the lookout. Very short sentences.",
            &[Msg { user: true, text: "What did I just ask you?".into() }]).expect("second answer");
        println!("Haiku, same session {id}: {}", tidy(&again));
        assert_eq!(sessions().lock().unwrap().get("Haiku 4.5 (test)"), Some(&id));
    }
}
