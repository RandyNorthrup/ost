// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `--websso-redirect-test` (test-harness builds; TASK-0773, Codex P1):
//! the identity broker's credential (its PRT SSO cookie) goes to
//! https://login.microsoftonline.com and nowhere else, redirects included.
//!
//! Local servers stand in for the web: a proxy that Chromium sends every
//! request through (`--proxy-server`, added to QTWEBENGINE_CHROMIUM_FLAGS
//! before Qt WebEngine starts; Qt splits those flags on spaces, so a host
//! mapping can't be given there), which answers plain http itself and
//! tunnels every https host to one HTTPS server (a self-signed certificate:
//! `--ignore-certificate-errors`). So the real sign-in plugin
//! (libost-websso.so) and Qt WebEngine's real redirect handling run against
//! requests the servers record by their Host. qml/WebSsoRedirectTest.qml
//! loads the pages and judges what the servers saw (`hits_json`).
//!
//! The sign-in host answers /start/<case> with a redirect: off-origin
//! (https://capture.test), an http:// downgrade on the same host (which
//! Chromium's HSTS preload upgrades to https), an http:// downgrade off the
//! host, the same host (allowed), and a lookalike host; lookalike hosts
//! and plain http are also loaded directly.
//!
//! The same for SharePoint's cookie (issue #402, src/sp_session.rs): it goes
//! to its own host only, and signing out takes it out.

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

/// The hosts the HTTPS server's certificate names (any host is tunnelled
/// to it; the certificate's errors are ignored for the test).
const HTTPS_HOSTS: [&str; 7] = [
    "login.microsoftonline.com",
    "capture.test",
    "login.microsoftonline.com.attacker.test",
    "xlogin.microsoftonline.com",
    "contoso.sharepoint.com",
    "contoso-my.sharepoint.com",
    "contoso.sharepoint.com.attacker.test",
];

/// One request a server saw: how it came, where to, the credential
/// header's value if it had one, and SharePoint's cookie's.
#[derive(serde::Serialize, Clone)]
struct Hit {
    scheme: &'static str,
    host: String,
    path: String,
    credential: Option<String>,
    site: Option<String>,
}

static HITS: Mutex<Vec<Hit>> = Mutex::new(Vec::new());

/// The servers' sockets, bound before Qt WebEngine starts.
pub(crate) struct Servers {
    https: TcpListener,
    proxy: TcpListener,
}

/// The sockets, and the Chromium switches that send every request to them
/// (no spaces inside a switch: Qt splits the flags on them).
pub(crate) fn bind() -> std::io::Result<(Servers, String)> {
    let https = TcpListener::bind("127.0.0.1:0")?;
    let proxy = TcpListener::bind("127.0.0.1:0")?;
    let flags = format!(
        "--proxy-server=http://127.0.0.1:{} --ignore-certificate-errors",
        proxy.local_addr()?.port()
    );
    Ok((Servers { https, proxy }, flags))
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
    let Servers { https, proxy } = servers;
    let Ok(tls_addr) = https.local_addr() else {
        return;
    };
    std::thread::spawn(move || {
        for stream in https.incoming().flatten() {
            let acceptor = Arc::clone(&acceptor);
            std::thread::spawn(move || {
                if let Ok(mut tls) = acceptor.accept(stream)
                    && let Some(head) = read_head(&mut tls)
                {
                    answer(&mut tls, &head, "https");
                }
            });
        }
    });
    std::thread::spawn(move || {
        for stream in proxy.incoming().flatten() {
            std::thread::spawn(move || through_proxy(stream, tls_addr));
        }
    });
}

/// One proxy connection: an https host's CONNECT is tunnelled to the
/// HTTPS server (whatever the host); a plain http request is answered here.
fn through_proxy(mut client: TcpStream, tls: std::net::SocketAddr) {
    let Some(head) = read_head(&mut client) else {
        return;
    };
    if !head.starts_with("CONNECT ") {
        answer(&mut client, &head, "http");
        return;
    }
    let Ok(upstream) = TcpStream::connect(tls) else {
        return;
    };
    if client
        .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .is_err()
    {
        return;
    }
    let (Ok(mut from_client), Ok(mut to_upstream)) = (client.try_clone(), upstream.try_clone())
    else {
        return;
    };
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut from_client, &mut to_upstream);
        let _ = to_upstream.shutdown(std::net::Shutdown::Write);
    });
    let (mut from_upstream, mut to_client) = (upstream, client);
    let _ = std::io::copy(&mut from_upstream, &mut to_client);
    let _ = to_client.shutdown(std::net::Shutdown::Write);
}

/// A request's head (up to the blank line), or None.
fn read_head(stream: &mut impl Read) -> Option<String> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 64 * 1024 {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => return None,
        }
    }
    Some(String::from_utf8_lossy(&head).into_owned())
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

/// The cookie `name`'s value in a Cookie header's `line`.
fn cookie(line: &str, name: &str) -> Option<String> {
    line.split(';').find_map(|c| {
        let (n, value) = c.trim().split_once('=')?;
        n.eq_ignore_ascii_case(name).then(|| value.to_string())
    })
}

/// Record one request (its head) and answer it (then close).
fn answer(stream: &mut impl Write, head: &str, scheme: &'static str) {
    let mut lines = head.split("\r\n");
    // (Through the proxy a plain request names its whole address.)
    let target = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or_default();
    let path = match target.strip_prefix("http://") {
        Some(rest) => rest.find('/').map(|i| &rest[i..]).unwrap_or("/"),
        None => target,
    }
    .to_string();
    let (mut host, mut credential, mut site) = (String::new(), None, None);
    for line in lines {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_string());
        if k == "host" {
            host = v.split(':').next().unwrap_or_default().to_ascii_lowercase();
        } else if k == "x-ms-refreshtokencredential" {
            credential = Some(v);
        } else if k == "cookie" {
            // (The cookies the plugin sets, by their names.)
            credential = credential.or_else(|| cookie(&v, "x-ms-refreshtokencredential"));
            site = site.or_else(|| cookie(&v, "SPOIDCRL"));
        }
    }
    HITS.lock().unwrap_or_else(|e| e.into_inner()).push(Hit {
        scheme,
        host,
        path: path.clone(),
        credential,
        site,
    });
    let location = match path.as_str() {
        "/start/offorigin" => Some("https://capture.test/landing/offorigin"),
        "/start/downgrade" => Some("http://login.microsoftonline.com/landing/downgrade"),
        "/start/downgrade-off" => Some("http://capture.test/landing/downgrade-off"),
        "/start/same" => Some("https://login.microsoftonline.com/landing/same"),
        "/start/lookalike" => {
            Some("https://login.microsoftonline.com.attacker.test/landing/redirect-lookalike")
        }
        "/start/site-off" => Some("https://capture.test/landing/site-off"),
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
