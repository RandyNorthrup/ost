//! Calls through a Teams TURN relay, as Teams on the web makes them
//! (docs/research/turn-relay-work-accounts.md).
//!
//! Behind a NAT whose mapping varies by destination (a carrier-grade NAT),
//! the reflexive address a STUN server sees is good for that server only: a
//! Teams client behind a home router can't reach us there, and its router
//! drops what we send it, so a 1:1 call finds no ICE path. Teams offers a
//! relay candidate from its own TURN allocation; so do we.
//!
//! The allocation lives on the call's media socket (one socket, one port,
//! as BUNDLE wants). Packets for a peer that reached us through the relay
//! go out as TURN Send indications to the relay server ([`send_to`],
//! [`try_send_to`]); the server's Data indications are unwrapped before the
//! call's receive loop looks at them ([`inbound`]). A socket without an
//! allocation sends and receives exactly as before.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use tokio::net::UdpSocket;

use super::ice;
use super::turn::{self, TurnResponse};

/// Teams' relay token service (the IC3 bearer; `api-version: 2`).
const TOKEN_URL: &str = "https://teams.microsoft.com/trap/tokens";
/// Teams' TURN relays (its config's `relayConfig.Relay.Turn`).
const RELAY_HOST: &str = "default.relay.teams.microsoft.com";
const RELAY_PORT: u16 = 3478;
/// A token is fetched again this long before it expires.
const TOKEN_MARGIN: Duration = Duration::from_secs(3600);
/// Permissions last 5 minutes (RFC 5766 8): renewed well before.
const PERMISSION_REFRESH: Duration = Duration::from_secs(240);
/// One answer from the relay server.
const ANSWER_TIMEOUT: Duration = Duration::from_millis(1200);

const REFRESH_REQUEST: u16 = 0x0004;
const REFRESH_RESPONSE: u16 = 0x0104;
const REFRESH_ERROR: u16 = 0x0114;
const PERMISSION_ERROR: u16 = 0x0118;
const ATTR_LIFETIME: u16 = 0x000D;
const ATTR_ALTERNATE_SERVER: u16 = 0x8023;

// ---------------------------------------------------------------------------
// Credentials
// ---------------------------------------------------------------------------

/// A relay token: TURN long-term credentials, valid for days.
#[derive(Clone)]
pub struct Credentials {
    username: String,
    password: String,
    until: Instant,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials").finish_non_exhaustive()
    }
}

static TOKEN: Mutex<Option<Credentials>> = Mutex::new(None);

/// The relay credentials, fetched once and kept until shortly before they
/// expire (Teams keeps them too).
pub async fn credentials(http: &reqwest::Client, ic3_token: &str) -> Result<Credentials> {
    if let Some(c) = TOKEN.lock().unwrap_or_else(|e| e.into_inner()).clone()
        && c.until > Instant::now() + TOKEN_MARGIN
    {
        return Ok(c);
    }
    let resp = http
        .get(TOKEN_URL)
        .bearer_auth(ic3_token)
        .header("api-version", "2")
        .header("Accept", "application/json")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .context("relay token request")?;
    let status = resp.status();
    if !status.is_success() {
        bail!("relay token: HTTP {status}");
    }
    let body: serde_json::Value = resp.json().await.context("relay token answer")?;
    let (username, password, secs) =
        parse_credentials(&body).context("relay token answer without credentials")?;
    let c = Credentials {
        username,
        password,
        until: Instant::now() + Duration::from_secs(secs),
    };
    *TOKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(c.clone());
    Ok(c)
}

/// `{"tokens":[{"realm","username","password"}],"expires":<seconds>}`.
fn parse_credentials(v: &serde_json::Value) -> Option<(String, String, u64)> {
    let t = v.get("tokens")?.as_array()?.first()?;
    let username = t.get("username")?.as_str()?.to_string();
    let password = t.get("password")?.as_str()?.to_string();
    if username.is_empty() || password.is_empty() {
        return None;
    }
    let secs = v
        .get("expires")
        .and_then(|e| e.as_u64())
        .unwrap_or(3600 * 24);
    Some((username, password, secs))
}

// ---------------------------------------------------------------------------
// Allocation
// ---------------------------------------------------------------------------

/// What an allocation gives the offer: the relayed address, and our
/// address as the relay server sees it.
#[derive(Debug, Clone, Copy)]
pub struct Allocation {
    pub relayed: SocketAddr,
    pub mapped: Option<SocketAddr>,
}

struct State {
    username: String,
    realm: String,
    nonce: String,
    key: Vec<u8>,
    /// Peer addresses the relay may pass on (IP only, as TURN permits).
    permitted: HashSet<IpAddr>,
    /// CreatePermission requests in flight: which address each asked for.
    asked: HashMap<[u8; 12], IpAddr>,
    /// Peers whose packets came through the relay.
    via_relay: HashSet<SocketAddr>,
    /// Peers whose packets came straight to us: these stay direct.
    direct: HashSet<SocketAddr>,
}

struct Entry {
    socket: Weak<UdpSocket>,
    server: SocketAddr,
    state: Mutex<State>,
    /// Wakes the refresher (a stale nonce: send again now).
    wake: tokio::sync::Notify,
}

impl Entry {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

static ENTRIES: Mutex<Vec<Arc<Entry>>> = Mutex::new(Vec::new());
/// How many allocations there are: zero keeps the hooks free of locks.
static COUNT: AtomicUsize = AtomicUsize::new(0);

fn entry_for(socket: &UdpSocket) -> Option<Arc<Entry>> {
    if COUNT.load(Ordering::Relaxed) == 0 {
        return None;
    }
    let mut all = ENTRIES.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|e| e.socket.strong_count() > 0);
    COUNT.store(all.len(), Ordering::Relaxed);
    all.iter()
        .find(|e| std::ptr::eq(e.socket.as_ptr(), socket))
        .cloned()
}

/// Allocate a relayed address on `socket` (before its receive loop runs:
/// the answers are read here). The allocation, its permissions and its
/// refreshes live as long as the socket.
pub async fn allocate(socket: &Arc<UdpSocket>, creds: &Credentials) -> Result<Allocation> {
    let mut server = tokio::net::lookup_host((RELAY_HOST, RELAY_PORT))
        .await
        .context("relay server lookup")?
        .find(SocketAddr::is_ipv4)
        .context("relay server has no IPv4 address")?;
    // The relays answer "300 Try Alternate" with the server to use (RFC
    // 8656 6.2): followed a few times.
    for _ in 0..4 {
        match allocate_at(socket, creds, server).await? {
            Ok(a) => return Ok(a),
            Err(alternate) => {
                tracing::info!(from = %server, to = %alternate, "relay server redirects");
                server = alternate;
            }
        }
    }
    bail!("relay allocate: redirected too often")
}

/// The server's ALTERNATE-SERVER of a "300 Try Alternate" answer.
fn alternate_server(answer: &[u8]) -> Option<SocketAddr> {
    let len = usize::from(u16::from_be_bytes([answer[2], answer[3]]));
    let end = (turn::STUN_HEADER_SIZE + len).min(answer.len());
    let mut found = None;
    turn::iter_attrs(answer, end, |t, v| {
        if t == ATTR_ALTERNATE_SERVER && found.is_none() {
            found = match (v.get(1), v.len()) {
                (Some(0x01), 8..) => Some(SocketAddr::new(
                    IpAddr::from([v[4], v[5], v[6], v[7]]),
                    u16::from_be_bytes([v[2], v[3]]),
                )),
                _ => None,
            };
        }
    });
    found
}

/// One Allocate against `server`: the allocation, or the server it
/// redirects to.
async fn allocate_at(
    socket: &Arc<UdpSocket>,
    creds: &Credentials,
    server: SocketAddr,
) -> Result<std::result::Result<Allocation, SocketAddr>> {
    // An unauthenticated Allocate: the server names its realm and nonce.
    let txn = ice::generate_transaction_id();
    let first = exchange(
        socket,
        server,
        &turn::build_allocate_request(&txn, None, None, None),
        &txn,
    )
    .await
    .context("relay server did not answer")?;
    if let TurnResponse::Error { code: 300, .. } = parse(&first)? {
        return alternate_server(&first)
            .map(Err)
            .context("relay allocate: 300 without an alternate server");
    }
    let (mut realm, mut nonce) = match parse(&first)? {
        TurnResponse::Error {
            code: 401,
            realm: Some(r),
            nonce: Some(n),
            ..
        } => (r, n),
        TurnResponse::Error { code, reason, .. } => bail!("relay allocate: {code} {reason}"),
        _ => bail!("relay allocate answered without asking for credentials: not used"),
    };

    // Signed, once more if the nonce went stale meanwhile.
    for _ in 0..2 {
        let key = turn::compute_long_term_key(&creds.username, &realm, &creds.password);
        let txn = ice::generate_transaction_id();
        let req = turn::add_message_integrity_and_fingerprint(
            turn::build_allocate_request(&txn, Some(&creds.username), Some(&realm), Some(&nonce)),
            &key,
        );
        let answer = exchange(socket, server, &req, &txn)
            .await
            .context("relay allocate")?;
        let msg_type = u16::from_be_bytes([answer[0], answer[1]]);
        if let Ok(TurnResponse::Error { code: 300, .. }) = parse(&answer) {
            return alternate_server(&answer)
                .map(Err)
                .context("relay allocate: 300 without an alternate server");
        }
        if !turn::response_signed(&answer, msg_type, Some(&key)) {
            bail!("relay allocate answer not signed with our key");
        }
        match parse(&answer)? {
            TurnResponse::AllocateSuccess {
                relay_addr,
                mapped_addr,
                lifetime,
            } => {
                let entry = Arc::new(Entry {
                    socket: Arc::downgrade(socket),
                    server,
                    state: Mutex::new(State {
                        username: creds.username.clone(),
                        realm,
                        nonce,
                        key,
                        permitted: HashSet::new(),
                        asked: HashMap::new(),
                        via_relay: HashSet::new(),
                        direct: HashSet::new(),
                    }),
                    wake: tokio::sync::Notify::new(),
                });
                {
                    let mut all = ENTRIES.lock().unwrap_or_else(|e| e.into_inner());
                    all.push(entry.clone());
                    COUNT.store(all.len(), Ordering::Relaxed);
                }
                tokio::spawn(refresher(Arc::downgrade(&entry), lifetime));
                tracing::info!(%relay_addr, ?mapped_addr, lifetime, "relay allocated");
                return Ok(Ok(Allocation {
                    relayed: relay_addr,
                    mapped: mapped_addr,
                }));
            }
            TurnResponse::Error {
                code: 438,
                nonce: Some(n),
                realm: r,
                ..
            } => {
                nonce = n;
                if let Some(r) = r {
                    realm = r;
                }
            }
            TurnResponse::Error { code, reason, .. } => bail!("relay allocate: {code} {reason}"),
            _ => bail!("relay allocate: unexpected answer"),
        }
    }
    bail!("relay allocate: the nonce kept going stale")
}

fn parse(answer: &[u8]) -> Result<TurnResponse> {
    let msg_type = u16::from_be_bytes([answer[0], answer[1]]);
    turn::parse_turn_response(answer, msg_type)
}

/// Send `req` to the server and wait for the answer to `txn` (sent up to
/// three times).
async fn exchange(
    socket: &UdpSocket,
    server: SocketAddr,
    req: &[u8],
    txn: &[u8; 12],
) -> Result<Vec<u8>> {
    let mut buf = vec![0u8; 2048];
    for _ in 0..3 {
        socket.send_to(req, server).await?;
        let until = tokio::time::Instant::now() + ANSWER_TIMEOUT;
        while let Ok(Ok((len, from))) =
            tokio::time::timeout_at(until, socket.recv_from(&mut buf)).await
        {
            if from == server && len >= turn::STUN_HEADER_SIZE && buf[8..20] == txn[..] {
                return Ok(buf[..len].to_vec());
            }
        }
    }
    bail!("no answer from {server}")
}

/// Keeps the allocation and its permissions alive while the socket lives.
async fn refresher(entry: Weak<Entry>, lifetime: u32) {
    // Teams' relays grant 120 s: refreshed at half of it.
    let lifetime = lifetime.clamp(30, 3600);
    let refresh_every = Duration::from_secs(u64::from(lifetime) / 2);
    let tick = refresh_every.min(PERMISSION_REFRESH);
    let mut refreshed = Instant::now();
    loop {
        let Some(e) = entry.upgrade() else { return };
        // A stale nonce wakes it early.
        let _ = tokio::time::timeout(tick, e.wake.notified()).await;
        let Some(socket) = e.socket.upgrade() else {
            unregister(&e);
            return;
        };
        let (permissions, refresh) = {
            let mut st = e.state();
            let ips: Vec<IpAddr> = st.permitted.iter().copied().collect();
            let refresh = (refreshed.elapsed() + tick / 2 >= refresh_every)
                .then(|| refresh_request(&st, lifetime));
            let permissions: Vec<Vec<u8>> = ips
                .into_iter()
                .map(|ip| permission_request(&mut st, ip))
                .collect();
            (permissions, refresh)
        };
        for p in permissions {
            let _ = socket.send_to(&p, e.server).await;
        }
        if let Some(r) = refresh {
            let _ = socket.send_to(&r, e.server).await;
            refreshed = Instant::now();
        }
    }
}

fn unregister(e: &Arc<Entry>) {
    let mut all = ENTRIES.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|x| !Arc::ptr_eq(x, e) && x.socket.strong_count() > 0);
    COUNT.store(all.len(), Ordering::Relaxed);
}

fn signed(mut buf: Vec<u8>, st: &State) -> Vec<u8> {
    turn::append_auth_attrs(&mut buf, &st.username, Some(&st.realm), Some(&st.nonce));
    let len = (buf.len() - turn::STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&len.to_be_bytes());
    turn::add_message_integrity_and_fingerprint(buf, &st.key)
}

/// A CreatePermission for one address: one each, so that the relay
/// refusing one (403 for an address it won't relay to) keeps the others.
fn permission_request(st: &mut State, ip: IpAddr) -> Vec<u8> {
    let txn = ice::generate_transaction_id();
    let mut buf = turn::build_stun_header(turn::CREATE_PERMISSION_REQUEST, &txn);
    turn::append_attr(
        &mut buf,
        turn::ATTR_XOR_PEER_ADDRESS,
        &turn::encode_xor_address(SocketAddr::new(ip, 0), &txn),
    );
    if st.asked.len() > 256 {
        st.asked.clear();
    }
    st.asked.insert(txn, ip);
    signed(buf, st)
}

/// An address a relay on the internet could reach: not a private,
/// link-local or carrier-grade NAT one.
fn relayable(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || (a == 100 && (64..128).contains(&b)))
        }
        IpAddr::V6(_) => false,
    }
}

fn refresh_request(st: &State, lifetime: u32) -> Vec<u8> {
    let txn = ice::generate_transaction_id();
    let mut buf = turn::build_stun_header(REFRESH_REQUEST, &txn);
    turn::append_attr(&mut buf, ATTR_LIFETIME, &lifetime.to_be_bytes());
    signed(buf, st)
}

/// A Send indication carrying `data` to `peer`.
fn send_indication(peer: SocketAddr, data: &[u8]) -> Vec<u8> {
    let txn = ice::generate_transaction_id();
    let mut buf = turn::build_stun_header(turn::SEND_INDICATION, &txn);
    turn::append_attr(
        &mut buf,
        turn::ATTR_XOR_PEER_ADDRESS,
        &turn::encode_xor_address(peer, &txn),
    );
    turn::append_attr(&mut buf, turn::ATTR_DATA, data);
    let len = (buf.len() - turn::STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&len.to_be_bytes());
    buf
}

// ---------------------------------------------------------------------------
// The hooks
// ---------------------------------------------------------------------------

/// Let the relay pass on packets from these peers (the remote candidates'
/// addresses): asked once per new address.
pub fn permit(socket: &UdpSocket, peers: impl IntoIterator<Item = IpAddr>) {
    let Some(e) = entry_for(socket) else { return };
    let reqs: Vec<Vec<u8>> = {
        let mut st = e.state();
        let new: Vec<IpAddr> = peers
            .into_iter()
            .filter(relayable)
            .filter(|ip| st.permitted.insert(*ip))
            .collect();
        new.into_iter()
            .map(|ip| permission_request(&mut st, ip))
            .collect()
    };
    for req in reqs {
        let _ = socket.try_send_to(&req, e.server);
    }
}

/// Where a packet for `to` goes: wrapped for the relay server when `to`
/// is reached through the relay.
fn route(socket: &UdpSocket, buf: &[u8], to: SocketAddr) -> Option<(SocketAddr, Vec<u8>)> {
    let e = entry_for(socket)?;
    let relayed = {
        let st = e.state();
        st.via_relay.contains(&to) && !st.direct.contains(&to)
    };
    relayed.then(|| (e.server, send_indication(to, buf)))
}

/// `socket.send_to`, through the relay for a peer reached that way.
pub async fn send_to(socket: &UdpSocket, buf: &[u8], to: SocketAddr) -> std::io::Result<usize> {
    match route(socket, buf, to) {
        Some((server, wrapped)) => socket.send_to(&wrapped, server).await.map(|_| buf.len()),
        None => socket.send_to(buf, to).await,
    }
}

/// `socket.try_send_to`, through the relay for a peer reached that way.
pub fn try_send_to(socket: &UdpSocket, buf: &[u8], to: SocketAddr) -> std::io::Result<usize> {
    match route(socket, buf, to) {
        Some((server, wrapped)) => socket.try_send_to(&wrapped, server).map(|_| buf.len()),
        None => socket.try_send_to(buf, to),
    }
}

/// Send `buf` to `to` through the relay whatever the route (ICE checks try
/// both paths); false without an allocation.
pub async fn send_via_relay(socket: &UdpSocket, buf: &[u8], to: SocketAddr) -> bool {
    let Some(e) = entry_for(socket) else {
        return false;
    };
    socket
        .send_to(&send_indication(to, buf), e.server)
        .await
        .is_ok()
}

/// A datagram as the receive loop should see it.
pub enum Inbound {
    /// Not the relay's: as it came.
    Plain,
    /// A peer's packet the relay passed on: (peer, payload).
    Relayed(SocketAddr, Vec<u8>),
    /// The relay server's own answer: nothing for the call.
    Consumed,
}

/// Unwrap what the relay passed on, and note which peers come which way.
pub fn inbound(socket: &UdpSocket, data: &[u8], from: SocketAddr) -> Inbound {
    let Some(e) = entry_for(socket) else {
        return Inbound::Plain;
    };
    if from != e.server {
        let mut st = e.state();
        if st.via_relay.contains(&from) || st.direct.len() < 64 {
            st.direct.insert(from);
        }
        return Inbound::Plain;
    }
    if data.len() < turn::STUN_HEADER_SIZE {
        return Inbound::Consumed;
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    if msg_type == turn::DATA_INDICATION {
        let txn = data[8..20].to_vec();
        return match turn::parse_data_indication(data, &txn) {
            Ok(Some((peer, payload))) => {
                e.state().via_relay.insert(peer);
                Inbound::Relayed(peer, payload)
            }
            _ => Inbound::Consumed,
        };
    }
    let txn: [u8; 12] = data[8..20].try_into().unwrap_or_default();
    let asked = e.state().asked.remove(&txn);
    match msg_type {
        turn::CREATE_PERMISSION_RESPONSE => {
            if let Some(ip) = asked {
                tracing::info!(%ip, "relay permits the peer");
            }
        }
        REFRESH_RESPONSE => tracing::debug!("relay allocation refreshed"),
        REFRESH_ERROR | PERMISSION_ERROR => match turn::parse_turn_response(data, msg_type) {
            Ok(TurnResponse::Error {
                code: 438,
                nonce: Some(n),
                ..
            }) => {
                // Stale nonce: the refresher sends again with the new one.
                e.state().nonce = n;
                e.wake.notify_one();
            }
            Ok(TurnResponse::Error { code, reason, .. }) => {
                let request = if msg_type == REFRESH_ERROR {
                    "refresh"
                } else {
                    "permission"
                };
                if let Some(ip) = asked {
                    // Not asked again on every refresh.
                    e.state().permitted.remove(&ip);
                }
                tracing::warn!(status = code, %reason, request, peer = ?asked, "relay refused a request");
            }
            _ => {}
        },
        _ => {}
    }
    Inbound::Consumed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_alternate_names_the_server() {
        let mut m = turn::build_stun_header(0x0113, &[7; 12]);
        turn::append_attr(&mut m, 0x0009, &[0, 0, 3, 0, b'T', b'r', b'y']);
        turn::append_attr(
            &mut m,
            ATTR_ALTERNATE_SERVER,
            &[0, 1, 0x0d, 0x96, 52, 112, 1, 2],
        );
        let len = (m.len() - turn::STUN_HEADER_SIZE) as u16;
        m[2..4].copy_from_slice(&len.to_be_bytes());
        assert!(matches!(
            parse(&m),
            Ok(TurnResponse::Error { code: 300, .. })
        ));
        assert_eq!(
            alternate_server(&m),
            Some("52.112.1.2:3478".parse().unwrap())
        );
    }

    #[test]
    fn only_internet_addresses_are_permitted() {
        for ip in [
            "172.23.74.47",
            "10.0.0.1",
            "192.168.178.68",
            "100.64.1.1",
            "169.254.1.1",
            "2603:1063::1",
        ] {
            assert!(!relayable(&ip.parse().unwrap()), "{ip}");
        }
        for ip in ["185.26.163.250", "52.114.252.101"] {
            assert!(relayable(&ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn token_answer_as_teams_sends_it() {
        let v = serde_json::json!({
            "tokens": [{"realm": "\"rtcmedia\"", "username": "u", "password": "p"}],
            "expires": 604800
        });
        assert_eq!(
            parse_credentials(&v),
            Some(("u".into(), "p".into(), 604800))
        );
        assert_eq!(parse_credentials(&serde_json::json!({"tokens": []})), None);
    }

    #[test]
    fn send_indication_carries_peer_and_data() {
        let peer: SocketAddr = "203.0.113.9:5000".parse().unwrap();
        let ind = send_indication(peer, b"hello");
        assert_eq!(u16::from_be_bytes([ind[0], ind[1]]), turn::SEND_INDICATION);
        assert_eq!(
            usize::from(u16::from_be_bytes([ind[2], ind[3]])),
            ind.len() - 20
        );
        // A Data indication of the same shape unwraps to what went in.
        let mut data = ind.clone();
        data[0..2].copy_from_slice(&turn::DATA_INDICATION.to_be_bytes());
        let txn = data[8..20].to_vec();
        let (p, d) = turn::parse_data_indication(&data, &txn).unwrap().unwrap();
        assert_eq!((p, d.as_slice()), (peer, &b"hello"[..]));
    }

    /// A local TURN server: answers Allocate (401, then the relayed
    /// address), takes Send indications and sends Data indications.
    #[tokio::test]
    async fn relayed_peers_go_through_the_server_and_direct_ones_stay_direct() {
        let server = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let server_addr = server.local_addr().unwrap();
        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        // Register an allocation as `allocate` would (no DNS in tests).
        let entry = Arc::new(Entry {
            socket: Arc::downgrade(&socket),
            server: server_addr,
            state: Mutex::new(State {
                username: "u".into(),
                realm: "r".into(),
                nonce: "n".into(),
                key: turn::compute_long_term_key("u", "r", "p"),
                permitted: HashSet::new(),
                asked: HashMap::new(),
                via_relay: HashSet::new(),
                direct: HashSet::new(),
            }),
            wake: tokio::sync::Notify::new(),
        });
        {
            let mut all = ENTRIES.lock().unwrap();
            all.push(entry.clone());
            COUNT.store(all.len(), Ordering::Relaxed);
        }
        let peer: SocketAddr = "198.51.100.7:4000".parse().unwrap();

        // The relay passes on the peer's packet: unwrapped, peer noted.
        let mut ind = send_indication(peer, b"check");
        ind[0..2].copy_from_slice(&turn::DATA_INDICATION.to_be_bytes());
        match inbound(&socket, &ind, server_addr) {
            Inbound::Relayed(p, d) => assert_eq!((p, d.as_slice()), (peer, &b"check"[..])),
            _ => panic!("not unwrapped"),
        }

        // Our answer to that peer goes to the relay server, wrapped.
        send_to(&socket, b"answer", peer).await.unwrap();
        let mut buf = [0u8; 512];
        let (len, from) = server.recv_from(&mut buf).await.unwrap();
        assert_eq!(from, socket.local_addr().unwrap());
        assert_eq!(u16::from_be_bytes([buf[0], buf[1]]), turn::SEND_INDICATION);
        let txn = buf[8..20].to_vec();
        let mut as_data = buf[..len].to_vec();
        as_data[0..2].copy_from_slice(&turn::DATA_INDICATION.to_be_bytes());
        let (p, d) = turn::parse_data_indication(&as_data, &txn)
            .unwrap()
            .unwrap();
        assert_eq!((p, d.as_slice()), (peer, &b"answer"[..]));

        // A server answer is the relay's own business.
        let mut ok = turn::build_stun_header(turn::CREATE_PERMISSION_RESPONSE, &[1; 12]);
        ok[2..4].copy_from_slice(&0u16.to_be_bytes());
        assert!(matches!(
            inbound(&socket, &ok, server_addr),
            Inbound::Consumed
        ));

        // Once the peer reaches us directly, packets to it go direct.
        assert!(matches!(inbound(&socket, b"x", peer), Inbound::Plain));
        assert!(route(&socket, b"y", peer).is_none());

        // Another socket isn't affected.
        let other = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        assert!(matches!(inbound(&other, &ind, server_addr), Inbound::Plain));
        unregister(&entry);
    }
}
