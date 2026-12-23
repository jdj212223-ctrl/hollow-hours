//! 8.2.1: localhost servers. The game hosts a room on this computer (no website, no Node.js, no account needed):
//! title > Online > "Host on this computer". Friends on the same Wi-Fi join by typing this computer's address
//! (the game shows it, like 192.168.1.23) in Play online. Same room protocol as the official server.
//! It only ever lets in this computer and your own network (private addresses); anyone from the internet is refused,
//! even if a router forwards the port. Up to 8 players. Names aren't checked: it's your own network.

use serde_json::{json, Value};
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PORT: u16 = 7328;
const MAX: usize = 8;

static RUNNING: AtomicBool = AtomicBool::new(false);

struct Player { id: String, joined: u64, tx: Sender<String> }

#[derive(Default)]
struct Hub { players: Vec<Player>, order: u64, save: Option<Value> }

impl Hub {
    fn host(&self) -> Option<String> { self.players.iter().min_by_key(|p| p.joined).map(|p| p.id.clone()) }
    fn broadcast(&self, msg: &Value, except: &str) {
        let t = msg.to_string();
        for p in self.players.iter().filter(|p| p.id != except) { let _ = p.tx.send(t.clone()); }
    }
}

/// Is this address someone on your own network (or this computer)?
pub fn local_peer(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
        IpAddr::V6(v) => v.is_loopback() || (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80
            || v.to_ipv4_mapped().is_some_and(|m| m.is_loopback() || m.is_private()),
    }
}

/// This computer's address on your network (what friends type), if it can tell. Nothing is sent anywhere.
pub fn lan_ip() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.168.255.255:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then(|| ip.to_string())
}

pub fn running() -> bool { RUNNING.load(Ordering::SeqCst) }

/// Starts the server (once). Err if the port is taken (another copy of the game is already hosting).
pub fn start() -> Result<(), String> {
    if running() { return Ok(()); }
    let listener = TcpListener::bind(("0.0.0.0", PORT)).map_err(|e| format!("port {PORT} is busy ({e})"))?;
    RUNNING.store(true, Ordering::SeqCst);
    let hub = Arc::new(Mutex::new(Hub::default()));
    crate::platform::spawn(move || {
        for stream in listener.incoming().flatten() {
            if !running() { break; }
            let ok = stream.peer_addr().map(|a| local_peer(a.ip())).unwrap_or(false);
            if !ok { let _ = stream.shutdown(std::net::Shutdown::Both); continue; }
            let hub = hub.clone();
            crate::platform::spawn(move || serve(stream, hub));
        }
    });
    Ok(())
}

/// Stops taking new players (the ones in the room are let go when they leave).
pub fn stop() {
    if RUNNING.swap(false, Ordering::SeqCst) {
        // Wake the accept loop so it sees it's over.
        let _ = TcpStream::connect(("127.0.0.1", PORT));
    }
}

fn serve(stream: TcpStream, hub: Arc<Mutex<Hub>>) {
    let mut name = String::new();
    let cb = |req: &tungstenite::handshake::server::Request, resp| {
        let a = req.headers().get("authorization").and_then(|v| v.to_str().ok()).unwrap_or("");
        name = a.strip_prefix("Local ").unwrap_or("Player").chars().filter(|c| c.is_alphanumeric() || " ._-".contains(*c)).take(16).collect();
        Ok(resp)
    };
    let Ok(mut ws) = tungstenite::accept_hdr(stream, cb) else { return };
    if name.is_empty() { name = "Player".into(); }
    let _ = ws.get_mut().set_read_timeout(Some(Duration::from_millis(20)));
    let (tx, rx) = channel::<String>();
    let id: String = (0..8).map(|_| char::from(b"abcdefghijkmnpqrstuvwxyz23456789"[macroquad::rand::gen_range(0, 32)])).collect();
    {
        let mut h = hub.lock().unwrap();
        if h.players.len() >= MAX { let _ = ws.close(None); return; }
        h.order += 1;
        let joined = h.order;
        h.players.push(Player { id: id.clone(), joined, tx });
        let host = h.host();
        let save = if host.as_deref() == Some(&id) { h.save.clone() } else { None };
        let _ = ws.send(tungstenite::Message::Text(json!({"t": "hello", "you": id, "host": host, "players": h.players.len(), "name": "Local server", "mods": [], "save": save}).to_string()));
        h.broadcast(&json!({"t": "host", "host": host, "players": h.players.len()}), &id);
    }
    loop {
        loop {
            match rx.try_recv() {
                Ok(m) => if ws.send(tungstenite::Message::Text(m)).is_err() { return leave(&hub, &id) },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return leave(&hub, &id),
            }
        }
        match ws.read() {
            Ok(tungstenite::Message::Text(t)) => {
                if t.len() > 16384 { continue; }
                let Ok(mut msg) = serde_json::from_str::<Value>(&t) else { continue };
                let h = hub.lock().unwrap();
                let is_host = h.host().as_deref() == Some(&id);
                match msg["t"].as_str() {
                    Some("ping") => { drop(h); let _ = ws.send(tungstenite::Message::Text("{\"t\":\"pong\"}".into())); continue; }
                    Some("save") => { drop(h); if is_host && msg["w"].is_object() { hub.lock().unwrap().save = Some(msg["w"].clone()); } continue; }
                    Some("world") if !is_host => continue,
                    Some("announce") | Some("muted") => continue,
                    _ => {}
                }
                msg["from"] = json!(id);
                if msg["t"] == "state" { msg["name"] = json!(name); }
                h.broadcast(&msg, &id);
            }
            Ok(tungstenite::Message::Close(_)) => return leave(&hub, &id),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => return leave(&hub, &id),
        }
    }
}

fn leave(hub: &Arc<Mutex<Hub>>, id: &str) {
    let mut h = hub.lock().unwrap();
    h.players.retain(|p| p.id != id);
    let host = h.host();
    h.broadcast(&json!({"t": "left", "from": id, "host": host, "players": h.players.len()}), "");
}

/// "localhost", "192.168.1.23", "192.168.1.23:7328", "local": the address to join, as ws://host:port (None: not a local address).
pub fn address(typed: &str) -> Option<String> {
    let t = typed.trim().trim_start_matches("ws://").trim_end_matches('/');
    if t.eq_ignore_ascii_case("local") || t.eq_ignore_ascii_case("localhost") { return Some(format!("ws://127.0.0.1:{PORT}")); }
    let (host, port) = match t.rsplit_once(':') { Some((h, p)) if p.parse::<u16>().is_ok() => (h, p.parse::<u16>().unwrap()), _ => (t, PORT) };
    let host = if host.eq_ignore_ascii_case("localhost") { "127.0.0.1" } else { host };
    let ip: IpAddr = host.parse().ok()?;
    local_peer(ip).then(|| format!("ws://{ip}:{port}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_your_own_network_gets_in() {
        for ok in ["127.0.0.1", "192.168.1.23", "10.0.0.7", "172.20.1.1", "::1"] { assert!(local_peer(ok.parse().unwrap()), "{ok}"); }
        for no in ["8.8.8.8", "1.1.1.1", "172.32.0.1", "2001:4860::8888"] { assert!(!local_peer(no.parse().unwrap()), "{no}"); }
        assert_eq!(address("localhost").as_deref(), Some("ws://127.0.0.1:7328"));
        assert_eq!(address("192.168.1.23").as_deref(), Some("ws://192.168.1.23:7328"));
        assert_eq!(address("192.168.1.23:9000").as_deref(), Some("ws://192.168.1.23:9000"));
        assert_eq!(address("officialsmp"), None);
        assert_eq!(address("8.8.8.8"), None);
    }

    #[test]
    fn two_players_meet_on_a_local_server() {
        start().unwrap();
        let connect = |name: &str| {
            let mut req = tungstenite::client::IntoClientRequest::into_client_request(format!("ws://127.0.0.1:{PORT}/room/LOCAL")).unwrap();
            req.headers_mut().insert("Authorization", format!("Local {name}").parse().unwrap());
            tungstenite::connect(req).unwrap().0
        };
        let mut a = connect("Alice");
        let hello: Value = serde_json::from_str(&a.read().unwrap().into_text().unwrap()).unwrap();
        assert_eq!(hello["t"], "hello");
        assert_eq!(hello["host"], hello["you"], "the first one in hosts");
        let mut b = connect("Bob");
        let _ = b.read().unwrap(); // b's hello
        let host_msg: Value = serde_json::from_str(&a.read().unwrap().into_text().unwrap()).unwrap();
        assert_eq!(host_msg["players"], 2);
        b.send(tungstenite::Message::Text(json!({"t": "state", "x": 3.0, "name": "Mallory"}).to_string())).unwrap();
        let got: Value = serde_json::from_str(&a.read().unwrap().into_text().unwrap()).unwrap();
        assert_eq!(got["t"], "state");
        assert_eq!(got["name"], "Bob", "the name comes from the connection, not the message");
        stop();
    }
}
