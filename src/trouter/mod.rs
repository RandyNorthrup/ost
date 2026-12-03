//! Trouter v4 WebSocket push notification client
//!
//! Connects to Microsoft Teams' Trouter service to receive real-time
//! push notifications (messages, presence, calls, etc.).

pub mod registrar;
pub mod session;
pub mod websocket;

use anyhow::{Context, Result};
use std::time::{Duration, Instant};
use tokio::time;

use crate::auth::tokens::TokenStore;
use crate::calling;
use crate::config::Config;

/// How a Trouter session behaves for its host.
#[derive(Debug, Clone, Copy)]
pub struct ListenOptions {
    /// Print frames and status to stdout (the CLI's `trouter` command).
    pub console: bool,
    /// Answer incoming calls automatically (the CLI's echo-test mode).
    /// Embedders that show an incoming-call UI leave this off.
    pub auto_answer: bool,
    /// Register a Better Together endpoint (Teams desktop does; the CLI
    /// has no use for paired phones).
    pub better_together: bool,
}

impl ListenOptions {
    /// The CLI: print everything, auto-answer calls.
    pub const CLI: Self = Self {
        console: true,
        auto_answer: true,
        better_together: false,
    };
    /// A library host: quiet, events only via [`crate::event_hub`].
    pub const EMBEDDED: Self = Self {
        console: false,
        auto_answer: false,
        better_together: true,
    };
}

/// The live Trouter endpoint: (`surl`, `epid`). Call signalling needs it to
/// build callback URLs that reach this socket.
static CURRENT_ENDPOINT: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

/// The connected Trouter endpoint, if any: (`surl`, `epid`).
pub fn current_endpoint() -> Option<(String, String)> {
    CURRENT_ENDPOINT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// Reason the inner connection loop exited.
enum DisconnectReason {
    /// Clean shutdown (Ctrl+C). Do not reconnect.
    Shutdown,
    /// Error or server-initiated close. Should reconnect.
    Error(anyhow::Error),
}

/// Run the Trouter connection with automatic reconnection.
///
/// On transient errors or server-initiated disconnects, reconnects with
/// exponential backoff (1s, 2s, 4s, ... capped at 64s). On clean shutdown
/// (Ctrl+C), exits immediately.
pub async fn connect_and_run() -> Result<()> {
    listen(ListenOptions::CLI, || async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
}

/// Run Trouter until `shutdown()` resolves, reconnecting with backoff.
/// Every chat and call event is published to [`crate::event_hub`].
/// `shutdown` is called once per wait, so it must build a fresh future.
pub async fn listen<S, F>(opts: ListenOptions, shutdown: S) -> Result<()>
where
    S: Fn() -> F,
    F: std::future::Future<Output = ()>,
{
    // A personal account runs a second socket for its calls, as Teams for
    // personal use does.
    let personal = Config::load()
        .ok()
        .is_some_and(|c| crate::auth::is_personal_flow(c.auth_flow.as_deref()));
    if personal {
        let (chat, calls) = tokio::join!(
            listen_chat(opts, &shutdown),
            listen_calling(opts, &shutdown)
        );
        return chat.and(calls);
    }
    listen_chat(opts, &shutdown).await
}

async fn listen_chat<S, F>(opts: ListenOptions, shutdown: &S) -> Result<()>
where
    S: Fn() -> F,
    F: std::future::Future<Output = ()>,
{
    let mut backoff = 1u64;

    loop {
        match connect_and_run_inner(opts, shutdown).await {
            Ok(DisconnectReason::Shutdown) => {
                return Ok(());
            }
            Ok(DisconnectReason::Error(e)) => {
                // Connection was stable (>60s), reset backoff before reconnecting.
                backoff = 1;
                tracing::warn!(
                    "Trouter disconnected after stable session: {:#}. Reconnecting in 1s...",
                    e,
                );

                tokio::select! {
                    _ = time::sleep(Duration::from_secs(1)) => {}
                    _ = shutdown() => {
                        if opts.console { println!("Shutting down..."); }
                        return Ok(());
                    }
                }
            }
            Err(e) => {
                tracing::warn!(
                    "Trouter disconnected: {:#}. Reconnecting in {}s...",
                    e,
                    backoff
                );

                tokio::select! {
                    _ = time::sleep(Duration::from_secs(backoff)) => {}
                    _ = shutdown() => {
                        if opts.console { println!("Shutting down..."); }
                        return Ok(());
                    }
                }

                backoff = (backoff * 2).min(64);
            }
        }
    }
}

/// A personal account's calling socket, reconnecting with backoff like the
/// chat one.
async fn listen_calling<S, F>(opts: ListenOptions, shutdown: &S) -> Result<()>
where
    S: Fn() -> F,
    F: std::future::Future<Output = ()>,
{
    let mut backoff = 1u64;
    loop {
        let started = Instant::now();
        let result = calling_session(opts, shutdown).await;
        // Calls can't reach a socket that's gone.
        *CURRENT_ENDPOINT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        match result {
            Ok(DisconnectReason::Shutdown) => return Ok(()),
            Ok(DisconnectReason::Error(e)) | Err(e) => {
                if started.elapsed() >= Duration::from_secs(60) {
                    backoff = 1;
                }
                tracing::warn!(
                    "Calling Trouter disconnected: {:#}. Reconnecting in {}s...",
                    e,
                    backoff
                );
                tokio::select! {
                    _ = time::sleep(Duration::from_secs(backoff)) => {}
                    _ = shutdown() => return Ok(()),
                }
                backoff = (backoff * 2).min(64);
            }
        }
    }
}

/// One session of a personal account's calling socket, as Teams for
/// personal use keeps it (2026-11-28 capture): a socket on
/// `go.trouter.teams.microsoft.com` authenticated with the Skype token
/// alone and registered at Teams' calling registrar as `SkypeSpacesWeb` /
/// `TFLSkypeSpacesWeb_2.0` (transport context `TFL`, ttl 3600) under its
/// endpoint id. Incoming calls and every call callback come here; it
/// reports no activity and publishes no presence (the chat socket does).
async fn calling_session<S, F>(opts: ListenOptions, shutdown: &S) -> Result<DisconnectReason>
where
    S: Fn() -> F,
    F: std::future::Future<Output = ()>,
{
    let mut config = Config::load().context("Failed to load config")?;
    if config.get_skype_token().is_some_and(|t| t.is_expired())
        && config.get_refresh_token().is_some()
    {
        crate::auth::oauth::refresh_expired()
            .await
            .context("Token refresh failed")?;
        config = Config::load().context("Failed to load config")?;
    }
    let token = config
        .get_skype_token()
        .filter(|t| !t.is_expired())
        .context("No usable Skype token for the calling socket")?
        .token;
    let http = reqwest::Client::new();
    let (session, epid) = session::negotiate_at(&http, &token, session::WORK_HOST).await?;
    let session_id = session::get_session_id(&session, &token, &epid).await?;
    let mut ws = websocket::TrouterSocket::connect(&session, &session_id, &epid).await?;
    let frame = ws
        .recv_frame()
        .await?
        .context("Connection closed before handshake")?;
    if !frame.starts_with("1::") {
        tracing::warn!("Calling socket: expected 1:: handshake");
    }
    registrar::register_personal_calling(&http, &token, &session.surl, &epid)
        .await
        .context("Calling registration failed")?;
    *CURRENT_ENDPOINT.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((session.surl.clone(), epid.clone()));
    tracing::info!("Calling Trouter connected (personal)");

    let mut heartbeat = time::interval(Duration::from_secs(30));
    heartbeat.tick().await;
    let re_register = Duration::from_secs(registrar::PERSONAL_TTL_SECS.saturating_sub(30));
    let mut re_register_deadline = Box::pin(time::sleep(re_register));
    let mut session_deadline = Box::pin(time::sleep(Duration::from_secs(3600)));
    let reason = loop {
        tokio::select! {
            frame = ws.recv_frame() => match frame {
                Ok(Some(text)) => handle_frame(&text, &http, &token, opts).await,
                Ok(None) => break DisconnectReason::Error(anyhow::anyhow!("WebSocket closed by server")),
                Err(e) => break DisconnectReason::Error(e.context("WebSocket recv error")),
            },
            _ = heartbeat.tick() => {
                if let Err(e) = ws.send_text("2::").await {
                    break DisconnectReason::Error(e.context("Heartbeat send failed"));
                }
            }
            _ = &mut re_register_deadline => {
                let (h, tok, surl, ep) = (http.clone(), token.clone(), session.surl.clone(), epid.clone());
                tokio::spawn(async move {
                    if let Err(e) = registrar::register_personal_calling(&h, &tok, &surl, &ep).await {
                        tracing::warn!("Calling re-registration failed: {:#}", e);
                    }
                });
                re_register_deadline = Box::pin(time::sleep(re_register));
            }
            _ = &mut session_deadline => {
                if defer_rotation() {
                    session_deadline = Box::pin(time::sleep(ROTATION_RETRY));
                    continue;
                }
                break DisconnectReason::Error(anyhow::anyhow!("Session max age reached"));
            }
            _ = shutdown() => break DisconnectReason::Shutdown,
        }
    };
    Ok(reason)
}

/// Run one full Trouter session: negotiate, connect, event loop.
///
/// Returns `DisconnectReason::Shutdown` on clean Ctrl+C, or
/// `DisconnectReason::Error` when the connection should be retried.
async fn connect_and_run_inner<S, F>(opts: ListenOptions, shutdown: &S) -> Result<DisconnectReason>
where
    S: Fn() -> F,
    F: std::future::Future<Output = ()>,
{
    // Reload config each attempt so we pick up refreshed tokens; renew them
    // first if the Skype token has lapsed (long-running hosts outlive it).
    let mut config = Config::load().context("Failed to load config")?;
    if config.get_skype_token().is_some_and(|t| t.is_expired())
        && config.get_refresh_token().is_some()
    {
        tracing::info!("Skype token expired; refreshing before reconnecting");
        // (a personal account renews just its 8-hour Skype token)
        crate::auth::oauth::refresh_expired()
            .await
            .context("Token refresh failed")?;
        config = Config::load().context("Failed to load config")?;
    }

    let skype_token = config
        .get_skype_token()
        .context("No skype token found. Run `teams-cli login` first.")?;
    anyhow::ensure!(
        !skype_token.is_expired(),
        "Skype token expired. Run `teams-cli login` to refresh."
    );

    let skype_token_str = &skype_token.token;
    let http = reqwest::Client::new();
    // A personal account's pushes come over the Skype Trouter and its own
    // registrar, as Teams free's web client gets them.
    let personal = crate::auth::is_personal_flow(config.auth_flow.as_deref());
    // (paired phones are a work feature)
    let opts = ListenOptions {
        better_together: opts.better_together && !personal,
        ..opts
    };

    // 1. Negotiate session (returns session info + epid)
    let host = if personal {
        session::PERSONAL_HOST
    } else {
        session::WORK_HOST
    };
    let (session, epid) = session::negotiate_at(&http, skype_token_str, host).await?;
    // A personal account's calls come to its calling socket
    // ([`calling_session`]), whose endpoint call signalling names.
    if !personal {
        *CURRENT_ENDPOINT.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((session.surl.clone(), epid.clone()));
    }

    // 2. Get socket.io session ID (authenticated via X-Skypetoken header)
    let session_id = session::get_session_id(&session, skype_token_str, &epid).await?;

    // 3. Connect WebSocket (auth is via session ID in URL, no headers needed)
    let mut ws = websocket::TrouterSocket::connect(&session, &session_id, &epid).await?;

    // 4. Wait for handshake frame (1::)
    let frame = ws
        .recv_frame()
        .await?
        .context("Connection closed before handshake")?;

    if !frame.starts_with("1::") {
        tracing::warn!("Expected 1:: handshake, got: {}", frame);
    } else {
        tracing::info!("Received handshake frame");
    }

    // 5. Register with registrar
    let registrar_ttl_secs: u64 = if personal {
        registrar::PERSONAL_TTL_SECS
    } else {
        86400
    };
    if personal {
        if let Err(e) =
            registrar::register_personal(&http, skype_token_str, &session.surl, &epid).await
        {
            tracing::warn!("Initial registrar registration failed: {:#}", e);
        }
    } else if let Some(ref reg_url) = session.registrar_url
        && let Err(e) = registrar::register_all(
            &http,
            skype_token_str,
            reg_url,
            &session.surl,
            Some(&epid),
            opts.better_together.then_some(session.surl.as_str()),
        )
        .await
    {
        tracing::warn!("Initial registrar registration failed: {:#}", e);
    }
    if opts.better_together {
        *BETTER_TOGETHER.lock().unwrap_or_else(|e| e.into_inner()) = Some((
            session.surl.clone(),
            session.registrar_url.clone().unwrap_or_default(),
        ));
    }
    // Publish the endpoint to the presence service: users with no active
    // endpoint show as Offline and are never rung.
    if let Err(e) = crate::api::presence::publish_endpoint(&http, &epid).await {
        tracing::warn!("Presence endpoint publish failed: {:#}", e);
    }
    // Report the user's activity as Teams does (docs/spec/presence.md):
    // `active` unless the machine is locked, sent twice on connect (the
    // second 10 s later), then on each lock change; chat pushes only flow
    // to active endpoints. (eisbaw/ost#88) Each report asks for an ack; none
    // within 10 s means the connection is broken.
    let cv_base = uuid::Uuid::new_v4().simple().to_string();
    let mut cv_n: u32 = 0;
    let mut msg_id: u32 = 0;
    let mut awaiting_ack: Option<(u32, Instant)> = None;
    let mut presence = crate::api::presence::changes();
    let mut reported_locked = presence.borrow().locked;
    awaiting_ack = report_activity(&mut ws, &cv_base, reported_locked, &mut msg_id, &mut cv_n)
        .await
        .or(awaiting_ack);
    let mut second_report = Box::pin(time::sleep(Duration::from_secs(10)));
    let mut second_sent = false;
    let mut unlock_debounce: Option<std::pin::Pin<Box<time::Sleep>>> = None;

    // 6. Event loop: recv frames, send heartbeat, re-register before TTL,
    //    force reconnect after session max age.
    let connected_at = Instant::now();
    let mut heartbeat = time::interval(Duration::from_secs(30));
    // Teams' presence heartbeat (reportmyactivity) is hourly.
    let mut presence_heartbeat = time::interval(Duration::from_secs(3600));
    presence_heartbeat.tick().await; // the first tick is immediate
    heartbeat.tick().await; // skip first immediate tick

    // Re-register 30s before TTL expires.
    let re_register_interval = Duration::from_secs(registrar_ttl_secs.saturating_sub(30));
    let mut re_register_deadline = Box::pin(time::sleep(re_register_interval));

    // Force full reconnect after 1 hour to refresh the session.
    // The session TTL is typically ~589000s but rotating more frequently
    // keeps tokens and registrations fresh.
    let session_max_age = Duration::from_secs(3600);
    let mut session_deadline = Box::pin(time::sleep(session_max_age));

    // Stability threshold: reset backoff after 60s of successful connection.
    // We communicate this via the return value — the caller checks timing.
    let stability_threshold = Duration::from_secs(60);

    if opts.console {
        println!("Trouter connected. Listening for events... (Ctrl-C to stop)");
    } else {
        tracing::info!("Trouter connected");
    }
    crate::event_hub::publish(crate::event_hub::EventKind::Connected, String::new());

    let mut cdl_reregistered = false;
    let disconnect_reason = loop {
        tokio::select! {
            frame = ws.recv_frame() => {
                match frame {
                    Ok(Some(text)) => {
                        // On the first message_loss after connect, re-register
                        // the chat (CDL) entry with the 1.9 template, as the
                        // Teams clients do. (eisbaw/ost#88)
                        if !personal && !cdl_reregistered && text.contains("trouter.message_loss") {
                            cdl_reregistered = true;
                            if let Some(ref reg_url) = session.registrar_url {
                                let (h, tok, reg, surl, ep) = (
                                    http.clone(),
                                    skype_token_str.to_string(),
                                    reg_url.clone(),
                                    session.surl.clone(),
                                    epid.clone(),
                                );
                                tokio::spawn(async move {
                                    if let Err(e) = registrar::register_cdl(
                                        &h, &tok, &reg, &surl, &ep, "TeamsCDLWebWorker_1.9",
                                    )
                                    .await
                                    {
                                        tracing::warn!("CDL re-registration failed: {:#}", e);
                                    }
                                });
                            }
                        }
                        // socket.io ack of a user.activity report: "6:::<id>+[...]".
                        if let Some((id, _)) = awaiting_ack
                            && text.starts_with(&format!("6:::{id}"))
                        {
                            awaiting_ack = None;
                        }
                        handle_frame(&text, &http, skype_token_str, opts).await
                    }
                    Ok(None) => {
                        break DisconnectReason::Error(anyhow::anyhow!("WebSocket closed by server"));
                    }
                    Err(e) => {
                        break DisconnectReason::Error(e.context("WebSocket recv error"));
                    }
                }
            }
            _ = presence_heartbeat.tick() => {
                let h = http.clone();
                tokio::spawn(async move {
                    if let Err(e) = crate::api::presence::heartbeat(&h).await {
                        tracing::warn!("Presence heartbeat failed: {:#}", e);
                    }
                });
            }
            _ = &mut second_report, if !second_sent => {
                second_sent = true;
                awaiting_ack = report_activity(&mut ws, &cv_base, reported_locked, &mut msg_id, &mut cv_n).await.or(awaiting_ack);
            }
            changed = presence.changed() => {
                if changed.is_err() { continue; }
                let locked = presence.borrow().locked;
                if locked != reported_locked {
                    if locked {
                        // Locking is reported at once.
                        unlock_debounce = None;
                        reported_locked = true;
                        awaiting_ack = report_activity(&mut ws, &cv_base, true, &mut msg_id, &mut cv_n).await.or(awaiting_ack);
                    } else {
                        unlock_debounce = Some(Box::pin(time::sleep(Duration::from_secs(1))));
                    }
                }
            }
            _ = async { unlock_debounce.as_mut().unwrap().await }, if unlock_debounce.is_some() => {
                unlock_debounce = None;
                if !presence.borrow().locked && reported_locked {
                    reported_locked = false;
                    awaiting_ack = report_activity(&mut ws, &cv_base, false, &mut msg_id, &mut cv_n).await.or(awaiting_ack);
                    // Unlocked: Teams' state-change publish of the current pair.
                    let h = http.clone();
                    tokio::spawn(async move {
                        if let Err(e) = crate::api::presence::publish_state(&h).await {
                            tracing::warn!("Presence publish failed: {:#}", e);
                        }
                    });
                }
            }
            _ = async {
                let (_, at) = awaiting_ack.expect("guarded");
                time::sleep_until((at + Duration::from_secs(10)).into()).await
            }, if awaiting_ack.is_some() => {
                break DisconnectReason::Error(anyhow::anyhow!("user.activity not acknowledged in 10 s"));
            }
            _ = heartbeat.tick() => {
                if let Err(e) = ws.send_text("2::").await {
                    break DisconnectReason::Error(e.context("Heartbeat send failed"));
                }
            }
            _ = &mut re_register_deadline => {
                tracing::info!("Re-registering with registrar (TTL refresh)");
                if personal {
                    let (h, tok, surl, ep) = (
                        http.clone(),
                        skype_token_str.to_string(),
                        session.surl.clone(),
                        epid.clone(),
                    );
                    tokio::spawn(async move {
                        if let Err(e) = registrar::register_personal(&h, &tok, &surl, &ep).await {
                            tracing::warn!("Re-registration failed: {:#}", e);
                        }
                    });
                } else if let Some(ref reg_url) = session.registrar_url {
                    let http2 = http.clone();
                    let tok = skype_token_str.to_string();
                    let surl = session.surl.clone();
                    let reg = reg_url.clone();
                    let ep = epid.clone();
                    let btt = opts.better_together.then(|| session.surl.clone());
                    tokio::spawn(async move {
                        if let Err(e) = registrar::register_all(&http2, &tok, &reg, &surl, Some(&ep), btt.as_deref()).await {
                            tracing::warn!("Re-registration failed: {:#}", e);
                        }
                    });
                }
                // Reset the timer for another cycle.
                re_register_deadline = Box::pin(time::sleep(re_register_interval));
            }
            _ = &mut session_deadline => {
                if defer_rotation() {
                    session_deadline = Box::pin(time::sleep(ROTATION_RETRY));
                    continue;
                }
                tracing::info!("Session max age reached (1h), forcing reconnect for fresh session");
                break DisconnectReason::Error(anyhow::anyhow!("Session max age reached"));
            }
            _ = shutdown() => {
                if opts.console { println!("Shutting down..."); }
                break DisconnectReason::Shutdown;
            }
        }
    };

    // If we were connected long enough, signal stability so caller resets backoff.
    // We do this by returning Ok (the caller pattern-matches on it).
    if connected_at.elapsed() >= stability_threshold {
        // Reset backoff indirectly: caller sees Ok and resets.
        // But we still need to convey the reason.
        // Use Ok for both shutdown and stable-error cases.
        return Ok(disconnect_reason);
    }

    match disconnect_reason {
        DisconnectReason::Shutdown => Ok(DisconnectReason::Shutdown),
        DisconnectReason::Error(e) => Err(e),
    }
}

/// This socket's Better Together endpoint, once registered: (the
/// session's `url`, the registrar's URL).
static BETTER_TOGETHER: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

/// This process's Better Together endpoint (its calling registration id
/// and `<url>bettertogether/send`) and the registrar that lists the
/// user's others, once the socket is up.
pub fn better_together_endpoint() -> Option<(crate::api::better_together::Endpoint, String)> {
    let (surl, registrar) = BETTER_TOGETHER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()?;
    let ep = crate::api::better_together::Endpoint::from_surl(
        registrar::calling_registration_id(),
        &surl,
    );
    let registrar = if registrar.is_empty() {
        crate::api::better_together::REGISTRAR_URL.to_string()
    } else {
        registrar
    };
    Some((ep, registrar))
}

/// Developer aid: with `OST_TROUTER_DUMP_DIR` set, every frame is written
/// there (one file each, owner-only). Frames carry message text and call
/// links, so this is for local protocol work only and is off by default.
fn dump_frame(frame: &str) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let Some(dir) = crate::dev_env("OST_TROUTER_DUMP_DIR") else {
        return;
    };
    let n = N.fetch_add(1, Ordering::Relaxed);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let path = std::path::Path::new(&dir).join(format!("{ts}-{n:05}.txt"));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    if let Ok(mut f) = opts.open(path) {
        use std::io::Write;
        let _ = f.write_all(frame.as_bytes());
    }
}

/// Handle an incoming socket.io frame.
async fn handle_frame(frame: &str, http: &reqwest::Client, skype_token: &str, opts: ListenOptions) {
    use crate::event_hub::{EventKind, publish};
    // Stdout output belongs to the CLI only.
    macro_rules! say {
        ($($t:tt)*) => { if opts.console { println!($($t)*); } };
    }
    dump_frame(frame);
    // socket.io framing:
    // 1:: — handshake (handled above)
    // 2:: — heartbeat ping (server)
    // 3::: — ephemeral message
    // 5:X::{json} — event
    // 6:X+::{json} — ack event

    if frame.starts_with("2::") {
        tracing::debug!("Heartbeat ping from server");
        return;
    }

    if frame.starts_with("5:::") || frame.starts_with("5:") {
        // Socket.IO v1 event frame: 5:ACK_ID:ENDPOINT:JSON
        // Ack (6:ID::) is sent automatically by recv_frame() in websocket.rs.
        // Here we just extract the JSON payload after the `::` separator.
        let after_5 = &frame[2..]; // skip "5:"
        let json_str = after_5
            .find("::")
            .map(|pos| &after_5[pos + 2..])
            .filter(|s| s.starts_with('{'));

        if let Some(json_str) = json_str {
            let is_call = frame.contains("NGCallManagerWin");
            let prefix = if is_call {
                "[CALL]"
            } else if frame.contains("SkypeSpacesWeb") {
                "[CALL-INFO]"
            } else {
                "[MSG]"
            };
            say!("{} Event: {}", prefix, json_str);

            if is_call {
                let body = unwrap_call_payload(json_str);
                if is_internal_call_event(&body) {
                    tracing::warn!("dropped a pushed call event on one of OST's own paths");
                    return;
                }
                publish(EventKind::Call, body.clone());
                if opts.auto_answer {
                    handle_call_event(&body, http, skype_token).await;
                }
            } else if let Some(ev) = chat_event_json(json_str) {
                publish(EventKind::Chat, ev);
            }
        } else {
            say!("Frame: {}", frame);
        }
        return;
    }

    if frame.starts_with("6:") {
        if let Some(json_start) = frame.find(":::{") {
            let json_str = &frame[json_start + 3..];
            say!("Ack: {}", json_str);
        } else {
            say!("Ack frame: {}", frame);
        }
        return;
    }

    // Room remote session messages (to the links a session was accepted
    // or started with), acknowledged at once.
    if let Some((url, body)) = room_remote_frame(frame) {
        tracing::info!("room remote message received");
        publish(
            EventKind::RoomRemote,
            serde_json::json!({ "url": url, "body": body }).to_string(),
        );
        return;
    }

    // Better Together commands from the user's other Teams devices, once
    // acknowledged (the socket answered them already).
    if let Some((status, _)) = better_together_ack(frame) {
        if status == crate::api::better_together::STATUS_OK
            && let Some((_, body)) = frame.strip_prefix("3:::").and_then(data_frame_body)
        {
            tracing::info!("Better Together command received");
            publish(EventKind::BetterTogether, body);
        } else {
            tracing::info!(status, "Better Together command turned down");
        }
        return;
    }

    // Chat-service pushes arrive as HTTP-over-WebSocket data frames.
    if let Some(payload) = frame.strip_prefix("3:::") {
        if let Some(body) = data_frame_call(payload).map(|b| unwrap_call_payload(&b)) {
            if is_internal_call_event(&body) {
                tracing::warn!("dropped a pushed call event on one of OST's own paths");
                return;
            }
            say!("[CALL] Event: {}", body);
            publish(EventKind::Call, body.clone());
            if opts.auto_answer {
                handle_call_event(&body, http, skype_token).await;
            }
            return;
        }
        if let Some(ev) = data_frame_event(payload) {
            say!("[CHAT] Event: {}", ev);
            publish(EventKind::Chat, ev);
            return;
        }
    }

    if let Some(payload) = frame.strip_prefix("3:::") {
        // Unrecognised push: log only where it was sent, never its body.
        if let Some((url, _)) = data_frame_body(payload) {
            tracing::info!(%url, "unhandled data frame");
        }
    }
    say!("Frame: {}", frame);
}

/// The `callAgentPath` prefix of the call events OST publishes itself
/// from the meeting's data channel (`ost/controlInput/`,
/// `ost/screenControl/`, `ost/transcript/`…). The desktop dispatches on
/// these paths, so a push from the network must never carry one.
const INTERNAL_PATH_PREFIX: &str = "ost/";

/// How long the hourly session rotation waits while a call is on.
const ROTATION_RETRY: Duration = Duration::from_secs(300);

/// Whether the hourly session rotation waits: a call's events (its roster,
/// screen sharing, control, the lobby) are pushed to the Trouter address
/// the call was set up with, and a new session has a new one, so rotating
/// mid-call would cut the call off from its own updates until it ends.
fn defer_rotation() -> bool {
    let in_call = rotation_waits_for(crate::api::presence::changes().borrow().call);
    if in_call {
        tracing::info!("Trouter session rotation deferred: a call is on");
    }
    in_call
}

fn rotation_waits_for(call: crate::api::presence::CallState) -> bool {
    call != crate::api::presence::CallState::NotInCall
}

/// A pushed call event that would pass for one of OST's own: its
/// `callAgentPath` (top level, as `data_frame_call` builds it or a `5:`
/// frame carries it) is under `ost/`, or the text names such a path
/// anywhere (the desktop matches the path as text).
pub(crate) fn is_internal_call_event(body: &str) -> bool {
    if body.contains(&format!("\"callAgentPath\":\"{INTERNAL_PATH_PREFIX}")) {
        return true;
    }
    serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| {
        v.get("callAgentPath")
            .and_then(|p| p.as_str())
            .is_some_and(|p| p.trim_start_matches('/').starts_with(INTERNAL_PATH_PREFIX))
    })
}

/// Decode one Trouter `3:::` data frame payload
/// (`{id, method, url, headers, body}`) into the pushed chat-service
/// event JSON. Only chat-service events (`resourceType` / `resource` /
/// `eventMessages`) are returned; anything else is None.
pub fn data_frame_event(payload: &str) -> Option<String> {
    let (_, body) = data_frame_body(payload)?;
    chat_event_json(&body)
}

/// Decode a `3:::` data frame carrying call signalling (an invitation or
/// another call-controller callback) into its JSON body.
pub fn data_frame_call(payload: &str) -> Option<String> {
    let (url, body) = data_frame_body(payload)?;
    // Callbacks we registered for a call (`…/callAgent/<ep>/<id>/call/end/`
    // and friends) carry call-state changes; tag them with their path.
    if let Some(i) = url.find("/callAgent/") {
        let path = url[i + "/callAgent/".len()..]
            .splitn(3, '/')
            .nth(2)
            .unwrap_or_default()
            .to_string();
        let body: serde_json::Value =
            serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
        // A placed call's callbacks carry its tag (`…/x<tag>/callAgent/…`).
        let tag = url[..i]
            .rsplit('/')
            .next()
            .and_then(|seg| seg.strip_prefix('x'))
            .filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_hexdigit()));
        let mut v = serde_json::json!({ "callAgentPath": path, "body": body });
        if let Some(t) = tag {
            v["callTag"] = serde_json::json!(t);
        }
        return Some(v.to_string());
    }
    let is_call = url.contains("NGCallManagerWin")
        || body.contains("\"callInvitation\"")
        || is_call_controller_event(&body);
    is_call.then_some(body)
}

/// A call controller's wrapped notification (`{evt, gp}` or `{evt, cp}`):
/// how an incoming call reaches a personal account's calling socket (posted
/// to the socket's own path, `…/v4/f/<id>/`, for its `SkypeSpacesWeb`
/// registration; captured from Teams for personal use 2026-11-28).
fn is_call_controller_event(body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| {
        v.get("evt").is_some_and(|e| e.is_u64())
            && (v.get("gp").is_some_and(|p| p.is_string())
                || v.get("cp").is_some_and(|p| p.is_string()))
    })
}

/// Call-controller events wrap the notification as `{callId, callerId,
/// evt, cp}` with `cp` = base64 + gzip JSON (or `gp` = base64 JSON).
/// Return the inner notification, or the input unchanged.
pub fn unwrap_call_payload(json: &str) -> String {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return json.to_string();
    };
    if let Some(cp) = v.get("cp").and_then(|c| c.as_str())
        && let Some(inner) = gunzip_base64(cp)
    {
        return inner;
    }
    if let Some(gp) = v.get("gp").and_then(|c| c.as_str()) {
        use base64::Engine;
        if let Some(inner) = base64::engine::general_purpose::STANDARD
            .decode(gp.trim())
            .ok()
            .and_then(|raw| String::from_utf8(raw).ok())
        {
            return inner;
        }
    }
    json.to_string()
}

/// The body the Teams client returns in its Trouter reply to a pushed
/// call acceptance (its "synchronous Trouter response"). The Call
/// Controller waits for this acknowledgement in the reply itself and ends
/// the call with 408/10056 after 30 s without it, even when the same
/// acknowledgement is also POSTed to the acceptance's link.
pub(crate) fn sync_reply(frame: &str) -> Option<(u16, String)> {
    if let Some(ack) = better_together_ack(frame) {
        return Some(ack);
    }
    sync_reply_body(frame).map(|b| (200, b))
}

/// A message to one of our room remote session links (SlimCore's
/// session callbacks): its path and JSON body.
fn room_remote_frame(frame: &str) -> Option<(String, serde_json::Value)> {
    let payload = frame.strip_prefix("3:::")?;
    let (url, body) = data_frame_body(payload)?;
    let ours = crate::api::room_remote::is_session_path(&url)
        || (crate::api::better_together::is_trouter_url(&url)
            && crate::api::room_remote::is_session_message(&body));
    if !ours {
        return None;
    }
    let body = serde_json::from_str(&body).unwrap_or(serde_json::Value::String(body));
    Some((url, body))
}

/// Teams' acknowledgement of a Better Together command, sent in the
/// Trouter reply (SlimCore's sendIncomingCommandResponse).
fn better_together_ack(frame: &str) -> Option<(u16, String)> {
    let payload = frame.strip_prefix("3:::")?;
    let (url, body) = data_frame_body(payload)?;
    if crate::api::room_remote::is_session_path(&url)
        || (crate::api::better_together::is_trouter_url(&url)
            && crate::api::room_remote::is_session_message(&body))
    {
        return Some(crate::api::room_remote::acknowledgement(&url, &body));
    }
    if !crate::api::better_together::is_trouter_url(&url) {
        return None;
    }
    let own = Some(registrar::calling_registration_id().to_string());
    Some(crate::api::better_together::acknowledgement(
        &body,
        own.as_deref(),
    ))
}

pub(crate) fn sync_reply_body(frame: &str) -> Option<String> {
    let payload = frame.strip_prefix("3:::")?;
    let (url, body) = data_frame_body(payload)?;
    if !url.trim_end_matches('/').ends_with("call/acceptance") {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    v.get("callAcceptance")?;
    let endpoint_id = url.split("/callAgent/").nth(1)?.split('/').next()?;
    let (surl, _) = current_endpoint()?;
    Some(acceptance_ack_body(&tagged_base(&surl, &url), endpoint_id).to_string())
}

/// The callback base a pushed request came to: ours, plus the call's own
/// tag segment (`…/x<tag>/callAgent/…`) when it has one, so the links we
/// hand back reach that call (as Teams' acknowledgement links share its
/// callbacks' base).
fn tagged_base(surl: &str, url: &str) -> String {
    let before = url.split("/callAgent/").next().unwrap_or_default();
    let tag = before.rsplit('/').next().filter(|s| {
        s.len() > 1 && s.starts_with('x') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
    });
    match tag {
        Some(t) => format!("{}/{t}/", surl.trim_end_matches('/')),
        None => surl.to_string(),
    }
}

/// `callAcceptanceAcknowledgement` with the links Teams sends back.
pub(crate) fn acceptance_ack_body(surl: &str, endpoint_id: &str) -> serde_json::Value {
    let tc = |path: &str| crate::calling::signaling::trouter_callback(surl, endpoint_id, path);
    serde_json::json!({
        "callAcceptanceAcknowledgement": {
            "links": {
                "mediaRenegotiation": tc("call/mediaRenegotiation/"),
                "transfer": tc("call/transfer/"),
                "replacement": tc("call/replacement/"),
                "balanceUpdate": tc("call/balanceUpdate/"),
                "retargetCompletion": tc("call/retargetCompletion/"),
                "controlVideoStreaming": tc("call/controlVideoStreaming/"),
                "updateMediaDescriptions": tc("call/updateMediaDescriptions")
            }
        }
    })
}

/// The request URL and decoded body text of a `3:::` data frame. `body`
/// sits top-level or under `data` depending on the Trouter version; it is
/// an object, plain JSON text, or base64 + gzip
/// (`X-Microsoft-Skype-Content-Encoding: gzip`, also tried when the plain
/// body isn't JSON).
fn data_frame_body(payload: &str) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(payload).ok()?;
    let obj = v.as_object()?;
    let field = |m: &serde_json::Map<String, serde_json::Value>, name: &str| {
        m.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    };
    let data = field(obj, "data").and_then(|d| d.as_object().cloned());
    let body_val = field(obj, "body").or_else(|| data.as_ref().and_then(|d| field(d, "body")))?;
    let url = field(obj, "url")
        .or_else(|| data.as_ref().and_then(|d| field(d, "url")))
        .and_then(|u| u.as_str().map(str::to_string))
        .unwrap_or_default();
    if body_val.is_object() {
        return Some((url, body_val.to_string()));
    }
    let body = body_val.as_str()?;
    let gzip_header = field(obj, "headers")
        .and_then(|h| h.as_object().cloned())
        .is_some_and(|h| {
            h.iter().any(|(k, v)| {
                k.eq_ignore_ascii_case("X-Microsoft-Skype-Content-Encoding")
                    && v.as_str()
                        .is_some_and(|s| s.to_ascii_lowercase().contains("gzip"))
            })
        });
    let plain = (!gzip_header && serde_json::from_str::<serde_json::Value>(body).is_ok())
        .then(|| body.to_string());
    let text = plain.or_else(|| gunzip_base64(body))?;
    Some((url, text))
}

/// How many `cp` / `gp` wrappers a pushed chat event may come in (Teams
/// wraps once; more is a payload built to nest).
const MAX_WRAPPING: usize = 2;

fn chat_event_json(text: &str) -> Option<String> {
    chat_event_json_at(text, 0)
}

fn chat_event_json_at(text: &str, depth: usize) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    // Wrapped payloads (as the Teams clients unwrap them): `cp` = base64 +
    // gzip JSON, `gp` = base64 JSON.
    if let Some(cp) = v.get("cp").and_then(|c| c.as_str()) {
        if depth >= MAX_WRAPPING {
            return None;
        }
        return gunzip_base64(cp).and_then(|t| chat_event_json_at(&t, depth + 1));
    }
    if let Some(gp) = v.get("gp").and_then(|c| c.as_str()) {
        if depth >= MAX_WRAPPING {
            return None;
        }
        use base64::Engine;
        let raw = base64::engine::general_purpose::STANDARD
            .decode(gp.trim())
            .ok()?;
        return chat_event_json_at(&String::from_utf8(raw).ok()?, depth + 1);
    }
    let is_chat = v.as_object()?.keys().any(|k| {
        k.eq_ignore_ascii_case("resourceType")
            || k.eq_ignore_ascii_case("resource")
            || k.eq_ignore_ascii_case("eventMessages")
    });
    is_chat.then(|| text.to_string())
}

/// The most a gzipped push may inflate to. Teams' largest pushes (a big
/// meeting's roster) are a few hundred kilobytes; a small gzip stream can
/// inflate to gigabytes.
const MAX_GUNZIPPED: u64 = 16 * 1024 * 1024;

fn gunzip_base64(body: &str) -> Option<String> {
    use base64::Engine;
    use std::io::Read;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(body.trim())
        .ok()?;
    let mut out = String::new();
    // One byte past the cap tells a payload that fits from one cut short.
    flate2::read::GzDecoder::new(&raw[..])
        .take(MAX_GUNZIPPED + 1)
        .read_to_string(&mut out)
        .ok()?;
    if out.len() as u64 > MAX_GUNZIPPED {
        tracing::warn!("dropped a push that inflates past {MAX_GUNZIPPED} bytes");
        return None;
    }
    Some(out)
}

/// Handle a call event from Trouter: print the invitation and auto-answer
/// (the CLI's test mode). The call stays up, logging media statistics,
/// until the process exits.
async fn handle_call_event(json_str: &str, http: &reqwest::Client, skype_token: &str) {
    let Some(call) = calling::incoming::IncomingCall::parse(json_str) else {
        tracing::debug!("Call event is not an invitation");
        return;
    };
    println!(
        "  Incoming call from: {} ({})",
        call.caller_name(),
        call.caller_id().as_deref().unwrap_or("?")
    );
    if let Some(id) = call.call_id() {
        println!("  Call ID: {}", id);
    }
    let video = call.has_video();
    println!("  Auto-answering call (video: {video})...");
    match calling::incoming::answer(http, skype_token, call, video, true).await {
        Ok(active) => {
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    if let Some(s) = active.audio_stats().await {
                        tracing::info!(
                            "Audio stats: sent={}, recv={} ({} bytes)",
                            s.packets_sent,
                            s.packets_received,
                            s.bytes_received
                        );
                    }
                    if let Some(v) = active.video_stats().await {
                        tracing::info!(
                            "Video stats: sent={} pkts/{} frames, recv={} pkts/{} frames",
                            v.packets_sent,
                            v.frames_sent,
                            v.packets_received,
                            v.frames_received
                        );
                    }
                }
            });
        }
        Err(e) => tracing::warn!("Failed to answer call: {:#}", e),
    }
}

/// Send Teams' `user.activity` report (`active` unless the machine is
/// locked) asking for an ack; the id and send time to wait on.
async fn report_activity(
    ws: &mut websocket::TrouterSocket,
    cv_base: &str,
    locked: bool,
    msg_id: &mut u32,
    cv_n: &mut u32,
) -> Option<(u32, Instant)> {
    *msg_id += 1;
    *cv_n += 1;
    let activity = serde_json::json!({
        "name": "user.activity",
        "args": [{"state": if locked { "inactive" } else { "active" }, "cv": format!("{cv_base}.0.{cv_n}")}],
    });
    match ws.send_text(&format!("5:{}+::{}", msg_id, activity)).await {
        Ok(()) => Some((*msg_id, Instant::now())),
        Err(e) => {
            tracing::warn!("user.activity send failed: {:#}", e);
            None
        }
    }
}

#[cfg(test)]
mod data_frame_tests {
    use super::{acceptance_ack_body, data_frame_event, sync_reply_body};

    fn frame(body: &str, headers: serde_json::Value) -> String {
        serde_json::json!({"id": 7, "method": "POST", "url": "/v4/f/x/messaging",
            "headers": headers, "body": body})
        .to_string()
    }

    #[test]
    fn data_frame_plain_chat_event_is_published() {
        let ev = r#"{"resourceType":"NewMessage","resource":{"id":"1","clientmessageid":"9"}}"#;
        let got = data_frame_event(&frame(ev, serde_json::json!({}))).unwrap();
        assert_eq!(got, ev);
    }

    #[test]
    fn data_frame_gzip_body_is_decoded() {
        use base64::Engine;
        use std::io::Write;
        let ev = r#"{"eventMessages":[{"resourceType":"NewMessage","resource":{"id":"2"}}]}"#;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(ev.as_bytes()).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD.encode(enc.finish().unwrap());
        let hdr = serde_json::json!({"X-Microsoft-Skype-Content-Encoding": "gzip"});
        assert_eq!(data_frame_event(&frame(&b64, hdr)).as_deref(), Some(ev));
        // Header missing: the base64+gzip fallback still decodes.
        assert_eq!(
            data_frame_event(&frame(&b64, serde_json::json!({}))).as_deref(),
            Some(ev)
        );
    }

    #[test]
    fn data_frame_body_under_data_or_as_object() {
        let ev = r#"{"resourceType":"NewMessage","resource":{"id":"3"}}"#;
        let nested = serde_json::json!({"id": 9, "data": {"body": ev}}).to_string();
        assert_eq!(data_frame_event(&nested).as_deref(), Some(ev));
        let obj = serde_json::json!({"id": 9, "body": {"resourceType": "NewMessage"}}).to_string();
        assert!(data_frame_event(&obj).unwrap().contains("NewMessage"));
    }

    #[test]
    fn data_frame_cp_and_gp_wrappers_are_unwrapped() {
        use base64::Engine;
        use std::io::Write;
        let ev = r#"{"type":"EventMessage","resourceType":"NewMessage","resource":{"id":"4"}}"#;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(ev.as_bytes()).unwrap();
        let cp = base64::engine::general_purpose::STANDARD.encode(enc.finish().unwrap());
        let body = serde_json::json!({"cp": cp}).to_string();
        assert_eq!(
            data_frame_event(&frame(&body, serde_json::json!({}))).as_deref(),
            Some(ev)
        );
        let gp = base64::engine::general_purpose::STANDARD.encode(ev);
        let body = serde_json::json!({"gp": gp}).to_string();
        assert_eq!(
            data_frame_event(&frame(&body, serde_json::json!({}))).as_deref(),
            Some(ev)
        );
    }

    #[test]
    fn data_frame_non_chat_payloads_are_skipped() {
        assert!(
            data_frame_event(&frame(r#"{"callNotification":{}}"#, serde_json::json!({}))).is_none()
        );
        assert!(data_frame_event("not json").is_none());
        assert!(data_frame_event(r#"{"id":1,"status":200}"#).is_none());
    }

    #[test]
    fn acceptance_ack_links_point_back_at_us() {
        let b = acceptance_ack_body("https://t.example/v4/f/abc/", "ep-1");
        let link = b
            .pointer("/callAcceptanceAcknowledgement/links/mediaRenegotiation")
            .and_then(|l| l.as_str())
            .unwrap();
        assert!(link.starts_with("https://t.example/v4/f/abc/callAgent/ep-1/"));
        assert!(link.ends_with("/call/mediaRenegotiation/"));
        // A tagged call's acknowledgement links keep its tag.
        assert_eq!(
            super::tagged_base(
                "https://t.example/v4/f/abc/",
                "/v4/f/abc/x996a465debe3/callAgent/ep-1/h/call/acceptance/"
            ),
            "https://t.example/v4/f/abc/x996a465debe3/"
        );
        assert_eq!(
            super::tagged_base(
                "https://t.example/v4/f/abc/",
                "/v4/f/abc/callAgent/ep-1/h/call/acceptance/"
            ),
            "https://t.example/v4/f/abc/"
        );
        // Only call acceptances get a reply body.
        let other = r#"3:::{"id":3,"url":"/v4/f/abc/callAgent/ep-1/h/call/progress/","body":"{}"}"#;
        assert!(sync_reply_body(other).is_none());
    }

    #[test]
    fn data_frame_call_invitations_are_recognised() {
        use super::data_frame_call;
        let inv = r#"{"callInvitation":{"links":{"acceptance":"https://cc/a"}}}"#;
        let by_url = serde_json::json!({"id": 3, "method": "POST",
            "url": "/v4/f/x/NGCallManagerWin", "headers": {}, "body": inv})
        .to_string();
        assert_eq!(data_frame_call(&by_url).as_deref(), Some(inv));
        // A chat event is not a call.
        let chat = frame(r#"{"resourceType":"NewMessage"}"#, serde_json::json!({}));
        assert!(data_frame_call(&chat).is_none());
    }

    #[test]
    fn call_payload_cp_wrapper_is_unwrapped() {
        use super::unwrap_call_payload;
        use base64::Engine;
        use std::io::Write;
        let inv = r#"{"callInvitation":{"links":{"acceptance":"https://cc/a"}}}"#;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(inv.as_bytes()).unwrap();
        let cp = base64::engine::general_purpose::STANDARD.encode(enc.finish().unwrap());
        let wrapped =
            serde_json::json!({"callId": "c", "callerId": "8:x", "evt": 107, "cp": cp}).to_string();
        assert_eq!(unwrap_call_payload(&wrapped), inv);
        assert_eq!(unwrap_call_payload(inv), inv);
    }

    #[test]
    fn a_placed_calls_callbacks_carry_its_tag() {
        use super::data_frame_call;
        let f = serde_json::json!({"id": 5, "method": "POST",
            "url": "/v4/f/abc/x0f3a9b2c4d5e/callAgent/ep-1/0a1b2c3d/conversation/conversationEnd/", "headers": {},
            "body": r#"{"code":0,"subCode":5012}"#})
        .to_string();
        let v: serde_json::Value = serde_json::from_str(&data_frame_call(&f).unwrap()).unwrap();
        assert_eq!(v["callAgentPath"], "conversation/conversationEnd/");
        assert_eq!(v["callTag"], "0f3a9b2c4d5e");
        // Untagged callbacks (answered calls) have none.
        let g = serde_json::json!({"id": 6, "method": "POST",
            "url": "/v4/f/abc/callAgent/ep-1/0a1b2c3d/call/end/", "headers": {}, "body": "{}"})
        .to_string();
        let w: serde_json::Value = serde_json::from_str(&data_frame_call(&g).unwrap()).unwrap();
        assert!(w.get("callTag").is_none());
    }

    #[test]
    fn call_agent_callbacks_are_tagged_with_their_path() {
        use super::data_frame_call;
        let f = serde_json::json!({"id": 4, "method": "POST",
            "url": "/v4/f/abc/callAgent/ep-1/0a1b2c3d/call/end/", "headers": {},
            "body": r#"{"callEnd":{"code":0}}"#})
        .to_string();
        let v: serde_json::Value = serde_json::from_str(&data_frame_call(&f).unwrap()).unwrap();
        assert_eq!(v["callAgentPath"], "call/end/");
        assert_eq!(v["body"]["callEnd"]["code"], 0);
    }

    /// A push on one of OST's own event paths (`ost/controlInput/`, which
    /// the desktop plays as keys and clicks) never reaches the event hub;
    /// a real callback does.
    #[tokio::test]
    async fn pushes_on_internal_paths_are_dropped() {
        let marker = uuid::Uuid::new_v4().to_string();
        let opts = super::ListenOptions {
            console: false,
            auto_answer: false,
            better_together: false,
        };
        let http = reqwest::Client::new();
        let data = |url: &str, body: serde_json::Value| {
            format!(
                "3:::{}",
                serde_json::json!({"id": 7, "method": "POST", "url": url, "headers": {}, "body": body.to_string()})
            )
        };
        let frames = [
            // A data frame posted to …/callAgent/<ep>/<id>/ost/controlInput/.
            data(
                "/v4/f/abc/callAgent/ep-1/0a1b2c3d/ost/controlInput/",
                serde_json::json!({"bytes": [0, 65, 0], "m": marker}),
            ),
            // The same under a placed call's tag.
            data(
                "/v4/f/abc/x0f3a/callAgent/ep-1/0a1b2c3d/ost/screenControl/",
                serde_json::json!({"type": "changed", "m": marker}),
            ),
            // A real path whose body names an internal one (the desktop
            // matches the path as text).
            data(
                "/v4/f/abc/callAgent/ep-1/0a1b2c3d/call/end/",
                serde_json::json!({"x": {"callAgentPath": "ost/controlInput/", "body": {"bytes": [0, 65, 0]}}, "m": marker}),
            ),
            // A socket.io event carrying the path at its top level.
            format!(
                "5:::{}",
                serde_json::json!({"callAgentPath": "ost/controlInput/", "body": {"bytes": [0, 65, 0]}, "via": "NGCallManagerWin", "m": marker})
            ),
            format!(
                "5:::{}",
                serde_json::json!({"callAgentPath": "/ost/transcript/", "via": "NGCallManagerWin", "m": marker})
            ),
        ];
        let mut rx = crate::event_hub::subscribe();
        for f in &frames {
            super::handle_frame(f, &http, "tok", opts).await;
        }
        let real = data(
            "/v4/f/abc/callAgent/ep-1/0a1b2c3d/call/end/",
            serde_json::json!({"callEnd": {"code": 0}, "m": marker}),
        );
        super::handle_frame(&real, &http, "tok", opts).await;
        let mut ours = Vec::new();
        loop {
            match rx.try_recv() {
                Ok(ev) if ev.json.contains(&marker) => ours.push(ev.json),
                Ok(_) | Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => {}
                Err(_) => break,
            }
        }
        assert_eq!(ours.len(), 1, "{ours:?}");
        assert!(ours[0].contains("\"callAgentPath\":\"call/end/\""));
    }

    #[test]
    fn internal_paths_are_recognized() {
        use super::is_internal_call_event;
        assert!(is_internal_call_event(
            r#"{"callAgentPath":"ost/controlInput/","body":{}}"#
        ));
        assert!(is_internal_call_event(
            r#"{ "callAgentPath" : "ost/rtt/" }"#
        ));
        assert!(!is_internal_call_event(
            r#"{"callAgentPath":"call/end/","body":{"text":"ost/x"}}"#
        ));
        assert!(!is_internal_call_event(r#"{"callInvitation":{}}"#));
    }

    fn gzip_base64(text: &[u8]) -> String {
        use base64::Engine;
        use std::io::Write;
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(text).unwrap();
        base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap())
    }

    #[test]
    fn gunzip_is_capped() {
        assert_eq!(
            super::gunzip_base64(&gzip_base64(b"{\"a\":1}")).as_deref(),
            Some("{\"a\":1}")
        );
        let fits = vec![b' '; super::MAX_GUNZIPPED as usize];
        assert_eq!(
            super::gunzip_base64(&gzip_base64(&fits)).map(|s| s.len()),
            Some(fits.len())
        );
        let bomb = vec![b' '; super::MAX_GUNZIPPED as usize + 1];
        assert!(super::gunzip_base64(&gzip_base64(&bomb)).is_none());
    }

    #[test]
    fn chat_event_wrapping_is_depth_limited() {
        use base64::Engine;
        let gp = |inner: &str| {
            serde_json::json!({"gp": base64::engine::general_purpose::STANDARD.encode(inner)})
                .to_string()
        };
        let cp = |inner: &str| serde_json::json!({"cp": gzip_base64(inner.as_bytes())}).to_string();
        let ev = r#"{"resourceType":"NewMessage","resource":{}}"#;
        assert_eq!(super::chat_event_json(ev).as_deref(), Some(ev));
        assert_eq!(super::chat_event_json(&gp(ev)).as_deref(), Some(ev));
        assert_eq!(super::chat_event_json(&cp(ev)).as_deref(), Some(ev));
        assert_eq!(super::chat_event_json(&gp(&cp(ev))).as_deref(), Some(ev));
        assert!(super::chat_event_json(&gp(&gp(&gp(ev)))).is_none());
        assert!(super::chat_event_json(&cp(&cp(&cp(ev)))).is_none());
    }
}

#[cfg(test)]
mod rotation_tests {
    use super::rotation_waits_for;
    use crate::api::presence::CallState;

    /// The hourly rotation waits during a call (its pushes go to this
    /// session's address) and goes ahead otherwise.
    #[test]
    fn session_rotation_waits_for_a_call() {
        assert!(rotation_waits_for(CallState::InCall));
        assert!(rotation_waits_for(CallState::Presenting));
        assert!(!rotation_waits_for(CallState::NotInCall));
    }
}
