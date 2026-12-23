//! Philips Hue (5.0): your room's lights follow the infection (Settings → Hue lights).
//!   - you're infected a bit        -> kinda green: a pale green that gets greener and brighter as it spreads
//!   - you're FULLY infected (100%)  -> full, bright green
//!   - every Claude AI is corrupted -> bright blood red
//!   - otherwise (or on the menus, or when the game closes) -> the lights go back to exactly how they were.
//!
//! Finding the bridge really works now. The game looks everywhere a Hue Bridge can be, one after another:
//!   1. HOLLOW_HUE_IP (if you set it), 2. the address it used last time, 3. SSDP (UPnP) on your network,
//!   4. mDNS (`_hue._tcp.local`), 5. Philips' own lookup (discovery.meethue.com), 6. a quick scan of your own
//!   network (every address next to yours, on port 80). Each answer is checked: only a real bridge counts.
//! Linking has NO time limit: the game waits on the Hue tab for as long as you like. Press the big round button on
//! top of the bridge, then press Enter (or click the bridge's row) in the game. If you weren't quick enough, the
//! bridge says so and you just do it again. Newer bridges that only speak HTTPS work too (their own certificate).
//! The bridge's address, id and the key it gives are kept in hue.json in the game's folder (readable only by you).
//! If the Hue Sync app is syncing at the same time, it wins: pause its sync while you play.

use serde_json::{json, Value};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// Leave the lights as they were (restores them if the game changed them).
    Normal,
    /// Infected a bit: kinda green, 1 (barely) to 4 (nearly gone). Greener and brighter each step.
    KindaGreen(u8),
    /// Fully infected: full, bright green.
    Green,
    /// Every Claude AI is corrupted.
    BloodRed,
    /// 5.0: the power's out in the game: the room drops to a faint deep-red glow.
    Blackout,
    /// You just woke up as an AI: a cold cyan.
    Robot,
    /// 6.0: the BANG: a white flash.
    Flash,
    /// 6.0: the black hole outside: a deep, burning orange.
    Hole,
    /// 6.0: the reborn world: a soft violet.
    Reborn,
    /// 8.x: one of them is chasing you: a hot orange-red.
    Chase,
    /// 8.x: hiding, holding your breath: a dim deep blue.
    Hidden,
    /// 8.x: 3:28, the silence: the room almost goes out.
    Silence,
    /// 8.x: the day before: warm daylight.
    Daylight,
    /// 8.x: HOLLOW HOURS GHOST: pale icy blue, or red while you're IT.
    Ghost,
    GhostIt,
    /// 8.x: HUNTED's ping: a moment of amber.
    Ping,
    /// 8.1: one of the family is walking an infected home: the room takes that one's colour (x, y in thousandths).
    Tint(u16, u16),
    /// 8.1.3: a jumpscare: one hard red hit (no strobe).
    Scare,
    /// A tornado: a cold, stormy grey-blue.
    Storm,
    /// The ASTRA Cure being made: a clean aqua.
    Cure,
    /// A story night won: a soft sunrise.
    Dawn,
    /// Game over: a faint, dying red.
    Dead,
    /// The ending: a pale gold.
    Ending,
    /// The Aero Atrium: Frutiger sky blue.
    Aero,
    /// Out of air: a deep, dim violet.
    Breathless,
    /// 0328 is in the room: a cold dim grey.
    Wraith,
    /// The day before, going to sleep: almost dark, warm.
    Sleep,
    /// Someone was just saved (8.1's possession worked): warm gold for a moment.
    Saved,
}

/// In words, for Settings ("Your lights now: ...").
pub fn describe(l: Look) -> &'static str {
    match l {
        Look::Normal => "your own colours (the game isn't changing them)",
        Look::KindaGreen(_) => "a sick green (you're infected a bit)",
        Look::Green => "full bright green (fully infected)",
        Look::BloodRed => "blood red (every AI corrupted)",
        Look::Blackout => "a faint deep red (the power's out)",
        Look::Robot => "cold cyan",
        Look::Flash => "white",
        Look::Hole => "burning orange",
        Look::Reborn => "soft violet",
        Look::Chase => "hot orange-red (one of them is chasing you)",
        Look::Hidden => "dim deep blue (you're hiding)",
        Look::Silence => "almost dark (3:28)",
        Look::Daylight => "warm daylight (the day before)",
        Look::Ghost => "pale ghost blue",
        Look::GhostIt => "red (you're IT)",
        Look::Ping => "amber (HUNTED's ping)",
        Look::Tint(..) => "the colour of the family member walking one home",
        Look::Scare => "one hard red hit (a jumpscare)",
        Look::Storm => "stormy grey-blue (a tornado)",
        Look::Cure => "clean aqua (the ASTRA Cure is being made)",
        Look::Dawn => "a soft sunrise (you made it through the night)",
        Look::Dead => "a faint, dying red (game over)",
        Look::Ending => "pale gold (the ending)",
        Look::Aero => "Frutiger sky blue (the Aero Atrium)",
        Look::Breathless => "deep dim violet (you're out of air)",
        Look::Wraith => "cold dim grey (0328 is here)",
        Look::Sleep => "almost dark, warm (falling asleep)",
        Look::Saved => "warm gold (someone was just saved)",
    }
}

/// A game colour as Hue's (x, y): sRGB -> linear -> CIE XYZ -> xy.
pub fn xy_of(r: f32, g: f32, b: f32) -> (f32, f32) {
    let lin = |c: f32| if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let x = r * 0.4124 + g * 0.3576 + b * 0.1805;
    let y = r * 0.2126 + g * 0.7152 + b * 0.0722;
    let z = r * 0.0193 + g * 0.1192 + b * 0.9505;
    let s = (x + y + z).max(1e-4);
    (x / s, y / s)
}

/// Where pairing is at (the Hue tab in Settings shows it).
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Phase {
    /// Nothing found yet (or never looked).
    #[default]
    Idle,
    /// Looking on your network.
    Searching,
    /// A bridge was found: (address, its name). Waiting for you: button on the bridge, then Enter / click.
    Found(String, String),
    /// Asking the bridge for a key right now.
    Linking,
    /// Linked: (address, name). The lights are ours while you play.
    Paired(String, String),
    /// Looked everywhere, no bridge.
    NotFound,
}

enum Msg { Look(Look), Search, Link, Forget, Test }

#[derive(Default)]
struct Shared { phase: Phase, text: String }

pub struct Hue {
    tx: Option<Sender<Msg>>,
    last: Option<Look>,
    was_on: bool,
    shown: String,
    shared: Arc<Mutex<Shared>>,
    /// When the lights last changed: a new look waits until at least HOLD after it, so nothing ever flickers.
    changed: Option<Instant>,
}

/// The shortest time a look stays on the lights (real lights fading in and out quickly would flicker).
const HOLD: Duration = Duration::from_millis(1500);

fn file() -> std::path::PathBuf { crate::platform::data_dir().join("hue.json") }

fn saved() -> Value { std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({})) }

fn save(v: &Value) {
    let _ = std::fs::write(file(), v.to_string());
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(file(), std::fs::Permissions::from_mode(0o600)); }
}

/// Which look the game is in right now.
pub fn look(playing: bool, infection_mode: bool, inf: f32, lost_control: bool, family_total: usize, family_infected: usize) -> Look {
    if !playing || !infection_mode { return Look::Normal; }
    if family_total > 0 && family_infected == family_total { return Look::BloodRed; }
    if lost_control || inf >= 0.999 { return Look::Green; }
    if inf > 0.05 { return Look::KindaGreen(((inf * 4.0).ceil() as u8).clamp(1, 4)); }
    Look::Normal
}

/// Hue colours as (x, y) on the colour chart, plus brightness 1-254.
fn colour(l: Look) -> (f32, f32, u8) {
    const GREEN: (f32, f32) = (0.17, 0.70);
    const PALE: (f32, f32) = (0.36, 0.45);
    match l {
        Look::BloodRed => (0.70, 0.29, 254),
        Look::Blackout => (0.70, 0.29, 1),
        Look::Robot => (0.16, 0.33, 200),
        Look::Flash => (0.32, 0.33, 254),
        Look::Hole => (0.60, 0.38, 220),
        Look::Reborn => (0.25, 0.12, 150),
        Look::Chase => (0.62, 0.34, 230),
        Look::Hidden => (0.17, 0.12, 40),
        Look::Silence => (0.30, 0.30, 3),
        Look::Daylight => (0.45, 0.41, 220),
        Look::Ghost => (0.24, 0.28, 120),
        Look::GhostIt => (0.68, 0.31, 200),
        Look::Ping => (0.55, 0.42, 254),
        Look::Tint(x, y) => (x as f32 / 1000.0, y as f32 / 1000.0, 170),
        Look::Scare => (0.69, 0.30, 254),
        Look::Storm => (0.22, 0.24, 60),
        Look::Cure => (0.17, 0.33, 220),
        Look::Dawn => (0.50, 0.38, 170),
        Look::Dead => (0.68, 0.30, 12),
        Look::Ending => (0.47, 0.43, 200),
        Look::Aero => (0.18, 0.24, 230),
        Look::Breathless => (0.24, 0.12, 25),
        Look::Wraith => (0.29, 0.30, 15),
        Look::Sleep => (0.52, 0.41, 4),
        Look::Saved => (0.50, 0.44, 254),
        Look::Green => (GREEN.0, GREEN.1, 254),
        Look::KindaGreen(k) => {
            // From a pale, washed-out green (1) to almost full green (4).
            let f = (k.clamp(1, 4) - 1) as f32 / 3.0 * 0.8;
            (PALE.0 + (GREEN.0 - PALE.0) * f, PALE.1 + (GREEN.1 - PALE.1) * f, 70 + k.clamp(1, 4) * 30)
        }
        Look::Normal => (0.0, 0.0, 0),
    }
}

// ---------------- Talking to the bridge ----------------

/// A bridge speaking HTTPS shows its own certificate (made by the bridge, signed by Philips, not by a public
/// authority), so the usual check would refuse it. This is only ever used for the bridge's address on your own network.
#[derive(Debug)]
struct BridgeCert(Arc<rustls::crypto::CryptoProvider>);

impl rustls::client::danger::ServerCertVerifier for BridgeCert {
    fn verify_server_cert(&self, _: &rustls::pki_types::CertificateDer<'_>, _: &[rustls::pki_types::CertificateDer<'_>], _: &rustls::pki_types::ServerName<'_>, _: &[u8], _: rustls::pki_types::UnixTime) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &rustls::pki_types::CertificateDer<'_>, d: &rustls::DigitallySignedStruct) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &rustls::pki_types::CertificateDer<'_>, d: &rustls::DigitallySignedStruct) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> { self.0.signature_verification_algorithms.supported_schemes() }
}

/// The agent for the bridge: short timeouts, and its own certificate accepted (see BridgeCert).
fn agent(secs: f32) -> ureq::Agent {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let b = ureq::AgentBuilder::new().timeout(Duration::from_secs_f32(secs));
    match rustls::ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions() {
        Ok(cfg) => {
            let cfg = cfg.dangerous().with_custom_certificate_verifier(Arc::new(BridgeCert(provider))).with_no_client_auth();
            b.tls_config(Arc::new(cfg)).build()
        }
        Err(_) => b.build(),
    }
}

/// The internet lookup uses the normal, checked TLS.
fn web_agent() -> ureq::Agent { crate::tls::builder().timeout(Duration::from_secs(4)).build() }

/// Is there a Hue Bridge at this address? Returns (http or https, its real address, its name, its id).
/// HTTPS first (every bridge since 2015 has it). Newer bridges answer plain http with a redirect: a GET follows
/// it, but linking (POST) and the lights (PUT) don't, so we keep where the answer really came from.
fn verify(a: &ureq::Agent, ip: &str) -> Option<(String, String, String, String)> {
    for scheme in ["https", "http"] {
        let Ok(r) = a.get(&format!("{scheme}://{ip}/api/config")).call() else { continue };
        let (scheme, addr) = final_place(r.get_url()).unwrap_or((scheme.to_string(), ip.to_string()));
        let Ok(v) = r.into_json::<Value>() else { continue };
        if let Some(id) = v["bridgeid"].as_str() {
            let name = v["name"].as_str().unwrap_or("Hue Bridge").to_string();
            return Some((scheme, addr, name, id.to_lowercase()));
        }
    }
    None
}

/// "https://192.168.1.5/api/config" -> ("https", "192.168.1.5").
fn final_place(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let addr = rest.split('/').next()?;
    (!addr.is_empty() && (scheme == "http" || scheme == "https")).then(|| (scheme.to_string(), addr.to_string()))
}

/// SSDP (UPnP): ask everyone on the network "who's there?"; bridges answer with "IpBridge" / "hue-bridgeid".
fn ssdp() -> Vec<String> {
    let mut out = vec![];
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else { return out };
    let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
    let _ = s.set_multicast_ttl_v4(2);
    for st in ["upnp:rootdevice", "ssdp:all"] {
        let q = format!("M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {st}\r\n\r\n");
        let _ = s.send_to(q.as_bytes(), "239.255.255.250:1900");
    }
    let until = Instant::now() + Duration::from_millis(2500);
    let mut buf = [0u8; 2048];
    while Instant::now() < until {
        if let Ok((n, from)) = s.recv_from(&mut buf) {
            let t = String::from_utf8_lossy(&buf[..n]).to_lowercase();
            let ip = from.ip().to_string();
            if (t.contains("ipbridge") || t.contains("hue-bridgeid")) && !out.contains(&ip) { out.push(ip); }
        }
    }
    out
}

/// mDNS: ask for "_hue._tcp.local" (the answer comes straight back to us: the "unicast response" bit).
fn mdns() -> Vec<String> {
    let mut out = vec![];
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else { return out };
    let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
    let _ = s.set_multicast_ttl_v4(255);
    let mut q: Vec<u8> = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in ["_hue", "_tcp", "local"] { q.push(label.len() as u8); q.extend_from_slice(label.as_bytes()); }
    q.extend_from_slice(&[0, 0, 12, 0x80, 1]); // PTR, class IN with the unicast-response bit
    let _ = s.send_to(&q, "224.0.0.251:5353");
    let until = Instant::now() + Duration::from_millis(2000);
    let mut buf = [0u8; 4096];
    while Instant::now() < until {
        if let Ok((n, from)) = s.recv_from(&mut buf) {
            let ip = from.ip().to_string();
            if buf[..n].windows(4).any(|w| w == b"_hue") && !out.contains(&ip) { out.push(ip); }
        }
    }
    out
}

/// Philips' own lookup on the internet (bridges register their local address there).
fn cloud() -> Vec<String> {
    let Ok(r) = web_agent().get("https://discovery.meethue.com/").call() else { return vec![] };
    let Ok(v) = r.into_json::<Value>() else { return vec![] };
    v.as_array().map(|a| a.iter().filter_map(|b| b["internalipaddress"].as_str().map(String::from)).collect()).unwrap_or_default()
}

/// This computer's own address on the local network (no packet is sent: it's just which way the route goes).
fn local_ip() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:80").ok()?;
    match s.local_addr().ok()? { SocketAddr::V4(a) if a.ip().is_private() => Some(*a.ip()), _ => None }
}

/// Every address next to ours (x.x.x.1-254) with something listening on port 80 or 443, checked in parallel.
fn scan() -> Vec<String> {
    let Some(me) = local_ip() else { return vec![] };
    let [a, b, c, _] = me.octets();
    let found = Arc::new(Mutex::new(Vec::<String>::new()));
    let hosts: Vec<u8> = (1..=254).filter(|h| *h != me.octets()[3]).collect();
    let threads: Vec<_> = hosts.chunks(8).map(|chunk| {
        let chunk = chunk.to_vec();
        let found = found.clone();
        std::thread::spawn(move || {
            for h in chunk {
                let ip = Ipv4Addr::new(a, b, c, h);
                let open = [80u16, 443].iter().any(|p| TcpStream::connect_timeout(&SocketAddr::from((ip, *p)), Duration::from_millis(300)).is_ok());
                if open { if let Ok(mut f) = found.lock() { f.push(ip.to_string()); } }
            }
        })
    }).collect();
    for t in threads { let _ = t.join(); }
    let v = found.lock().map(|f| f.clone()).unwrap_or_default();
    v
}

/// The lights the bridge has, with their current state (to put back later). Err(true) = our key was refused.
fn lights(a: &ureq::Agent, base: &str) -> Result<Vec<(String, Value)>, bool> {
    let r = a.get(&format!("{base}/lights")).call().map_err(|_| false)?;
    let v = r.into_json::<Value>().map_err(|_| false)?;
    if v[0]["error"]["type"].as_i64() == Some(1) { return Err(true); }
    Ok(v.as_object().map(|o| o.iter().filter(|(_, l)| l["state"]["reachable"].as_bool().unwrap_or(true)).map(|(id, l)| (id.clone(), l["state"].clone())).collect()).unwrap_or_default())
}

fn restore(a: &ureq::Agent, base: &str, before: &[(String, Value)]) {
    for (id, s) in before {
        let mut body = json!({"on": s["on"], "transitiontime": 10});
        if s["on"].as_bool() == Some(true) {
            body["bri"] = s["bri"].clone();
            match s["colormode"].as_str() {
                Some("xy") => body["xy"] = s["xy"].clone(),
                Some("ct") => body["ct"] = s["ct"].clone(),
                Some("hs") => { body["hue"] = s["hue"].clone(); body["sat"] = s["sat"].clone(); }
                _ => {}
            }
        }
        let _ = a.put(&format!("{base}/lights/{id}/state")).send_json(body);
    }
}

fn paint(a: &ureq::Agent, base: &str, ids: &[(String, Value)], x: f32, y: f32, bri: u8, tt: u32) {
    for (id, _) in ids {
        let _ = a.put(&format!("{base}/lights/{id}/state")).send_json(json!({"on": true, "xy": [x, y], "bri": bri, "transitiontime": tt}));
    }
}

/// The saved link: (base URL with the key, address, name).
fn linked() -> Option<(String, String, String)> {
    let s = saved();
    let (ip, user) = (s["ip"].as_str()?, s["user"].as_str()?);
    let scheme = s["scheme"].as_str().unwrap_or("http");
    Some((format!("{scheme}://{ip}/api/{user}"), ip.to_string(), s["name"].as_str().unwrap_or("Hue Bridge").to_string()))
}

// ---------------- The lights thread ----------------

fn search(a: &ureq::Agent, set: &dyn Fn(Phase, &str)) -> Option<(String, String, String, String)> {
    let s = saved();
    let mut tried: Vec<String> = vec![];
    let mut check = |ips: Vec<String>| -> Option<(String, String, String, String)> {
        for ip in ips {
            if tried.contains(&ip) { continue; }
            tried.push(ip.clone());
            if let Some((scheme, addr, name, id)) = verify(a, &ip) { return Some((addr, scheme, name, id)); }
        }
        None
    };
    let mut first: Vec<String> = vec![];
    if let Ok(ip) = std::env::var("HOLLOW_HUE_IP") { first.push(ip.trim().to_string()); }
    if let Some(ip) = s["ip"].as_str() { first.push(ip.to_string()); }
    set(Phase::Searching, "Looking for your Hue Bridge (1 of 4: where it was last time)...");
    if let Some(b) = check(first) { return Some(b); }
    set(Phase::Searching, "Looking for your Hue Bridge (2 of 4: asking your network, SSDP and mDNS)...");
    let (tx, rx) = channel();
    let t2 = tx.clone();
    crate::platform::spawn(move || { let _ = tx.send(ssdp()); });
    crate::platform::spawn(move || { let _ = t2.send(mdns()); });
    let mut local = vec![];
    for _ in 0..2 { if let Ok(v) = rx.recv_timeout(Duration::from_secs(5)) { local.extend(v); } }
    if let Some(b) = check(local) { return Some(b); }
    set(Phase::Searching, "Looking for your Hue Bridge (3 of 4: Philips' lookup, discovery.meethue.com)...");
    if let Some(b) = check(cloud()) { return Some(b); }
    set(Phase::Searching, "Looking for your Hue Bridge (4 of 4: checking every address on your network)...");
    check(scan())
}

fn run(rx: std::sync::mpsc::Receiver<Msg>, shared: Arc<Mutex<Shared>>) {
    let a = agent(2.0);
    let set = |p: Phase, t: &str| { if let Ok(mut s) = shared.lock() { s.phase = p; s.text = t.to_string(); } };
    if let Some((_, ip, name)) = linked() {
        // Linked before 6.2.1: the saved http address may only be a redirect now. Check where the bridge really answers.
        let s = saved();
        if let Some((scheme, addr, _, id)) = verify(&a, &ip) {
            if s["id"].as_str() == Some(&id) && (s["scheme"].as_str() != Some(&scheme) || addr != ip) {
                save(&json!({"ip": addr, "user": s["user"], "scheme": scheme, "name": s["name"], "id": id}));
            }
        }
        let ip = saved()["ip"].as_str().unwrap_or(&ip).to_string();
        set(Phase::Paired(ip.clone(), name.clone()), &format!("Linked to {name} ({ip}). Your lights follow the infection."));
    }
    // The bridge found last (waiting for the button + Enter): (address, http/https, name, id).
    let mut found: Option<(String, String, String, String)> = None;
    let mut look = Look::Normal;
    let mut before: Vec<(String, Value)> = vec![]; // the lights as they were, while the game has them
    loop {
        let msg = rx.recv_timeout(Duration::from_millis(250));
        let closing = matches!(msg, Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
        match msg {
            Ok(Msg::Search) => {
                found = None;
                match search(&a, &set) {
                    Some((ip, scheme, name, id)) => {
                        // Same bridge we already hold a key for (maybe at a new address): just carry on.
                        let s = saved();
                        if s["user"].as_str().is_some() && s["id"].as_str() == Some(&id) {
                            save(&json!({"ip": ip, "user": s["user"], "scheme": scheme, "name": name, "id": id}));
                            set(Phase::Paired(ip.clone(), name.clone()), &format!("Linked to {name} ({ip}). Your lights follow the infection."));
                        } else {
                            set(Phase::Found(ip.clone(), name.clone()), &format!("Found {name} at {ip}. Press the round button on top of it, then press Enter (or click here). Take as long as you like."));
                            found = Some((ip, scheme, name, id));
                        }
                    }
                    None => set(Phase::NotFound, "No Hue Bridge found. Is it plugged in and on the same network as this computer? Try again, or set HOLLOW_HUE_IP to its address."),
                }
                continue;
            }
            Ok(Msg::Link) => {
                let Some((ip, scheme, name, id)) = found.clone() else {
                    set(Phase::Idle, "Find the bridge first.");
                    continue;
                };
                set(Phase::Linking, &format!("Linking to {name}..."));
                let r = a.post(&format!("{scheme}://{ip}/api")).send_json(json!({"devicetype": "hollow_hours#game"}));
                let v = r.ok().and_then(|r| r.into_json::<Value>().ok()).unwrap_or(Value::Null);
                if let Some(u) = v[0]["success"]["username"].as_str() {
                    save(&json!({"ip": ip, "user": u, "scheme": scheme, "name": name, "id": id}));
                    set(Phase::Paired(ip.clone(), name.clone()), &format!("Linked to {name} ({ip}). Your lights will follow the infection."));
                    found = None;
                } else if v[0]["error"]["type"].as_i64() == Some(101) {
                    set(Phase::Found(ip.clone(), name.clone()), &format!("{name} says its button wasn't pressed. Press the round button on top of it, then Enter (or click) again. No hurry."));
                } else if v.is_null() {
                    set(Phase::Found(ip.clone(), name.clone()), &format!("{name} ({ip}) didn't answer. Press its button, then Enter (or click) to try again."));
                } else {
                    let why = v[0]["error"]["description"].as_str().unwrap_or("it said no").to_string();
                    set(Phase::Found(ip.clone(), name.clone()), &format!("{name}: {why}. Press its button, then Enter (or click) again."));
                }
                continue;
            }
            Ok(Msg::Forget) => {
                if let Some((base, _, _)) = linked() { if !before.is_empty() { restore(&a, &base, &before); before.clear(); } }
                let _ = std::fs::remove_file(file());
                found = None;
                set(Phase::Idle, "Forgot the bridge. Find it again to link.");
                continue;
            }
            Ok(Msg::Test) => {
                let Some((base, ip, name)) = linked() else { set(Phase::Idle, "Link a bridge first."); continue };
                match lights(&a, &base) {
                    Ok(ids) if !ids.is_empty() => {
                        let saved_state = if before.is_empty() { ids.clone() } else { before.clone() };
                        paint(&a, &base, &ids, 0.70, 0.29, 254, 1);
                        std::thread::sleep(Duration::from_millis(1800));
                        restore(&a, &base, &saved_state);
                        set(Phase::Paired(ip.clone(), name.clone()), &format!("Test: {} lights on {name} went blood red, and back.", ids.len()));
                    }
                    Ok(_) => set(Phase::Paired(ip.clone(), name.clone()), &format!("{name} has no lights that are reachable right now.")),
                    Err(true) => { let _ = std::fs::remove_file(file()); set(Phase::Idle, "The bridge doesn't know the game any more. Find it and link again."); }
                    Err(false) => set(Phase::Paired(ip.clone(), name.clone()), &format!("{name} didn't answer. Try Find my bridge again.")),
                }
                continue;
            }
            Ok(Msg::Look(l)) => look = l,
            Err(_) => {}
        }
        let Some((base, _, _)) = linked() else {
            if closing { return; }
            continue;
        };
        if look == Look::Normal {
            if !before.is_empty() { restore(&a, &base, &before); before.clear(); }
            if closing { return; }
            continue;
        }
        if before.is_empty() {
            match lights(&a, &base) {
                Ok(v) => before = v,
                Err(true) => { let _ = std::fs::remove_file(file()); set(Phase::Idle, "The bridge doesn't know the game any more. Settings → Hue lights: find it and link again."); continue; }
                Err(false) => continue,
            }
        }
        // Send only when the look changes (each step greener is a change).
        if !matches!(msg, Ok(Msg::Look(_))) { continue; }
        let (x, y, bri) = colour(look);
        paint(&a, &base, &before, x, y, bri, match look { Look::BloodRed | Look::Scare => 0, Look::Blackout | Look::Sleep | Look::Dawn => 20, _ => 15 });
    }
}

impl Hue {
    pub fn new() -> Hue {
        Hue { tx: None, last: None, was_on: false, shown: String::new(), shared: Arc::new(Mutex::new(Shared::default())), changed: None }
    }

    /// Linked already (a key is saved)?
    pub fn paired() -> bool { saved()["user"].as_str().is_some() }

    fn send(&mut self, m: Msg) {
        if self.tx.is_none() {
            let (tx, rx) = channel::<Msg>();
            let shared = self.shared.clone();
            crate::platform::service(move || run(rx, shared));
            self.tx = Some(tx);
        }
        if let Some(tx) = &self.tx { let _ = tx.send(m); }
    }

    /// Look for the bridge on the network (the Hue tab's "Find my bridge").
    pub fn search(&mut self) { self.send(Msg::Search); }
    /// You pressed the bridge's button, then Enter or a click: ask it for a key.
    pub fn link(&mut self) { self.send(Msg::Link); }
    pub fn forget(&mut self) { self.send(Msg::Forget); }
    pub fn test(&mut self) { self.send(Msg::Test); }

    /// What the lights are showing right now.
    pub fn now(&self) -> Look { if self.was_on { self.last.unwrap_or(Look::Normal) } else { Look::Normal } }

    /// Where pairing is and what to tell you.
    pub fn info(&self) -> (Phase, String) {
        let s = self.shared.lock();
        match s {
            Ok(s) if s.text.is_empty() && Hue::paired() => {
                let n = saved()["name"].as_str().unwrap_or("Hue Bridge").to_string();
                (Phase::Paired(String::new(), n.clone()), format!("Linked to {n}."))
            }
            Ok(s) => (s.phase.clone(), s.text.clone()),
            Err(_) => (Phase::Idle, String::new()),
        }
    }

    /// Turned on in Settings: start looking right away if there's no key yet.
    pub fn enable(&mut self) {
        self.last = None;
        if !Hue::paired() && !matches!(self.info().0, Phase::Searching | Phase::Found(..) | Phase::Linking) { self.search(); }
    }

    /// Every frame: tell the lights thread when the look changes. Returns a message for the log when there's news.
    pub fn frame(&mut self, on: bool, l: Look) -> Option<String> {
        if on && !self.was_on { self.enable(); }
        self.was_on = on;
        let l = if on { l } else { Look::Normal };
        // Going back to normal (menus, quitting) is never held back; anything else waits out the last change.
        // (A jumpscare is one single hit, never repeated: it doesn't wait, or it would come too late.)
        let held = l != Look::Normal && l != Look::Scare && self.changed.is_some_and(|t| t.elapsed() < HOLD);
        if self.last != Some(l) && !held {
            self.last = Some(l);
            self.changed = Some(Instant::now());
            if !(self.tx.is_none() && l == Look::Normal) { self.send(Msg::Look(l)); }
        }
        let now = self.info().1;
        if now != self.shown { self.shown = now.clone(); if !now.is_empty() { return Some(format!("Hue: {now}")); } }
        None
    }

    /// The game is closing: put the lights back before it goes.
    pub fn shutdown(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(Msg::Look(Look::Normal));
            drop(tx);
            std::thread::sleep(Duration::from_millis(600));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lights_follow_the_infection() {
        assert_eq!(look(false, true, 0.9, false, 7, 7), Look::Normal, "menus: lights left alone");
        assert_eq!(look(true, false, 0.9, false, 7, 7), Look::Normal, "normal mode: no infection");
        assert_eq!(look(true, true, 0.0, false, 7, 2), Look::Normal);
        assert_eq!(look(true, true, 0.2, false, 7, 2), Look::KindaGreen(1), "a bit infected: kinda green");
        assert_eq!(look(true, true, 0.7, false, 7, 2), Look::KindaGreen(3), "more infected: greener");
        assert_eq!(look(true, true, 1.0, false, 7, 2), Look::Green, "fully infected: full green");
        assert_eq!(look(true, true, 0.1, true, 7, 2), Look::Green, "your body walking off: full green");
        assert_eq!(look(true, true, 0.0, false, 7, 7), Look::BloodRed, "every AI corrupted");
        assert_eq!(look(true, true, 1.0, true, 7, 7), Look::BloodRed, "blood red wins over green");
        assert_eq!(colour(Look::BloodRed).2, 254, "blood red is full brightness");
        // 8.x: colours to xy: red is red, green is green, white is in the middle.
        let (rx, _) = xy_of(1.0, 0.0, 0.0);
        let (_, gy) = xy_of(0.0, 1.0, 0.0);
        let (wx, wy) = xy_of(1.0, 1.0, 1.0);
        assert!(rx > 0.6 && gy > 0.55 && (wx - 0.3127).abs() < 0.01 && (wy - 0.329).abs() < 0.01);
        assert_eq!(colour(Look::Green), (0.17, 0.70, 254), "full green: pure and full brightness");
        let (a, b) = (colour(Look::KindaGreen(1)), colour(Look::KindaGreen(4)));
        assert!(a.2 < b.2 && b.2 < 254 && a.1 < b.1, "kinda green gets greener and brighter, but never full");
    }

    /// A fake bridge on this computer: found by its address, the button "not pressed" first, then linked on the
    /// next Enter. No time limit between the two.
    #[test]
    fn finds_a_bridge_and_links_only_when_asked() {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let pressed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let p2 = pressed.clone();
        crate::platform::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let body = if req.starts_with("GET /api/config") {
                    r#"{"name":"Test Bridge","bridgeid":"ABC123","modelid":"BSB002"}"#.to_string()
                } else if req.starts_with("POST /api") {
                    if p2.load(std::sync::atomic::Ordering::SeqCst) { r#"[{"success":{"username":"key42"}}]"#.into() }
                    else { r#"[{"error":{"type":101,"address":"","description":"link button not pressed"}}]"#.into() }
                } else { "{}".into() };
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
            }
        });
        let a = agent(10.0); // roomy: other tests (real Claude calls) can load the machine
        let ip = format!("127.0.0.1:{port}");
        let (scheme, addr, name, id) = verify(&a, &ip).expect("the fake bridge is a bridge");
        assert_eq!((scheme.as_str(), addr.as_str(), name.as_str(), id.as_str()), ("http", ip.as_str(), "Test Bridge", "abc123"));
        assert!(verify(&agent(0.5), "127.0.0.1:1").is_none(), "nothing there: not a bridge");
        let ask = || a.post(&format!("http://{ip}/api")).send_json(json!({"devicetype": "hollow_hours#game"})).unwrap().into_json::<Value>().unwrap();
        assert_eq!(ask()[0]["error"]["type"].as_i64(), Some(101), "button not pressed yet");
        std::thread::sleep(Duration::from_millis(50));
        pressed.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(ask()[0]["success"]["username"].as_str(), Some("key42"));
    }

    /// Newer bridges answer plain http with a redirect to their real address. Finding it (a GET) follows the
    /// redirect, so the game must save where it ended up: linking (POST) and the lights (PUT) don't follow redirects.
    #[test]
    fn a_bridge_that_redirects_still_links_and_lights() {
        use std::io::{Read, Write};
        let real = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let real_port = real.local_addr().unwrap().port();
        let got_put = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let g2 = got_put.clone();
        crate::platform::spawn(move || {
            for s in real.incoming() {
                let Ok(mut s) = s else { continue };
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let body = if req.starts_with("GET /api/config") { r#"{"name":"New Bridge","bridgeid":"DEF456"}"#.to_string() }
                    else if req.starts_with("POST /api") { r#"[{"success":{"username":"key77"}}]"#.into() }
                    else if req.starts_with("GET /api/key77/lights") { r#"{"1":{"state":{"on":true,"bri":100,"reachable":true}}}"#.into() }
                    else if req.starts_with("PUT /api/key77/lights/1/state") { g2.store(true, std::sync::atomic::Ordering::SeqCst); "[]".into() }
                    else { "{}".into() };
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
            }
        });
        let front = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let front_port = front.local_addr().unwrap().port();
        crate::platform::spawn(move || {
            for s in front.incoming() {
                let Ok(mut s) = s else { continue };
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                let _ = write!(s, "HTTP/1.1 308 Permanent Redirect\r\nLocation: http://127.0.0.1:{real_port}{path}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            }
        });
        let a = agent(2.0);
        let old_way = a.post(&format!("http://127.0.0.1:{front_port}/api")).send_json(json!({"devicetype": "hollow_hours#game"}))
            .ok().and_then(|r| r.into_json::<Value>().ok());
        assert!(old_way.map_or(true, |v| v[0]["success"].is_null()), "the bug: linking through the redirect fails");
        let (scheme, addr, name, id) = verify(&a, &format!("127.0.0.1:{front_port}")).expect("found through the redirect");
        assert_eq!((name.as_str(), id.as_str()), ("New Bridge", "def456"));
        assert_eq!(addr, format!("127.0.0.1:{real_port}"), "saves where the bridge really is");
        let v: Value = a.post(&format!("{scheme}://{addr}/api")).send_json(json!({"devicetype": "hollow_hours#game"})).unwrap().into_json().unwrap();
        assert_eq!(v[0]["success"]["username"].as_str(), Some("key77"), "linking works");
        let base = format!("{scheme}://{addr}/api/key77");
        let ids = lights(&a, &base).expect("the lights answer");
        paint(&a, &base, &ids, 0.7, 0.29, 254, 1);
        assert!(got_put.load(std::sync::atomic::Ordering::SeqCst), "the light really changed");
    }
}

