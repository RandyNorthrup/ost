// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Test-only stand-ins for Microsoft's services (docs/testing/coverage.md).
//!
//! [`MockServer`] is a local HTTPS server with its own certificate
//! authority. While one is running, the shared HTTP clients on the test's
//! thread ([`crate::auth::token_hosts::http_client`] and friends) resolve
//! every host to it and trust only its authority, keeping their real
//! settings (https only, the redirect policy, the timeouts). So a test
//! drives the real request code, URL for URL, against answers it chose, and
//! then checks what was sent. [`MockServer::sign_in`] gives the thread a
//! signed-in configuration in place of the user's profile and keyring.
//!
//! Tests that use it run on one thread: plain `#[tokio::test]` (a
//! current-thread runtime), not the multi-thread flavor.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use openssl::asn1::Asn1Time;
use openssl::bn::{BigNum, MsbOption};
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::{PKey, Private};
use openssl::ssl::{NameType, SniError, SslAcceptor, SslMethod};
use openssl::x509::extension::{BasicConstraints, KeyUsage, SubjectAlternativeName};
use openssl::x509::{X509, X509NameBuilder};

use crate::api::client::TeamsClient;
use crate::config::Config;
use crate::identity::AccountIdentity;

/// The settings of a client for a plain-HTTP server a test runs on this
/// device: no proxy, since one in the environment would get the requests.
/// (A [`MockServer`]'s clients use none either.)
pub fn loopback_client() -> reqwest::ClientBuilder {
    reqwest::Client::builder().no_proxy()
}

/// The chat list names `id` as a group chat made in Skype.
pub fn chat_list_names_skype_group(id: &str) {
    crate::api::note_skype_group(id);
}

/// One request the server received.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    /// `https://{host}{path}?{query}`, as the client asked for it.
    pub url: String,
    /// Header names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// The first header called `name` (any case).
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }

    /// The body as JSON (panics when it isn't).
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|e| {
            panic!(
                "{} {}: body is not JSON ({e}): {}",
                self.method,
                self.url,
                String::from_utf8_lossy(&self.body)
            )
        })
    }

    /// The body as text.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// A query parameter, decoded.
    pub fn query(&self, key: &str) -> Option<String> {
        url::Url::parse(&self.url)
            .ok()?
            .query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned())
    }

    /// The URL's path, without host or query.
    pub fn path(&self) -> String {
        url::Url::parse(&self.url)
            .map(|u| u.path().to_string())
            .unwrap_or_default()
    }
}

/// The server's answer to one request.
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(status: u16, body: serde_json::Value) -> Self {
        Self {
            status,
            headers: vec![("content-type".into(), "application/json".into())],
            body: body.to_string().into_bytes(),
        }
    }

    pub fn text(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: vec![("content-type".into(), "text/plain".into())],
            body: body.as_bytes().to_vec(),
        }
    }

    pub fn bytes(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: vec![("content-type".into(), content_type.into())],
            body,
        }
    }

    /// An empty answer with `status`.
    pub fn status(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_ascii_lowercase(), value.into()));
        self
    }

    /// No answer: the connection closes once the request is read (a lost
    /// connection, or a timeout, as the client sees it).
    pub fn hang_up() -> Self {
        Self {
            status: 0,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }
}

type Handler = Arc<dyn Fn(&Request) -> Reply + Send + Sync>;

struct Route {
    method: String,
    prefix: String,
    handler: Handler,
}

/// What answers WebSockets opened under a URL prefix ([`MockServer::socket`]).
type SocketHandler = Arc<dyn Fn(WsPeer) + Send + Sync>;

#[derive(Default)]
struct State {
    routes: Mutex<Vec<Route>>,
    requests: Mutex<Vec<(std::time::Instant, Request)>>,
    sockets: Mutex<Vec<(String, SocketHandler)>>,
    /// Outlook's confirmed `UpdateCalendarEvent`, until the event is read again.
    updated: Mutex<Option<serde_json::Value>>,
    /// The fields such an update leaves out ([`MockServer::leaves_out`]).
    left_out: Mutex<Vec<String>>,
}

/// Graph's `event` with an `UpdateCalendarEvent`'s changes in it, but for
/// the fields in `left_out`: the values as sent, not as Outlook would write
/// them (a time keeps its offset).
fn with_update(event: &mut serde_json::Value, update: &serde_json::Value, left_out: &[String]) {
    for u in update["Body"]["ItemChange"]["Updates"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let field = u["Path"]["FieldURI"].as_str().unwrap_or_default();
        if left_out.iter().any(|f| f == field) {
            continue;
        }
        let v = &u["Item"][field];
        let people = |kind: &str| {
            let kept = event["attendees"].as_array().into_iter().flatten();
            let kept = kept.filter(|a| a["type"].as_str() != Some(kind)).cloned();
            let sent = v.as_array().into_iter().flatten().map(|m| {
                serde_json::json!({ "type": kind, "emailAddress": {
                    "address": m["Mailbox"]["EmailAddress"], "name": m["Mailbox"]["Name"] } })
            });
            serde_json::Value::Array(kept.chain(sent).collect())
        };
        match field {
            "Subject" => event["subject"] = v.clone(),
            "Start" => event["start"]["dateTime"] = v.clone(),
            "End" => event["end"]["dateTime"] = v.clone(),
            "IsAllDayEvent" => event["isAllDay"] = v.clone(),
            "LegacyFreeBusyStatus" => event["showAs"] = u["Item"]["FreeBusyType"].clone(),
            "Locations" => {
                let names = v.as_array().into_iter().flatten();
                let names: Vec<&str> = names.filter_map(|l| l["DisplayName"].as_str()).collect();
                event["location"]["displayName"] = names.join("; ").into();
            }
            "RequiredAttendees" => event["attendees"] = people("required"),
            "OptionalAttendees" => event["attendees"] = people("optional"),
            "Resources" => event["attendees"] = people("resource"),
            _ => {}
        }
    }
}

impl State {
    /// `reply` to `req` as from a service that keeps what it confirmed: an
    /// event read right after its `UpdateCalendarEvent` has the changes
    /// (TASK-1422), once, so a test's own answers stand for the next save.
    fn as_updated(&self, req: &Request, reply: Reply) -> Reply {
        if req.method == "POST" && req.url.contains("action=UpdateCalendarEvent") {
            let sent = match req.header("x-owa-urlpostdata") {
                Some(d) => crate::text::percent_decode_strict(d)
                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()),
                None => serde_json::from_slice(&req.body).ok(),
            };
            let said = String::from_utf8_lossy(&reply.body).into_owned();
            let confirmed = reply.status == 200
                && (said.contains("\"NoError\"") || said.contains("\"Success\""));
            // (This and all following events: the app doesn't read those again.)
            *self.updated.lock().unwrap() =
                sent.filter(|s| confirmed && s["Body"]["EventScope"] != 2);
            return reply;
        }
        if req.method != "GET" || !req.path().starts_with("/v1.0/me/events/") {
            return reply;
        }
        let (Some(update), Ok(mut event)) = (
            self.updated.lock().unwrap().take(),
            serde_json::from_slice::<serde_json::Value>(&reply.body),
        ) else {
            return reply;
        };
        if !event.is_object() {
            return reply;
        }
        with_update(&mut event, &update, &self.left_out.lock().unwrap());
        Reply {
            body: event.to_string().into_bytes(),
            ..reply
        }
    }

    fn got(&self, req: Request) {
        let mut requests = self.requests.lock().unwrap();
        requests.push((std::time::Instant::now(), req));
    }

    fn answer(&self, req: &Request) -> Reply {
        self.got(req.clone());
        let handler = self
            .routes
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|r| r.method == req.method && req.url.starts_with(&r.prefix))
            .map(|r| r.handler.clone());
        let reply = match handler {
            Some(h) => h(req),
            None => Reply::text(404, &format!("no mock for {} {}", req.method, req.url)),
        };
        self.as_updated(req, reply)
    }
}

/// The test's certificate authority: it signs a certificate for whatever
/// name a client asks for (SNI).
struct Authority {
    cert: X509,
    key: PKey<Private>,
    issued: Mutex<HashMap<String, (X509, PKey<Private>)>>,
}

/// When a test certificate becomes valid: a day ago, not now. Issued valid
/// from now (to the second), a certificate is "not yet valid" to the client
/// if the wall clock steps back a moment between issuing it and the
/// handshake, as a VM's does when it's kept in step with its host under
/// load: every test handshaking then failed with a Connect error (TASK-0900).
pub fn cert_valid_from() -> Asn1Time {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs() as i64;
    Asn1Time::from_unix(now - 86_400).unwrap()
}

fn ec_key() -> PKey<Private> {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap()
}

fn serial() -> openssl::asn1::Asn1Integer {
    let mut bn = BigNum::new().unwrap();
    bn.rand(64, MsbOption::MAYBE_ZERO, false).unwrap();
    bn.to_asn1_integer().unwrap()
}

impl Authority {
    fn new() -> Self {
        let key = ec_key();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "OST test authority")
            .unwrap();
        let name = name.build();
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_serial_number(&serial()).unwrap();
        b.set_subject_name(&name).unwrap();
        b.set_issuer_name(&name).unwrap();
        b.set_pubkey(&key).unwrap();
        b.set_not_before(&cert_valid_from()).unwrap();
        b.set_not_after(&Asn1Time::days_from_now(2).unwrap())
            .unwrap();
        b.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
            .unwrap();
        b.append_extension(
            KeyUsage::new()
                .critical()
                .key_cert_sign()
                .crl_sign()
                .build()
                .unwrap(),
        )
        .unwrap();
        b.sign(&key, MessageDigest::sha256()).unwrap();
        Self {
            cert: b.build(),
            key,
            issued: Mutex::new(HashMap::new()),
        }
    }

    fn leaf(&self, host: &str) -> (X509, PKey<Private>) {
        if let Some(kept) = self.issued.lock().unwrap().get(host) {
            return kept.clone();
        }
        let key = ec_key();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", host).unwrap();
        let name = name.build();
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_serial_number(&serial()).unwrap();
        b.set_subject_name(&name).unwrap();
        b.set_issuer_name(self.cert.subject_name()).unwrap();
        b.set_pubkey(&key).unwrap();
        b.set_not_before(&cert_valid_from()).unwrap();
        b.set_not_after(&Asn1Time::days_from_now(1).unwrap())
            .unwrap();
        let san = SubjectAlternativeName::new()
            .dns(host)
            .build(&b.x509v3_context(Some(&self.cert), None))
            .unwrap();
        b.append_extension(san).unwrap();
        b.sign(&self.key, MessageDigest::sha256()).unwrap();
        let issued = (b.build(), key);
        self.issued
            .lock()
            .unwrap()
            .insert(host.to_string(), issued.clone());
        issued
    }
}

/// A local HTTPS server standing in for every host the client asks for.
/// Routes match on the method and a URL prefix; the route added last wins,
/// so a test can override an earlier one. A request no route matches gets
/// 404 with a body naming it. Dropping the server puts the thread's
/// clients and configuration back.
pub struct MockServer {
    state: Arc<State>,
    /// Where it listens (HTTPS), and its certificate authority (PEM).
    addr: SocketAddr,
    ca_pem: Vec<u8>,
    /// The listeners' addresses (HTTPS, and WebSockets once asked for),
    /// to wake their accept loops when the server is dropped.
    listeners: Mutex<Vec<SocketAddr>>,
    stopped: Arc<AtomicBool>,
}

/// Accepts connections on `listener` until `stopped`, each served by
/// `serve` on a thread of its own.
fn accept_loop(
    listener: TcpListener,
    stopped: Arc<AtomicBool>,
    serve: impl Fn(TcpStream) + Send + Sync + 'static,
) {
    let serve = Arc::new(serve);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if stopped.load(Ordering::SeqCst) {
                return;
            }
            let Ok(stream) = stream else { continue };
            let serve = serve.clone();
            std::thread::spawn(move || serve(stream));
        }
    });
}

impl MockServer {
    /// Starts a server and points this thread's shared clients at it.
    pub fn start() -> Self {
        let authority = Arc::new(Authority::new());
        let ca_pem = authority.cert.to_pem().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(State::default());
        let acceptor = {
            let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
            let authority = authority.clone();
            b.set_servername_callback(move |ssl, _alert| {
                let host = ssl
                    .servername(NameType::HOST_NAME)
                    .unwrap_or("localhost")
                    .to_string();
                let (cert, key) = authority.leaf(&host);
                ssl.set_certificate(&cert)
                    .and_then(|()| ssl.set_private_key(&key))
                    .map_err(|_| SniError::ALERT_FATAL)
            });
            Arc::new(b.build())
        };
        let served = state.clone();
        let stopped = Arc::new(AtomicBool::new(false));
        accept_loop(listener, stopped.clone(), move |stream| {
            serve(&acceptor, stream, &served)
        });
        crate::auth::token_hosts::test_route::set(Some((
            addr,
            reqwest::Certificate::from_pem(&ca_pem).unwrap(),
        )));
        Self {
            state,
            addr,
            ca_pem,
            listeners: Mutex::new(vec![addr]),
            stopped,
        }
    }

    /// Stops answering, as a network that's gone: connections to it are
    /// refused from now on, while this thread's clients still go to it
    /// and nowhere else (TASK-1250: a dropped server leaves them no route).
    pub fn go_offline(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        for addr in self.listeners.lock().unwrap().drain(..) {
            let _ = TcpStream::connect(addr);
        }
    }

    /// Where the server listens (HTTPS, every host).
    pub fn address(&self) -> SocketAddr {
        self.addr
    }

    /// The server's certificate authority, PEM: what a client pointed at it
    /// trusts (and nothing else).
    pub fn ca_pem(&self) -> &[u8] {
        &self.ca_pem
    }

    /// Answers `method` requests whose URL starts with `prefix` with
    /// `handler`'s reply.
    pub fn on(
        &self,
        method: &str,
        prefix: &str,
        handler: impl Fn(&Request) -> Reply + Send + Sync + 'static,
    ) -> &Self {
        self.state.routes.lock().unwrap().push(Route {
            method: method.to_string(),
            prefix: prefix.to_string(),
            handler: Arc::new(handler),
        });
        self
    }

    /// Answers the WebSockets opened at `wss://` addresses under `prefix`
    /// on this server's own HTTPS port (its certificate authority, a
    /// certificate for the host asked for) with `handler`, called on the
    /// connection's thread. For clients that reach the server through the
    /// mock services route (`trouter::websocket::connect_to_mock_services`);
    /// a test's own sockets use [`Self::websocket`]. The opening request
    /// is recorded with the others, its URL `wss://…`.
    pub fn socket(&self, prefix: &str, handler: impl Fn(WsPeer) + Send + Sync + 'static) -> &Self {
        self.state
            .sockets
            .lock()
            .unwrap()
            .push((prefix.to_string(), Arc::new(handler)));
        self
    }

    /// Answers `method` requests under `prefix` with `status` and `body`.
    pub fn json(&self, method: &str, prefix: &str, status: u16, body: serde_json::Value) -> &Self {
        let reply = Reply::json(status, body);
        self.on(method, prefix, move |_| reply.clone())
    }

    /// Answers with each reply in turn, then repeats the last.
    pub fn sequence(&self, method: &str, prefix: &str, replies: Vec<Reply>) -> &Self {
        let next = Mutex::new(0usize);
        self.on(method, prefix, move |_| {
            let mut n = next.lock().unwrap();
            let reply = replies[(*n).min(replies.len() - 1)].clone();
            *n += 1;
            reply
        })
    }

    /// Outlook's `UpdateCalendarEvent` confirms these fields from now on and
    /// leaves them as they were, as it does with a plain `Location`.
    pub fn leaves_out(&self, fields: &[&str]) -> &Self {
        *self.state.left_out.lock().unwrap() = fields.iter().map(|f| f.to_string()).collect();
        self
    }

    /// Every request received so far, oldest first.
    pub fn requests(&self) -> Vec<Request> {
        let requests = self.state.requests.lock().unwrap();
        requests.iter().map(|(_, r)| r.clone()).collect()
    }

    /// [`Self::requests`], each with when it came.
    pub fn timed_requests(&self) -> Vec<(std::time::Instant, Request)> {
        self.state.requests.lock().unwrap().clone()
    }

    /// The requests whose URL starts with `prefix`.
    pub fn requests_to(&self, prefix: &str) -> Vec<Request> {
        self.requests()
            .into_iter()
            .filter(|r| r.url.starts_with(prefix))
            .collect()
    }

    /// Gives this thread [`signed_in_config`] in place of the user's
    /// profile and returns a client over it.
    pub fn sign_in(&self) -> TeamsClient {
        self.sign_in_with(signed_in_config())
    }

    /// Gives this thread `config` in place of the user's profile and
    /// returns a client over it.
    pub fn sign_in_with(&self, config: Config) -> TeamsClient {
        crate::config::test_config::set(Some(config.clone()));
        TeamsClient::for_tests(config)
    }

    /// Ends this thread's sign-in session, as a sign-out does
    /// ([`crate::auth::session`] moves on), for this thread's work only.
    pub fn sign_out(&self) {
        crate::auth::oauth::sign_out_on_this_thread();
    }

    /// Renews this thread's sign-in, as a browser sign-in renews itself
    /// about once a day: [`crate::auth::session`] moves on and
    /// [`crate::auth::sign_in`] doesn't.
    pub fn renew_sign_in(&self) {
        crate::auth::oauth::renew_on_this_thread();
    }

    /// Answers Azure AD's token endpoint (`login.microsoftonline.com`, any
    /// tenant) with [`MINTED_TOKEN`] for every scope, for code that mints
    /// its own token from the refresh token (`oauth::access_token_for`,
    /// `oauth::brokered_token`).
    pub fn mint_tokens(&self) -> &Self {
        self.json(
            "POST",
            "https://login.microsoftonline.com/",
            200,
            serde_json::json!({
                "token_type": "Bearer",
                "access_token": MINTED_TOKEN,
                "expires_in": 3600,
                "ext_expires_in": 3600,
            }),
        )
    }

    /// Answers this thread's WebSockets (any host, through
    /// [`crate::trouter::websocket::connect_with_timeout`]) with `handler`,
    /// called on a thread of its own for each connection. Plain `ws://` to
    /// a local port: the client's TLS isn't what these tests are about.
    // (tungstenite's handshake callback returns its Response as the error)
    #[allow(clippy::result_large_err)]
    pub fn websocket(&self, handler: impl Fn(WsPeer) + Send + Sync + 'static) -> &Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handler = Arc::new(handler);
        accept_loop(listener, self.stopped.clone(), move |stream| {
            let mut headers = Vec::new();
            let accepted = tokio_tungstenite::tungstenite::accept_hdr(
                Box::new(stream) as Box<dyn WsIo>,
                |req: &tokio_tungstenite::tungstenite::handshake::server::Request, resp| {
                    for (k, v) in req.headers() {
                        headers.push((
                            k.as_str().to_ascii_lowercase(),
                            v.to_str().unwrap_or_default().to_string(),
                        ));
                    }
                    Ok(resp)
                },
            );
            let Ok(ws) = accepted else { return };
            let url = headers
                .iter()
                .find(|(k, _)| k == WS_URL_HEADER)
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            handler(WsPeer { url, headers, ws });
        });
        self.listeners.lock().unwrap().push(addr);
        WS_ROUTE.with(|r| r.set(Some(addr)));
        self
    }

    /// Sends this thread's WebSockets (through
    /// [`crate::trouter::websocket::connect_with_timeout`]) to a server the
    /// test runs itself, plain `ws://` at `addr`, for tests that drive a
    /// socket from their own async server; [`websockets_opened`] lists the
    /// addresses asked for.
    pub fn websocket_at(&self, addr: SocketAddr) -> &Self {
        WS_ROUTE.with(|r| r.set(Some(addr)));
        self
    }

    /// The thread's configuration now, after the code under test saved it.
    pub fn saved_config(&self) -> Option<Config> {
        crate::config::test_config::get().map(|c| (*c).clone())
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        // (A gate a test closed doesn't outlive its server: issue #671.)
        crate::api::client::chat_gate::forget_test_server(self.addr);
        crate::auth::token_hosts::test_route::set(None);
        crate::config::test_config::set(None);
        WS_ROUTE.with(|r| r.set(None));
        WS_OPENED.with(|o| o.borrow_mut().clear());
        // Wake each accept loop so it sees `stopped` and ends; connections
        // still open end when their clients close them.
        self.stopped.store(true, Ordering::SeqCst);
        for addr in self.listeners.lock().unwrap().drain(..) {
            let _ = TcpStream::connect(addr);
        }
    }
}

thread_local! {
    /// Where this thread's WebSockets go ([`MockServer::websocket`]).
    static WS_ROUTE: std::cell::Cell<Option<SocketAddr>> = const { std::cell::Cell::new(None) };
    /// The addresses this thread's routed WebSockets asked for, in order.
    static WS_OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The header carrying the address a WebSocket was opened for.
const WS_URL_HEADER: &str = "x-ost-test-url";

/// [`crate::trouter::websocket::connect_with_timeout`]'s request, sent to
/// this thread's test WebSocket server when there is one: the address
/// becomes `ws://` to the local server, the headers (`Host` among them)
/// stay, and the address asked for travels in a header for [`WsPeer::url`].
pub fn ws_route(
    mut req: tokio_tungstenite::tungstenite::handshake::client::Request,
) -> tokio_tungstenite::tungstenite::handshake::client::Request {
    let Some(addr) = WS_ROUTE.with(|r| r.get()) else {
        return req;
    };
    let asked = req.uri().to_string();
    WS_OPENED.with(|o| o.borrow_mut().push(asked.clone()));
    let path = req
        .uri()
        .path_and_query()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| "/".into());
    *req.uri_mut() = format!("ws://{addr}{path}").parse().unwrap();
    req.headers_mut()
        .insert(WS_URL_HEADER, asked.parse().unwrap());
    req
}

/// From here on, in this process, a request that no test server answers
/// fails the test that made it, naming the host and the function that
/// asked, instead of going out to the real service (TASK-1250). This
/// crate's own tests always have it; the desktop's turn it on.
pub fn refuse_unrouted_network() {
    crate::auth::token_hosts::test_route::refuse_unrouted();
}

/// The addresses this thread's WebSockets asked for while routed to a
/// test server ([`MockServer::websocket`], [`MockServer::websocket_at`]).
pub fn websockets_opened() -> Vec<String> {
    WS_OPENED.with(|o| o.borrow().clone())
}

/// One WebSocket connection the test server accepted, for a handler to
/// read and answer synchronously (it runs on a thread of its own).
pub struct WsPeer {
    /// The address the client asked for (`wss://host/path?query`).
    pub url: String,
    /// Header names in lower case.
    pub headers: Vec<(String, String)>,
    ws: tokio_tungstenite::tungstenite::WebSocket<Box<dyn WsIo>>,
}

/// How long [`WsPeer::poll`] waits for a frame on a socket
/// [`MockServer::socket`] answers.
pub const SOCKET_POLL: std::time::Duration = std::time::Duration::from_millis(100);

/// What [`WsPeer::poll`] found.
#[derive(Debug, PartialEq)]
pub enum WsPoll {
    Text(String),
    /// Nothing yet (or a ping, or a binary frame).
    Idle,
    Closed,
}

/// A WebSocket's transport: plain TCP ([`MockServer::websocket`]) or the
/// server's TLS ([`MockServer::socket`]).
trait WsIo: Read + Write + Send {}

impl<T: Read + Write + Send> WsIo for T {}

impl WsPeer {
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }

    /// The next text frame, if one comes within [`SOCKET_POLL`], on a socket
    /// [`MockServer::socket`] answers (one from [`MockServer::websocket`]
    /// waits for it): for a handler that sends between the client's frames.
    pub fn poll(&mut self) -> WsPoll {
        use tokio_tungstenite::tungstenite::{Error, Message};
        match self.ws.read() {
            Ok(Message::Text(t)) => WsPoll::Text(t.as_str().to_string()),
            Ok(Message::Close(_)) => WsPoll::Closed,
            Ok(_) => WsPoll::Idle,
            Err(Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                WsPoll::Idle
            }
            Err(_) => WsPoll::Closed,
        }
    }

    /// The next text frame (pings and binary frames skipped); `None` once
    /// the client closes the socket.
    pub fn recv_text(&mut self) -> Option<String> {
        loop {
            match self.poll() {
                WsPoll::Text(t) => return Some(t),
                WsPoll::Closed => return None,
                WsPoll::Idle => {}
            }
        }
    }

    /// The next text frame as JSON (`Null` when it isn't).
    pub fn recv_json(&mut self) -> Option<serde_json::Value> {
        self.recv_text()
            .map(|t| serde_json::from_str(&t).unwrap_or(serde_json::Value::Null))
    }

    /// Closes the socket from the server's side, then reads (and drops)
    /// whatever the client still sends until it closes too: a client in
    /// the middle of sending sees the close when it next reads, not a
    /// reset connection.
    pub fn close_and_drain(mut self) {
        let _ = self.ws.close(None);
        while self.ws.read().is_ok() {}
    }

    pub fn send_text(&mut self, text: &str) {
        let _ = self.ws.send(tokio_tungstenite::tungstenite::Message::Text(
            text.to_string().into(),
        ));
    }

    pub fn send_json(&mut self, v: &serde_json::Value) {
        self.send_text(&v.to_string());
    }

    /// Close the socket from the server's side.
    pub fn close(mut self) {
        let _ = self.ws.close(None);
        let _ = self.ws.flush();
    }
}

/// A test object ID for the signed-in user.
pub const ME_OID: &str = "11111111-2222-3333-4444-555555555555";
/// A test tenant.
pub const TENANT: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
/// The token [`MockServer::mint_tokens`] mints.
pub const MINTED_TOKEN: &str = "test-minted";

/// [`signed_in_config`] signed in through Teams web's sign-in, which
/// embedded apps' brokered tokens (`oauth::brokered_token`) need.
pub fn signed_in_web_config() -> Config {
    let mut c = signed_in_config();
    c.auth_flow = Some(crate::auth::TEAMS_WEB_FLOW.into());
    c
}

/// A work account signed in with every token current (they expire in an
/// hour) and the Americas region's services.
pub fn signed_in_config() -> Config {
    use crate::auth::TokenStore;
    let mut c = Config::default();
    c.set_identity(AccountIdentity::work(
        ME_OID,
        Some(TENANT.into()),
        Some("Test User".into()),
        Some("test.user@example.test".into()),
    ));
    c.tenant_id = Some(TENANT.into());
    c.access_token = Some(crate::auth::StoredToken::new(
        "test-access".into(),
        Some(3600),
    ));
    c.set_refresh_token("test-refresh".into());
    c.set_skype_token("test-skype".into(), Some(3600));
    c.set_graph_token("test-graph".into(), Some(3600));
    c.set_ic3_token("test-ic3".into(), Some(3600));
    c.set_recorder_token("test-recorder".into(), Some(3600));
    c.set_region_gtms(serde_json::json!({
        "chatService": "https://amer.ng.msg.teams.microsoft.com",
        "chatServiceAggregator": "https://chatsvcagg.teams.microsoft.com",
        "middleTier": "https://teams.microsoft.com/api/mt/amer",
        "ams": "https://us-api.asm.skype.com",
        "search": "https://msgsearch.skype.com",
        "unifiedPresence": "https://presence.teams.microsoft.com",
    }));
    c
}

/// Serves one TLS connection: HTTP/1.1 requests until the client closes it.
fn serve(acceptor: &SslAcceptor, stream: TcpStream, state: &State) {
    let Ok(tls) = acceptor.accept(stream) else {
        return;
    };
    let host = tls
        .ssl()
        .servername(NameType::HOST_NAME)
        .unwrap_or("localhost")
        .to_string();
    let mut reader = BufReader::new(tls);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        let mut parts = line.split_whitespace();
        let (Some(method), Some(target)) = (parts.next(), parts.next()) else {
            return;
        };
        let (method, target) = (method.to_string(), target.to_string());
        let mut headers = Vec::new();
        loop {
            let mut h = String::new();
            if reader.read_line(&mut h).unwrap_or(0) == 0 {
                return;
            }
            let h = h.trim_end();
            if h.is_empty() {
                break;
            }
            if let Some((k, v)) = h.split_once(':') {
                headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }
        let find = |name: &str| {
            headers
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        };
        let body = if find("transfer-encoding").is_some_and(|v| v.contains("chunked")) {
            read_chunked(&mut reader)
        } else {
            let len = find("content-length")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            let mut body = vec![0; len];
            if reader.read_exact(&mut body).is_err() {
                return;
            }
            body
        };
        let host = find("host").unwrap_or_else(|| host.clone());
        if find("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket")) {
            let url = format!("wss://{host}{target}");
            let handler = state
                .sockets
                .lock()
                .unwrap()
                .iter()
                .rev()
                .find(|(prefix, _)| url.starts_with(prefix.as_str()))
                .map(|(_, h)| h.clone());
            if let (Some(handler), Some(key)) = (handler, find("sec-websocket-key")) {
                state.got(Request {
                    method,
                    url: url.clone(),
                    headers: headers.clone(),
                    body,
                });
                let accept =
                    tokio_tungstenite::tungstenite::handshake::derive_accept_key(key.as_bytes());
                let read_ahead = reader.buffer().to_vec();
                let mut tls = reader.into_inner();
                let switched = format!(
                    "HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-accept: {accept}\r\n\r\n"
                );
                if tls.write_all(switched.as_bytes()).is_err() || tls.flush().is_err() {
                    return;
                }
                // (A handler can wait for the client and do other things
                // between: WsPeer::poll.)
                let _ = tls.get_ref().set_read_timeout(Some(SOCKET_POLL));
                let ws = tokio_tungstenite::tungstenite::WebSocket::from_partially_read(
                    Box::new(tls) as Box<dyn WsIo>,
                    read_ahead,
                    tokio_tungstenite::tungstenite::protocol::Role::Server,
                    None,
                );
                handler(WsPeer { url, headers, ws });
                return;
            }
        }
        let req = Request {
            method,
            url: format!("https://{host}{target}"),
            headers,
            body,
        };
        let reply = if req.method == "HEAD" {
            Reply {
                body: Vec::new(),
                ..state.answer(&req)
            }
        } else {
            state.answer(&req)
        };
        if reply.status == 0 {
            return;
        }
        let mut out = format!(
            "HTTP/1.1 {} {}\r\ncontent-length: {}\r\n",
            reply.status,
            reason(reply.status),
            reply.body.len()
        );
        for (k, v) in &reply.headers {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
        out.push_str("\r\n");
        let tls = reader.get_mut();
        if tls.write_all(out.as_bytes()).is_err()
            || tls.write_all(&reply.body).is_err()
            || tls.flush().is_err()
        {
            return;
        }
    }
}

fn read_chunked(reader: &mut impl BufRead) -> Vec<u8> {
    let mut body = Vec::new();
    loop {
        let mut size = String::new();
        if reader.read_line(&mut size).unwrap_or(0) == 0 {
            return body;
        }
        let size =
            usize::from_str_radix(size.trim().split(';').next().unwrap_or("0"), 16).unwrap_or(0);
        if size == 0 {
            let mut end = String::new();
            let _ = reader.read_line(&mut end);
            return body;
        }
        let mut chunk = vec![0; size + 2];
        if reader.read_exact(&mut chunk).is_err() {
            return body;
        }
        body.extend_from_slice(&chunk[..size]);
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        412 => "Precondition Failed",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// A log line that another test's thread, which has no subscriber, comes
    /// to first is still read by the test that listens (TASK-1343).
    #[test]
    fn a_line_another_thread_came_to_first_is_read() {
        fn both() {
            tracing::debug!("a line two tests come to");
        }
        let (log, _guard) = log_lines();
        std::thread::spawn(both).join().unwrap();
        assert_eq!(log.text(), "", "the other thread's isn't ours");
        both();
        assert!(log.text().contains("a line two tests come to"));
    }

    /// The mock's certificates hold for a clock that steps back (TASK-0900):
    /// a leaf it issued verifies against its authority at a time ten
    /// minutes before both were made.
    #[test]
    fn the_mocks_certificates_hold_for_a_clock_that_steps_back() {
        use openssl::stack::Stack;
        use openssl::x509::X509StoreContext;
        use openssl::x509::store::X509StoreBuilder;
        use openssl::x509::verify::X509VerifyParam;
        let ca = Authority::new();
        let (leaf, _) = ca.leaf("graph.microsoft.com");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let mut param = X509VerifyParam::new().unwrap();
        param.set_time((now - 600) as _);
        let mut store = X509StoreBuilder::new().unwrap();
        store.add_cert(ca.cert.clone()).unwrap();
        store.set_param(&param).unwrap();
        let store = store.build();
        let mut ctx = X509StoreContext::new().unwrap();
        let (ok, why) = ctx
            .init(&store, &leaf, &Stack::new().unwrap(), |c| {
                Ok((c.verify_cert()?, c.error().to_string()))
            })
            .unwrap();
        assert!(ok, "verified as of ten minutes ago: {why}");
    }

    #[tokio::test]
    async fn the_shared_client_reaches_the_mock_over_https_for_any_host() {
        let server = MockServer::start();
        server.json(
            "GET",
            "https://graph.microsoft.com/v1.0/me",
            200,
            serde_json::json!({"id": "x"}),
        );
        let http = crate::auth::token_hosts::http_client();
        let got: serde_json::Value = http
            .get("https://graph.microsoft.com/v1.0/me?$select=id")
            .bearer_auth("t")
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(got["id"], "x");
        let missing = http
            .post("https://teams.microsoft.com/api/nothing")
            .body("hello")
            .send()
            .await
            .unwrap();
        assert_eq!(missing.status(), 404);
        let seen = server.requests();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].header("authorization"), Some("Bearer t"));
        assert_eq!(seen[0].query("$select").as_deref(), Some("id"));
        assert_eq!(seen[0].path(), "/v1.0/me");
        assert_eq!(seen[1].text(), "hello");
    }

    #[tokio::test]
    async fn sequences_answer_in_turn_and_a_signed_in_config_is_this_threads() {
        let server = MockServer::start();
        server.sequence(
            "GET",
            "https://example.sharepoint.com/",
            vec![
                Reply::status(429).header("retry-after", "0"),
                Reply::text(200, "ok"),
            ],
        );
        let http = crate::auth::token_hosts::http_client();
        let first = http
            .get("https://example.sharepoint.com/a")
            .send()
            .await
            .unwrap();
        let second = http
            .get("https://example.sharepoint.com/a")
            .send()
            .await
            .unwrap();
        assert_eq!(first.status(), 429);
        assert_eq!(second.text().await.unwrap(), "ok");

        let client = server.sign_in();
        assert_eq!(client.tenant_id().as_deref(), Some(TENANT));
        assert_eq!(
            Config::shared().unwrap().display_name().as_deref(),
            Some("Test User")
        );
        drop(server);
        assert!(crate::config::test_config::get().is_none());
    }

    #[tokio::test]
    async fn minted_tokens_come_from_the_mock_token_endpoint() {
        let server = MockServer::start();
        server.sign_in_with(signed_in_web_config());
        server.mint_tokens();
        let (token, _) = crate::auth::oauth::brokered_token(
            "app-id",
            "https://app.example",
            "api://app/.default",
            None,
        )
        .await
        .unwrap();
        assert_eq!(token, MINTED_TOKEN);
        assert!(
            server.requests()[0]
                .url
                .starts_with("https://login.microsoftonline.com/")
        );
    }

    #[tokio::test]
    async fn websockets_reach_the_test_server_with_the_address_asked_for() {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message;
        let server = MockServer::start();
        server.websocket(|mut peer| {
            assert_eq!(peer.url, "wss://go.trouter.teams.microsoft.com/v4/c?epid=1");
            assert_eq!(peer.header("x-test"), Some("yes"));
            let hello = peer.recv_json().unwrap();
            peer.send_json(&serde_json::json!({"echo": hello["n"]}));
            peer.close();
        });
        let mut req =
            tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(
                "wss://go.trouter.teams.microsoft.com/v4/c?epid=1",
            )
            .unwrap();
        req.headers_mut().insert("x-test", "yes".parse().unwrap());
        let (mut ws, _) = crate::trouter::websocket::connect_with_timeout(req)
            .await
            .unwrap();
        ws.send(Message::Text("{\"n\":7}".into())).await.unwrap();
        let echo = loop {
            match ws.next().await.unwrap().unwrap() {
                Message::Text(t) => break t.as_str().to_string(),
                _ => continue,
            }
        };
        assert_eq!(echo, "{\"echo\":7}");
        // The server closes.
        assert!(matches!(
            ws.next().await,
            None | Some(Ok(Message::Close(_))) | Some(Err(_))
        ));
    }
}

/// What a thread wrote into OST's log ([`log_lines`]).
#[derive(Clone, Default)]
pub struct LogLines(Arc<Mutex<Vec<u8>>>);

impl LogLines {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

impl Write for LogLines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// For a test that reads its thread's log: a second subscriber, which takes
/// nothing, lives from here on. With only one, tracing asks the thread that
/// comes to a log line first for its own subscriber; another test's thread
/// has none, and the line is then never offered to anybody (TASK-1343).
pub fn keep_log_lines() {
    static SECOND: OnceLock<tracing::Dispatch> = OnceLock::new();
    SECOND.get_or_init(|| tracing::Dispatch::new(tracing::subscriber::NoSubscriber::new()));
}

/// Keeps what this thread logs from OST's own code, at every level, until
/// the guard is dropped.
pub fn log_lines() -> (LogLines, tracing::subscriber::DefaultGuard) {
    keep_log_lines();
    let lines = LogLines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(
            "teams_cli=trace,ost_desktop=trace",
        ))
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    (lines, tracing::subscriber::set_default(subscriber))
}

/// Whether the message bus at `socket` takes connections yet. That the file is
/// there doesn't say so: dbus-daemon makes it (bind) before it listens, and
/// whoever connects in between is refused (TASK-1421).
pub fn bus_listens(socket: &std::path::Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

/// For a test of what finds the session's message bus by itself, through the
/// environment (the keyring, the tray): runs the test `name` (as `cargo test`
/// lists it) once more in a process of its own, where a private bus is the
/// session's and can be restarted, and checks that it passed there. In that
/// process: the folder in which the test starts the bus, as `bus`.
pub fn own_session(name: &str) -> Option<std::path::PathBuf> {
    const FOLDER: &str = "OST_TEST_OWN_SESSION";
    if let Some(dir) = std::env::var_os(FOLDER) {
        return Some(dir.into());
    }
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "ost-session-{}-{}",
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let bus = format!("unix:path={}", dir.join("bus").display());
    let out = std::process::Command::new(std::env::current_exe().expect("this test's program"))
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(FOLDER, &dir)
        .env("DBUS_SESSION_BUS_ADDRESS", bus)
        .output()
        .expect("the test in its own process");
    let _ = std::fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && said.contains("1 passed"),
        "{name} in its own process: {}\n{said}",
        out.status
    );
    None
}
