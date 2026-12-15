// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `--websso-redirect-test` (test-harness builds; TASK-0773, Codex P1):
//! the identity broker's credential header goes to
//! https://login.microsoftonline.com and nowhere else, redirects included.
//!
//! Two local servers stand in for the web: one HTTPS (a self-signed
//! certificate) for every https host, one plain HTTP. Chromium is pointed
//! at them by its own host mapping (`--host-resolver-rules`, added to
//! QTWEBENGINE_CHROMIUM_FLAGS before Qt WebEngine starts, with
//! `--ignore-certificate-errors` for the certificate), so the real sign-in
//! plugin (libost-websso.so) and Qt WebEngine's real redirect handling run
//! against requests the servers record. qml/WebSsoRedirectTest.qml loads
//! the pages and judges what the servers saw (`hits_json`).
//!
//! The sign-in host answers /start/<case> with a redirect: off-origin
//! (https://capture.test), an http:// downgrade, the same host (allowed),
//! and a lookalike host; lookalike hosts are also loaded directly.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use openssl::asn1::Asn1Time;
use openssl::bn::{BigNum, MsbOption};
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::PKey;
use openssl::ssl::{SslAcceptor, SslMethod};
use openssl::x509::extension::SubjectAlternativeName;
use openssl::x509::{X509, X509NameBuilder};

/// The argument that runs it.
pub(crate) const FLAG: &str = "--websso-redirect-test";

/// The hosts mapped to the HTTPS server, and the one plain-HTTP host.
const HTTPS_HOSTS: [&str; 4] = [
    "login.microsoftonline.com",
    "capture.test",
    "login.microsoftonline.com.attacker.test",
    "xlogin.microsoftonline.com",
];
const HTTP_HOST: &str = "login.microsoftonline.com";

/// One request a server saw: how it came, where to, and the credential
/// header's value if it had one.
#[derive(serde::Serialize, Clone)]
struct Hit {
    scheme: &'static str,
    host: String,
    path: String,
    credential: Option<String>,
}

static HITS: Mutex<Vec<Hit>> = Mutex::new(Vec::new());

/// The servers' sockets, bound before Qt WebEngine starts.
pub(crate) struct Servers {
    https: TcpListener,
    http: TcpListener,
}

/// The sockets, and the Chromium switches that send the hosts to them.
pub(crate) fn bind() -> std::io::Result<(Servers, String)> {
    let https = TcpListener::bind("127.0.0.1:0")?;
    let http = TcpListener::bind("127.0.0.1:0")?;
    let (tls_port, http_port) = (https.local_addr()?.port(), http.local_addr()?.port());
    let mut rules: Vec<String> = HTTPS_HOSTS
        .iter()
        .map(|h| format!("MAP {h}:443 127.0.0.1:{tls_port}"))
        .collect();
    rules.push(format!("MAP {HTTP_HOST}:80 127.0.0.1:{http_port}"));
    let flags = format!(
        "--host-resolver-rules={} --ignore-certificate-errors",
        rules.join(",")
    );
    Ok((Servers { https, http }, flags))
}

/// Serve both, each connection on a thread of its own, for the run.
pub(crate) fn serve(servers: Servers) {
    let acceptor = match acceptor() {
        Ok(a) => Arc::new(a),
        Err(e) => {
            eprintln!("WEBSSOREDIRECT FAIL no TLS server: {e}");
            return;
        }
    };
    let Servers { https, http } = servers;
    std::thread::spawn(move || {
        for stream in https.incoming().flatten() {
            let acceptor = Arc::clone(&acceptor);
            std::thread::spawn(move || {
                if let Ok(mut tls) = acceptor.accept(stream) {
                    answer(&mut tls, "https");
                }
            });
        }
    });
    std::thread::spawn(move || {
        for stream in http.incoming().flatten() {
            std::thread::spawn(move || {
                let mut stream: TcpStream = stream;
                answer(&mut stream, "http");
            });
        }
    });
}

/// What the servers saw, in order (JSON).
pub(crate) fn hits_json() -> String {
    let hits = HITS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    serde_json::to_string(&hits).unwrap_or_else(|_| "[]".to_string())
}

fn acceptor() -> Result<SslAcceptor, openssl::error::ErrorStack> {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?;
    let key = PKey::from_ec_key(EcKey::generate(&group)?)?;
    let mut name = X509NameBuilder::new()?;
    name.append_entry_by_nid(Nid::COMMONNAME, HTTPS_HOSTS[0])?;
    let name = name.build();
    let mut cert = X509::builder()?;
    cert.set_version(2)?;
    let mut serial = BigNum::new()?;
    serial.rand(64, MsbOption::MAYBE_ZERO, false)?;
    let serial = serial.to_asn1_integer()?;
    cert.set_serial_number(&serial)?;
    cert.set_subject_name(&name)?;
    cert.set_issuer_name(&name)?;
    cert.set_pubkey(&key)?;
    let (from, until) = (Asn1Time::days_from_now(0)?, Asn1Time::days_from_now(1)?);
    cert.set_not_before(&from)?;
    cert.set_not_after(&until)?;
    let mut san = SubjectAlternativeName::new();
    for host in HTTPS_HOSTS {
        san.dns(host);
    }
    let san = san.build(&cert.x509v3_context(None, None))?;
    cert.append_extension(san)?;
    cert.sign(&key, MessageDigest::sha256())?;
    let cert = cert.build();
    let mut acceptor = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls())?;
    acceptor.set_private_key(&key)?;
    acceptor.set_certificate(&cert)?;
    Ok(acceptor.build())
}

/// Read one request, record it, answer it (then close).
fn answer(stream: &mut (impl Read + Write), scheme: &'static str) {
    let mut head = Vec::new();
    let mut buf = [0u8; 4096];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") && head.len() < 64 * 1024 {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => head.extend_from_slice(&buf[..n]),
        }
    }
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split("\r\n");
    let path = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or_default()
        .to_string();
    let (mut host, mut credential) = (String::new(), None);
    for line in lines {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_string());
        if k == "host" {
            host = v.split(':').next().unwrap_or_default().to_ascii_lowercase();
        } else if k == "x-ms-refreshtokencredential" {
            credential = Some(v);
        }
    }
    HITS.lock().unwrap_or_else(|e| e.into_inner()).push(Hit {
        scheme,
        host,
        path: path.clone(),
        credential,
    });
    let location = match path.as_str() {
        "/start/offorigin" => Some("https://capture.test/landing/offorigin"),
        "/start/downgrade" => Some("http://login.microsoftonline.com/landing/downgrade"),
        "/start/same" => Some("https://login.microsoftonline.com/landing/same"),
        "/start/lookalike" => {
            Some("https://login.microsoftonline.com.attacker.test/landing/redirect-lookalike")
        }
        _ => None,
    };
    let reply = match location {
        Some(to) => format!(
            "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ),
        None => {
            let body = "<!doctype html><title>landed</title><p>landed</p>";
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
        }
    };
    let _ = stream.write_all(reply.as_bytes());
    let _ = stream.flush();
}
