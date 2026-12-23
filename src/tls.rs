//! Secure connections (the website, multiplayer, updates, AI) trust two sets of certificates: the public list built
//! into the game, and the ones this computer trusts. The second set matters on school, office and cloud networks that
//! inspect traffic with their own certificate: browsers and curl accept it, so the game should too. Every connection is
//! still checked; nothing here turns checking off.

use std::net::TcpStream;
use std::sync::{Arc, OnceLock};

pub fn config() -> Arc<rustls::ClientConfig> {
    static C: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    C.get_or_init(|| {
        let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        // Honours SSL_CERT_FILE / SSL_CERT_DIR too. Unreadable or odd certificates are skipped.
        #[cfg(not(target_arch = "wasm32"))]
        for c in rustls_native_certs::load_native_certs().certs { let _ = roots.add(c); }
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        Arc::new(rustls::ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions()
            .expect("ring supports the default TLS versions").with_root_certificates(roots).with_no_client_auth())
    }).clone()
}

/// An HTTP client builder that uses these certificates (add timeouts etc., then `.build()`).
pub fn builder() -> ureq::AgentBuilder { ureq::AgentBuilder::new().tls_config(config()) }

fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| builder().build())
}

pub fn get(url: &str) -> ureq::Request { agent().get(url) }
pub fn post(url: &str) -> ureq::Request { agent().post(url) }

pub type Ws = tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>;

/// Like `tungstenite::connect`, with these certificates.
pub fn ws_connect(req: tungstenite::handshake::client::Request) -> Result<(Ws, tungstenite::handshake::client::Response), tungstenite::Error> {
    let uri = req.uri();
    let host = uri.host().ok_or(tungstenite::Error::Url(tungstenite::error::UrlError::NoHostName))?.trim_matches(['[', ']']).to_string();
    let port = uri.port_u16().unwrap_or(if uri.scheme_str() == Some("wss") { 443 } else { 80 });
    let stream = TcpStream::connect((host.as_str(), port))?;
    let _ = stream.set_nodelay(true);
    tungstenite::client_tls_with_config(req, stream, None, Some(tungstenite::Connector::Rustls(config()))).map_err(|e| match e {
        tungstenite::HandshakeError::Failure(e) => e,
        tungstenite::HandshakeError::Interrupted(_) => tungstenite::Error::Io(std::io::ErrorKind::WouldBlock.into()),
    })
}
