use crate::config::Config;
use crate::console::Console;
use crate::telnet::TelnetClient;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::crypto::aws_lc_rs::default_provider;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, DEFAULT_VERSIONS, RootCertStore};

pub async fn network_task(
    config: Config,
    console: Console,
    mut commands: UnboundedReceiver<String>,
    login_rx: oneshot::Receiver<(String, String)>,
) {
    let Ok((user, pass)) = login_rx.await else {
        return; // window closed before logging in
    };

    console.print(&format!(
        "Connecting to {}:{}...\n",
        config.host, config.port
    ));

    match run(&config, &user, &pass, &console, &mut commands).await {
        Ok(()) => console.print("\n[Connection closed]\n"),
        Err(e) => console.print(&format!("\n[Error: {e}]\n")),
    }
}

async fn run(
    config: &Config,
    user: &String,
    pass: &String,
    console: &Console,
    commands: &mut UnboundedReceiver<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // TLS config using the standard public CA roots
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let client_config = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(DEFAULT_VERSIONS)
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(client_config));

    // TCP, then TLS handshake
    let tcp = TcpStream::connect((config.host.as_str(), config.port)).await?;
    let domain = ServerName::try_from(config.host.clone())?;
    let mut stream = connector.connect(domain, tcp).await?;
    console.print("[TLS established]\n");

    stream
        .write_all(format!("connect {user} {pass}\r\n").as_bytes())
        .await?;

    let mut telnet = TelnetClient::new();
    let mut buf = [0u8; 4096];
    let mut pending: Vec<u8> = Vec::new(); // bytes of a UTF-8 char split across reads

    loop {
        tokio::select! {
            // Data from the server
            n = stream.read(&mut buf) => {
                let n = n?;
                if n == 0 {
                    return Ok(()); // server closed the connection
                }

                let (mut text, mut replies) = (Vec::new(), Vec::new());
                telnet.feed(&buf[..n], &mut text, &mut replies);

                // Answer option negotiation (we decline everything)
                if !replies.is_empty() {
                    stream.write_all(&replies).await?;
                }

                pending.extend_from_slice(&text);
                let decoded = drain_utf8(&mut pending);
                if !decoded.is_empty() {
                    console.print(&decoded);
                }
            }
            // A command submitted from the UI
            line = commands.recv() => {
                let Some(line) = line else {
                    return Ok(()); // UI side dropped; nothing more to do
                };

                // Double any literal 0xFF so it isn't read as a telnet IAC
                let mut out = Vec::with_capacity(line.len() + 2);
                for &b in line.as_bytes() {
                    out.push(b);
                    if b == 255 {
                        out.push(255);
                    }
                }
                out.extend_from_slice(b"\r\n");

                stream.write_all(&out).await?;
            }
        }
    }
}

/// Decode as much of `pending` as is valid UTF-8, keeping an incomplete
/// trailing character for the next read. Genuinely invalid bytes become U+FFFD.
fn drain_utf8(pending: &mut Vec<u8>) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(pending) {
            Ok(s) => {
                out.push_str(s);
                pending.clear();
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                out.push_str(std::str::from_utf8(&pending[..valid]).unwrap());
                match e.error_len() {
                    Some(bad) => {
                        out.push('\u{FFFD}');
                        pending.drain(..valid + bad);
                    }
                    None => {
                        pending.drain(..valid); // incomplete tail: keep for later
                        break;
                    }
                }
            }
        }
    }
    out
}
