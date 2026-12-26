// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' media relays: where they are, the credentials for them, and the
//! candidates a call gathers from them, as Teams' calling stack does
//! (calling-pluginless 26304: the RelayManager `t$` with its TRAP token
//! fetcher `a$`, its relay configuration from `relayConfigProvider`, and
//! the iceServers builder `H2`).
//!
//! - **Where:** Teams' built-in relay configuration (`relayConfig` in its
//!   prod config): `default.relay.teams.microsoft.com`, UDP 3478, TCP 443
//!   and TLS 443, realm "rtcmedia". Teams makes one RTCIceServer of it,
//!   `turn:…:3478?transport=udp`, `turn:…:443?transport=tcp` and
//!   `turns:…:443` in that order, with the TRAP token's username and
//!   password.
//! - **Credentials:** a TRAP token, `GET https://teams.microsoft.com/trap/tokens`
//!   with `api-version: 2`, a `traceparent`, `X-MS-Migration: True` and the
//!   calling token (`Authorization: Bearer` with the IC3 token for a work
//!   account, `X-Skypetoken` for a personal one; a 401 naming the other
//!   kind is tried once with it). The answer is
//!   `{expires, tokens: [{realm, username, password}]}`, or one such token
//!   flat. It is kept and fetched again after
//!   max(expires − 9720 min, expires × 4 %) seconds (Teams'
//!   `earlyRefreshMinutes` and `earlyRefreshPercentage`); it is fetched
//!   once the push channel is up (Teams fetches it when its account
//!   configuration arrives), so a call doesn't wait for it.
//! - **Candidates:** the server-reflexive one from a STUN Binding to the
//!   relay's UDP port from the call's own socket (WebRTC asks each UDP
//!   TURN server as a STUN server; Teams' relays answer without
//!   credentials), and one relay candidate from a TURN allocation (super::
//!   turn) on UDP, TCP and TLS at once, UDP preferred. Teams' 1:1 calls
//!   send their SDP once the first relay candidate is there, else once
//!   gathering ends or after 20 s (`webrtcIceGatheringTimeoutMs`); a
//!   failed TRAP fetch leaves the call without relays ("failed to retrieve
//!   relays"), never failing it.
//!
//! - **Policy:** Teams' `iceTransportPolicy` is `all` unless a call is
//!   `NoDirectConnection` (or its config forces one); under `relay` it
//!   gathers, offers and checks relay candidates only and asks no STUN
//!   server. OST uses `all`; a test-harness build takes
//!   `OST_ICE_TRANSPORT_POLICY=relay` ([`ice_policy`]) and
//!   `OST_TURN_TRANSPORTS=udp,tcp,tls` (a subset) to prove each relayed
//!   path.
//!
//! No Google (or other third-party) STUN server is asked: Teams asks none.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::net::UdpSocket;

use super::call_account::CallKey;
use super::ice::{self, CandidateType, IceCandidate, Transport};
use super::turn::{self, TurnClient, TurnServer, TurnTransport};

/// Teams' TRAP token service (`Service.tokenUrl`).
pub const TOKEN_URL: &str = "https://teams.microsoft.com/trap/tokens";
/// Teams' relays (`Relay.Turn.fqdns`) and their ports (`udpPort`,
/// `tcpPort`, `tlsPort`).
pub const RELAY_FQDN: &str = "default.relay.teams.microsoft.com";
pub const UDP_PORT: u16 = 3478;
pub const TCP_PORT: u16 = 443;
pub const TLS_PORT: u16 = 443;
/// The relays' realm (`Relay.Turn.realm`, Teams' default `"rtcmedia"`):
/// the TRAP token for it is the one used.
pub const REALM: &str = "rtcmedia";
/// Teams' token refresh (`Token.earlyRefreshMinutes`, `…Percentage`).
const EARLY_REFRESH_MINUTES: u64 = 9720;
const EARLY_REFRESH_PERCENTAGE: u64 = 4;
/// How long a call waits for its first relay candidate before its SDP
/// goes without one (Teams' `webrtcIceGatheringTimeoutMs`).
pub const GATHERING_TIMEOUT: Duration = Duration::from_secs(20);
/// How long the relay's STUN answer is waited for (Teams'
/// `webrtcIceGatheringStunTimeoutMs`).
pub const STUN_TIMEOUT: Duration = Duration::from_secs(5);
/// The TRAP request's limit (Teams sets none of its own).
const TOKEN_TIMEOUT: Duration = Duration::from_secs(10);
/// A TCP or TLS relay that is ready first waits this long for the UDP one
/// (a round trip or two more): media relayed over UDP doesn't stall
/// behind a lost TCP segment.
pub const UDP_GRACE: Duration = Duration::from_secs(1);

/// The relay candidate's foundation, as Teams desktop numbers its own
/// candidates (1 host, 3 UDP relay).
pub const RELAY_FOUNDATION: &str = "3";

/// The relay candidate's priority by how the relay is reached: Teams
/// desktop's own relay candidates' (its offers: UDP 184548351, type
/// preference 10 and local preference 65531; TCP-ACT 174846975; TCP-PASS
/// 174455295, here for TLS, the last resort).
pub fn relay_priority(transport: TurnTransport) -> u32 {
    match transport {
        TurnTransport::Udp => 184_548_351,
        TurnTransport::Tcp => 174_846_975,
        TurnTransport::Tls => 174_455_295,
    }
}

/// Teams' ICE transport policy (`iceTransportPolicy` on its
/// RTCPeerConnection): `all` gathers and uses host, server-reflexive and
/// relay candidates; `relay` only relay ones. Teams sets `relay` when a
/// call's media configuration says `NoDirectConnection`
/// (`setSessionIceTransportPolicy`), or when its config forces it
/// (`iceTransportPolicyForced`); its STUN use is then off (`useStun` is
/// false under `relay`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IcePolicy {
    All,
    Relay,
}

/// The ICE transport policy calls use: `all`, as Teams' default. A
/// test-harness build (the `dev-hooks` feature) takes
/// `OST_ICE_TRANSPORT_POLICY=relay`, as Teams' `iceTransportPolicyForced`,
/// to prove the relayed path; a normal build never reads it.
pub fn ice_policy() -> IcePolicy {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(p) = test_route::policy() {
        return p;
    }
    match crate::dev_env_string("OST_ICE_TRANSPORT_POLICY").as_deref() {
        Some("relay") => IcePolicy::Relay,
        _ => IcePolicy::All,
    }
}

/// The relay transports tried, from a list like "tcp,tls" (unknown names
/// ignored); None when it names none.
pub fn parse_transports(list: &str) -> Option<Vec<TurnTransport>> {
    let t: Vec<TurnTransport> = list
        .split(',')
        .filter_map(|n| match n.trim().to_ascii_lowercase().as_str() {
            "udp" => Some(TurnTransport::Udp),
            "tcp" => Some(TurnTransport::Tcp),
            "tls" => Some(TurnTransport::Tls),
            _ => None,
        })
        .collect();
    (!t.is_empty()).then_some(t)
}

/// The relay transports a test-harness build is limited to
/// (`OST_TURN_TRANSPORTS=tcp,tls`, say, to prove TURN over TCP or TLS 443
/// without blocking UDP); all of Teams' otherwise.
fn allowed_transports() -> Option<Vec<TurnTransport>> {
    parse_transports(&crate::dev_env_string("OST_TURN_TRANSPORTS")?)
}

/// Where Teams' relays are, and where their credentials come from.
#[derive(Clone, Debug, PartialEq)]
pub struct Relays {
    /// The TURN servers in Teams' order: UDP, TCP, TLS.
    pub servers: Vec<TurnServer>,
    pub token_url: String,
}

impl Relays {
    /// Teams' own relays.
    pub fn teams() -> Self {
        let server = |port, transport| TurnServer {
            host: RELAY_FQDN.into(),
            port,
            transport,
        };
        Self {
            servers: vec![
                server(UDP_PORT, TurnTransport::Udp),
                server(TCP_PORT, TurnTransport::Tcp),
                server(TLS_PORT, TurnTransport::Tls),
            ],
            token_url: TOKEN_URL.into(),
        }
    }

    /// The relays calls use: Teams'. (Test builds use the thread's test
    /// relays, and none without them: a test never reaches the internet.)
    pub fn current() -> Self {
        #[cfg(any(test, feature = "test-support"))]
        {
            test_route::get()
                .unwrap_or(Relays {
                    servers: Vec::new(),
                    token_url: TOKEN_URL.into(),
                })
                .limited_to(allowed_transports())
        }
        #[cfg(not(any(test, feature = "test-support")))]
        {
            Self::teams().limited_to(allowed_transports())
        }
    }

    /// These relays on `transports` only (all with None).
    pub fn limited_to(mut self, transports: Option<Vec<TurnTransport>>) -> Self {
        if let Some(t) = transports {
            self.servers.retain(|s| t.contains(&s.transport));
            tracing::info!(?t, "TURN: relay transports limited (test harness)");
        }
        self
    }

    /// The STUN server: the relay's UDP address.
    fn stun(&self) -> Option<&TurnServer> {
        self.servers
            .iter()
            .find(|s| s.transport == TurnTransport::Udp)
    }
}

/// A TRAP token: the relays' long-term credentials.
#[derive(Clone, PartialEq)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub realm: String,
    /// How long it lasts, in seconds.
    pub expires: u64,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials")
            .field("realm", &self.realm)
            .field("expires", &self.expires)
            .finish_non_exhaustive()
    }
}

/// When a token lasting `expires` seconds is fetched again: Teams'
/// max(expires − earlyRefreshMinutes × 60, expires × earlyRefreshPercentage / 100).
pub fn refresh_after(expires: u64) -> Duration {
    Duration::from_secs(
        expires
            .saturating_sub(EARLY_REFRESH_MINUTES * 60)
            .max(expires * EARLY_REFRESH_PERCENTAGE / 100),
    )
}

/// A W3C `traceparent` as Teams sends one: `00-<32 hex>-<16 hex>-01`.
fn traceparent() -> String {
    let trace = uuid::Uuid::new_v4().simple().to_string();
    let span = &uuid::Uuid::new_v4().simple().to_string()[..16];
    format!("00-{trace}-{span}-01")
}

/// The calling tokens a TRAP request can carry: (the one to use, whether
/// it is a Skype token; the other kind, for a 401 that asks for it).
pub struct TrapAuth {
    pub token: String,
    pub skype: bool,
    pub other: Option<(String, bool)>,
}

/// Fetch a TRAP token from `url` (Teams' `fetchTrapTokenWithNewTokenApi`).
pub async fn fetch_credentials(
    http: &reqwest::Client,
    url: &str,
    auth: &TrapAuth,
) -> Result<Credentials> {
    let mut using = (auth.token.as_str(), auth.skype);
    let mut retried = false;
    loop {
        let (name, value) = if using.1 {
            ("X-Skypetoken", using.0.to_string())
        } else {
            ("Authorization", format!("Bearer {}", using.0))
        };
        let mut value = reqwest::header::HeaderValue::from_str(&value)
            .context("Calling token not usable in a header")?;
        value.set_sensitive(true);
        let resp = http
            .get(url)
            .header("api-version", "2")
            .header("traceparent", traceparent())
            .header("X-MS-Migration", "True")
            .header(name, value)
            .timeout(TOKEN_TIMEOUT)
            .send()
            .await
            .context("TRAP token request failed")?;
        let status = resp.status();
        if status == reqwest::StatusCode::UNAUTHORIZED && !retried {
            // Teams reads the kind of token asked for from
            // WWW-Authenticate ("skype", "aad", "cae") and tries once more.
            let asks = resp
                .headers()
                .get(reqwest::header::WWW_AUTHENTICATE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let wants_skype = asks.contains("skype");
            let wants_aad = asks.contains("aad") || asks.contains("cae");
            if let Some((other, skype)) = &auth.other
                && ((wants_skype && *skype) || (wants_aad && !*skype))
            {
                retried = true;
                using = (other.as_str(), *skype);
                continue;
            }
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            bail!(
                "TRAP token refused: {} {}",
                status,
                crate::text::truncate_utf8(&body, 200)
            );
        }
        let body: serde_json::Value = resp.json().await.context("TRAP token not JSON")?;
        return parse_credentials(&body, REALM);
    }
}

/// The token for `realm` in a TRAP answer (Teams' `storeTrapTokens`, and
/// `getTrapToken`, which takes the realm quoted or not).
pub fn parse_credentials(body: &serde_json::Value, realm: &str) -> Result<Credentials> {
    let unquoted = |r: &str| r.trim_matches('"').to_string();
    let expires = body
        .get("expires")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    let token = |t: &serde_json::Value| -> Option<Credentials> {
        Some(Credentials {
            username: t.get("username")?.as_str()?.to_string(),
            password: t.get("password")?.as_str()?.to_string(),
            realm: unquoted(t.get("realm")?.as_str()?),
            expires,
        })
    };
    let found = match body.get("tokens").and_then(serde_json::Value::as_array) {
        Some(tokens) => tokens
            .iter()
            .filter_map(token)
            .find(|c| c.realm == unquoted(realm)),
        None => token(body).filter(|c| c.realm == unquoted(realm)),
    };
    found.context("failed to get tokens from trap response")
}

/// A fetched token and when to fetch again.
struct Cached {
    /// The token URL and the account (its MRI) it was fetched for.
    key: (String, String),
    credentials: Credentials,
    refresh_at: std::time::Instant,
}

#[cfg(not(any(test, feature = "test-support")))]
fn with_cache<R>(f: impl FnOnce(&mut Option<Cached>) -> R) -> R {
    static CACHE: std::sync::Mutex<Option<Cached>> = std::sync::Mutex::new(None);
    f(&mut CACHE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
fn with_cache<R>(f: impl FnOnce(&mut Option<Cached>) -> R) -> R {
    test_route::with_cache(f)
}

/// The relays' credentials for the call's account (`call`, its sign-in:
/// its tokens through the gate, TASK-1172): the kept TRAP token while it
/// is fresh, else a new one. None (logged) when there is no calling token
/// or the fetch fails: the call goes without relays.
pub async fn credentials(relays: &Relays, call: &CallKey) -> Option<Credentials> {
    // Kept for the account, as Teams keeps it (not for the calling
    // token, which is renewed every hour): the call's account, not
    // whichever is stored now.
    let key = (relays.token_url.clone(), call.account_id());
    let cached = with_cache(|c| {
        c.as_ref()
            .filter(|c| c.key == key && std::time::Instant::now() < c.refresh_at)
            .map(|c| c.credentials.clone())
    });
    if cached.is_some() {
        return cached;
    }
    let (personal, token, skype) = call.relay_tokens().await?;
    let auth = TrapAuth {
        token,
        skype: personal,
        // A work account's Skype token, for a 401 that asks for it.
        other: skype.map(|s| (s, true)),
    };
    let started = std::time::Instant::now();
    match fetch_credentials(
        &crate::auth::token_hosts::http_client(),
        &relays.token_url,
        &auth,
    )
    .await
    {
        Ok(credentials) => {
            tracing::info!(
                expires = credentials.expires,
                ms = started.elapsed().as_millis() as u64,
                "TRAP token for the media relays"
            );
            let refresh_at = std::time::Instant::now() + refresh_after(credentials.expires);
            with_cache(|c| {
                *c = Some(Cached {
                    key,
                    credentials: credentials.clone(),
                    refresh_at,
                })
            });
            Some(credentials)
        }
        Err(e) => {
            tracing::warn!("failed to retrieve relays: {:#}", e);
            None
        }
    }
}

/// Fetch the relays' token now, in the background, so the next call has
/// it (Teams fetches it when its account configuration arrives): for the
/// stored sign-in, as a call beginning now would note it.
pub fn prefetch() {
    let relays = Relays::current();
    if relays.servers.is_empty() {
        return;
    }
    if let Ok(rt) = tokio::runtime::Handle::try_current() {
        rt.spawn(async move {
            let _ = credentials(&relays, &CallKey::of_store()).await;
        });
    }
}

/// What a call's media socket gathered from Teams' relays.
#[derive(Default)]
pub struct Gathered {
    /// The socket's server-reflexive candidate.
    pub srflx: Option<IceCandidate>,
    /// One relay candidate and the allocation behind it.
    pub relay: Option<(IceCandidate, TurnClient)>,
}

/// `socket`'s server-reflexive candidate, as Teams' relay (its UDP port,
/// as a STUN server) sees it; `host` is its base.
pub async fn reflexive(socket: &UdpSocket, host: &IceCandidate) -> Option<IceCandidate> {
    let relays = Relays::current();
    let stun = relays.stun()?;
    let mut c =
        ice::gather_srflx_candidate(socket, (stun.host.as_str(), stun.port), STUN_TIMEOUT).await?;
    // Its base is the host candidate (the socket is bound to any address,
    // which says 0.0.0.0).
    c.raddr = Some(host.address.clone());
    c.rport = Some(host.port);
    Some(c)
}

/// Gather `socket`'s server-reflexive candidate and one relay candidate
/// from Teams' relays (`host` is the socket's host candidate), as Teams'
/// 1:1 calls do before sending their SDP: done once a relay candidate is
/// there, else once the STUN answer came (or didn't) and the relays
/// failed, and within [`GATHERING_TIMEOUT`]. Nothing here fails a call: it
/// goes with what was gathered. The relays' token is `call`'s account's.
pub async fn gather(
    socket: &UdpSocket,
    host: &IceCandidate,
    policy: IcePolicy,
    call: &CallKey,
) -> Gathered {
    let relays = Relays::current();
    if relays.servers.is_empty() {
        return Gathered::default();
    }
    let started = std::time::Instant::now();
    // Under the relay policy Teams asks no STUN server (`useStun` is off).
    let srflx = async {
        match policy {
            IcePolicy::All => reflexive(socket, host).await,
            IcePolicy::Relay => None,
        }
    };
    let relay = async {
        let credentials = credentials(&relays, call).await?;
        allocate(&relays.servers, &credentials).await
    };
    tokio::pin!(srflx, relay);
    let deadline = tokio::time::Instant::now() + GATHERING_TIMEOUT;
    let mut got = Gathered::default();
    let (mut srflx_done, mut relay_done) = (false, false);
    loop {
        tokio::select! {
            s = &mut srflx, if !srflx_done => {
                got.srflx = s;
                srflx_done = true;
            }
            r = &mut relay, if !relay_done => {
                got.relay = r;
                relay_done = true;
            }
            _ = tokio::time::sleep_until(deadline) => {
                tracing::info!("ICE candidates gathering terminated due to timeout");
                break;
            }
        }
        if got.relay.is_some() || (srflx_done && relay_done) {
            break;
        }
    }
    let ms = started.elapsed().as_millis() as u64;
    match &got.relay {
        // Teams' `relayCandidate` telemetry: its priority and how long it
        // took.
        Some((c, client)) => tracing::info!(
            priority = c.priority,
            time = ms,
            transport = ?client.transport(),
            srflx = got.srflx.is_some(),
            "relayCandidate"
        ),
        None => tracing::info!(
            time = ms,
            srflx = got.srflx.is_some(),
            "relayCandidate: none"
        ),
    }
    got
}

/// Allocate at Teams' relays on every transport at once, as WebRTC does
/// for each of an RTCIceServer's URLs, keeping one: the first in Teams'
/// order (UDP, TCP, TLS) among those ready when the one before it has
/// failed or had [`UDP_GRACE`] longer. The others are released.
pub async fn allocate(
    servers: &[TurnServer],
    credentials: &Credentials,
) -> Option<(IceCandidate, TurnClient)> {
    let mut set = tokio::task::JoinSet::new();
    for (i, server) in servers.iter().cloned().enumerate() {
        let (user, pass) = (credentials.username.clone(), credentials.password.clone());
        set.spawn(async move { (i, turn::allocate_at(&server, &user, &pass).await) });
    }
    let mut pending: Vec<usize> = (0..servers.len()).collect();
    let mut best: Option<(usize, TurnClient)> = None;
    let mut grace: Option<tokio::time::Instant> = None;
    loop {
        if let Some((b, _)) = &best
            && pending.iter().all(|p| p > b)
        {
            break;
        }
        let next = match grace {
            Some(g) => match tokio::time::timeout_at(g, set.join_next()).await {
                Ok(n) => n,
                Err(_) => break,
            },
            None => set.join_next().await,
        };
        let Some(joined) = next else { break };
        let Ok((i, result)) = joined else { continue };
        pending.retain(|p| *p != i);
        match result {
            Ok(client) => {
                if best.as_ref().is_none_or(|(b, _)| i < *b) {
                    best = Some((i, client));
                }
                grace.get_or_insert_with(|| tokio::time::Instant::now() + UDP_GRACE);
            }
            Err(e) => tracing::info!(
                server = %servers[i].host,
                port = servers[i].port,
                transport = ?servers[i].transport,
                "TURN allocation failed: {:#}",
                e
            ),
        }
    }
    let (_, client) = best?;
    Some((relay_candidate(&client)?, client))
}

/// The candidates a call offers under `policy`, in Teams' order: host,
/// server-reflexive and relay under `all`; the relay one alone under
/// `relay` (none without one: such a call can't be made).
pub fn offered(
    host: IceCandidate,
    srflx: Option<IceCandidate>,
    relay: Option<IceCandidate>,
    policy: IcePolicy,
) -> Vec<IceCandidate> {
    match policy {
        IcePolicy::All => std::iter::once(host).chain(srflx).chain(relay).collect(),
        IcePolicy::Relay => relay.into_iter().collect(),
    }
}

/// The relay candidate for `client`'s allocation: the relayed address,
/// related to our address as the relay saw it.
pub(crate) fn relay_candidate(client: &TurnClient) -> Option<IceCandidate> {
    let relayed = client.relay_addr()?;
    let base = client.mapped_addr().or(client.local_addr().ok())?;
    Some(IceCandidate {
        foundation: RELAY_FOUNDATION.into(),
        component: 1,
        transport: Transport::Udp,
        priority: relay_priority(client.transport()),
        address: relayed.ip().to_string(),
        port: relayed.port(),
        candidate_type: CandidateType::Relay,
        raddr: Some(base.ip().to_string()),
        rport: Some(base.port()),
    })
}

/// Tests: this thread's relays (a loopback TURN server) in place of
/// Teams', and its own token cache.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
#[doc(hidden)]
pub mod test_route {
    use std::cell::RefCell;

    thread_local! {
        static RELAYS: RefCell<Option<super::Relays>> = const { RefCell::new(None) };
        static CACHE: RefCell<Option<super::Cached>> = const { RefCell::new(None) };
        static POLICY: RefCell<Option<super::IcePolicy>> = const { RefCell::new(None) };
    }

    /// Sets (or with `None` clears) this thread's ICE transport policy.
    pub fn set_policy(policy: Option<super::IcePolicy>) {
        POLICY.with(|p| *p.borrow_mut() = policy);
    }

    pub(super) fn policy() -> Option<super::IcePolicy> {
        POLICY.with(|p| *p.borrow())
    }

    /// Sets (or with `None` clears) this thread's relays.
    pub fn set(relays: Option<super::Relays>) {
        RELAYS.with(|r| *r.borrow_mut() = relays);
        CACHE.with(|c| *c.borrow_mut() = None);
    }

    pub(super) fn get() -> Option<super::Relays> {
        RELAYS.with(|r| r.borrow().clone())
    }

    pub(super) fn with_cache<R>(f: impl FnOnce(&mut Option<super::Cached>) -> R) -> R {
        CACHE.with(|c| f(&mut c.borrow_mut()))
    }
}

#[cfg(test)]
#[path = "relays_tests.rs"]
mod tests;
