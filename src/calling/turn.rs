// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TURN relay client (RFC 5766) for Teams' media relays: allocations over
//! UDP, TCP or TLS, permissions, channels, and the relayed data both ways.
//!
//! Teams' relays (super::relays) are reached the way its calling stack's
//! iceServers name them: `turn:<relay>:3478?transport=udp`,
//! `turn:<relay>:443?transport=tcp` and `turns:<relay>:443`. Over TCP and
//! TLS the messages are framed as RFC 5766 section 2.1 says (STUN messages
//! back to back, ChannelData padded to four bytes); the relayed address is
//! UDP either way.
//!
//! One reader task per client reads everything the server sends: an
//! answer goes to the request waiting for it, relayed data (Data
//! indications and ChannelData) to [`TurnClient::recv`]. So a call's media
//! loop and the client's own requests (refreshes, permissions, channel
//! bindings) never compete for the socket.
//!
//! Teams' default relay answers a UDP Allocate with 300 Try Alternate and
//! the address of the relay to use ([`allocate_at`] follows it, as WebRTC
//! does); the relay then asks for credentials (401 with realm "rtcmedia"
//! and a nonce), and later may answer 438 Stale Nonce with a new nonce,
//! which is used once.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};
use tokio::sync::mpsc;

use super::ice;
use super::task_guard::AbortOnDrop;

type HmacSha1 = Hmac<Sha1>;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// STUN/TURN magic cookie.
const MAGIC_COOKIE: u32 = 0x2112A442;
const STUN_HEADER_SIZE: usize = 20;

/// TURN message types (RFC 5766).
const ALLOCATE_REQUEST: u16 = 0x0003;
const ALLOCATE_RESPONSE: u16 = 0x0103;
const ALLOCATE_ERROR_RESPONSE: u16 = 0x0113;
const REFRESH_REQUEST: u16 = 0x0004;
const REFRESH_RESPONSE: u16 = 0x0104;
const CREATE_PERMISSION_REQUEST: u16 = 0x0008;
const CREATE_PERMISSION_RESPONSE: u16 = 0x0108;
const SEND_INDICATION: u16 = 0x0016;
const DATA_INDICATION: u16 = 0x0017;
const CHANNEL_BIND_REQUEST: u16 = 0x0009;
const CHANNEL_BIND_RESPONSE: u16 = 0x0109;

/// TURN/STUN attribute types.
const ATTR_USERNAME: u16 = 0x0006;
const ATTR_MESSAGE_INTEGRITY: u16 = 0x0008;
const ATTR_ERROR_CODE: u16 = 0x0009;
const ATTR_XOR_MAPPED_ADDRESS: u16 = 0x0020;
const ATTR_FINGERPRINT: u16 = 0x8028;
const ATTR_REALM: u16 = 0x0014;
const ATTR_NONCE: u16 = 0x0015;
const ATTR_XOR_RELAYED_ADDRESS: u16 = 0x0016;
const ATTR_REQUESTED_TRANSPORT: u16 = 0x0019;
const ATTR_XOR_PEER_ADDRESS: u16 = 0x0012;
const ATTR_DATA: u16 = 0x0013;
const ATTR_LIFETIME: u16 = 0x000D;
const ATTR_CHANNEL_NUMBER: u16 = 0x000C;
/// The relay to use instead (with 300 Try Alternate, RFC 5389 15.11): a
/// plain address, as MAPPED-ADDRESS is written.
const ATTR_ALTERNATE_SERVER: u16 = 0x8023;

/// FINGERPRINT XOR constant.
const FINGERPRINT_XOR: u32 = 0x5354554e;

/// Transport protocol number for UDP.
const TRANSPORT_UDP: u8 = 17;

/// How long one request waits for its answer. Over UDP it is sent again
/// meanwhile, first after [`INITIAL_RTO`] and then at doubling intervals
/// (RFC 5389 7.2.1; WebRTC's STUN_INITIAL_RTO is 250 ms).
const TRANSACTION_TIMEOUT: Duration = Duration::from_secs(5);
const INITIAL_RTO: Duration = Duration::from_millis(250);
/// How long a TCP or TLS connection to a relay may take (Teams'
/// `stunTransportConnectingTimeoutMs`).
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Redirections (300 Try Alternate) followed for one allocation.
const MAX_REDIRECTS: usize = 2;
/// A permission lasts 300 s (RFC 5766 8) and a channel binding 600 s
/// (section 11): both are renewed a minute before the permission ends.
pub const PERMISSION_REFRESH: Duration = Duration::from_secs(240);
/// The peer addresses one call asks permissions for, at most (a peer has
/// a handful of candidates), and the permission requests in flight at
/// once.
pub const MAX_PERMISSIONS: usize = 16;
const PERMISSION_CONCURRENCY: usize = 4;
/// The lowest and highest channel numbers (RFC 5766 11).
const FIRST_CHANNEL: u16 = 0x4000;
const LAST_CHANNEL: u16 = 0x7FFE;
/// Relayed datagrams waiting for the call's receive loop, at most (more
/// are dropped, as a full socket buffer drops them).
const DATA_QUEUE: usize = 1024;
/// Messages waiting to be written to a TCP or TLS relay, at most.
const WRITE_QUEUE: usize = 1024;

// ---------------------------------------------------------------------------
// Relay servers
// ---------------------------------------------------------------------------

/// One TURN server: where, and over which transport.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnServer {
    pub host: String,
    pub port: u16,
    pub transport: TurnTransport,
}

/// How the client reaches a TURN server (the relayed address is UDP
/// whichever it is).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnTransport {
    Udp,
    Tcp,
    Tls,
}

// ---------------------------------------------------------------------------
// What the reader hands over
// ---------------------------------------------------------------------------

/// Locks `m`, carrying on past a panicked holder (the data stays usable).
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Channel numbers bound, both ways.
#[derive(Default)]
struct Channels {
    by_peer: HashMap<SocketAddr, u16>,
    by_number: HashMap<u16, SocketAddr>,
}

/// Where the reader puts what the server sends.
struct Inbox {
    /// Requests waiting for their answer, by transaction. Every answer
    /// with the transaction goes to the request, which checks it.
    waiting: Mutex<HashMap<[u8; 12], mpsc::UnboundedSender<Vec<u8>>>>,
    channels: Mutex<Channels>,
    /// Relayed data: (the peer, its datagram).
    data: mpsc::Sender<(SocketAddr, Vec<u8>)>,
}

impl Inbox {
    /// One message from the server: an answer, or relayed data.
    fn take(&self, msg: &[u8]) {
        if let Some((peer, range)) = self.relayed(msg) {
            // Full: dropped, as a full socket buffer drops it.
            let _ = self.data.try_send((peer, msg[range].to_vec()));
            return;
        }
        if msg.len() < STUN_HEADER_SIZE
            || u32::from_be_bytes([msg[4], msg[5], msg[6], msg[7]]) != MAGIC_COOKIE
        {
            return;
        }
        let ty = u16::from_be_bytes([msg[0], msg[1]]);
        // A success or an error answer (the class bit C1).
        if ty & 0x0100 != 0 {
            let mut txn = [0u8; 12];
            txn.copy_from_slice(&msg[8..20]);
            if let Some(tx) = lock(&self.waiting).get(&txn) {
                let _ = tx.send(msg.to_vec());
            }
        }
    }

    /// The peer and where its datagram is in `msg`, when `msg` is relayed
    /// data: ChannelData on a channel we bound, or a Data indication.
    fn relayed(&self, msg: &[u8]) -> Option<(SocketAddr, std::ops::Range<usize>)> {
        if msg.len() >= 4 && (0x40..=0x7F).contains(&msg[0]) {
            let number = u16::from_be_bytes([msg[0], msg[1]]);
            let len = usize::from(u16::from_be_bytes([msg[2], msg[3]]));
            if msg.len() < 4 + len {
                return None;
            }
            let peer = lock(&self.channels).by_number.get(&number).copied()?;
            return Some((peer, 4..4 + len));
        }
        if msg.len() >= STUN_HEADER_SIZE
            && u16::from_be_bytes([msg[0], msg[1]]) == DATA_INDICATION
            && u32::from_be_bytes([msg[4], msg[5], msg[6], msg[7]]) == MAGIC_COOKIE
        {
            return data_indication(msg);
        }
        None
    }
}

/// Removes a request from [`Inbox::waiting`] when it ends, however it ends.
struct Waiting<'a>(&'a Inbox, [u8; 12]);

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        lock(&self.0.waiting).remove(&self.1);
    }
}

/// How the client writes to the server.
enum Link {
    Udp(Arc<UdpSocket>),
    /// TCP or TLS: whole messages, written in order by the writer task.
    Stream(mpsc::Sender<Vec<u8>>),
}

// ---------------------------------------------------------------------------
// TURN client (RFC 5766)
// ---------------------------------------------------------------------------

/// Realm and nonce, from the server's 401 (and a new nonce from a 438).
#[derive(Default)]
struct Auth {
    realm: Option<String>,
    nonce: Option<String>,
}

/// The allocation, once made.
#[derive(Default, Clone, Copy)]
struct Allocation {
    relay: Option<SocketAddr>,
    /// Our address as the relay sees it (XOR-MAPPED-ADDRESS).
    mapped: Option<SocketAddr>,
    lifetime: u32,
    /// When `lifetime` was granted (the allocation or its last refresh):
    /// refreshes count from here, not from when the call starts using it.
    granted: Option<tokio::time::Instant>,
}

/// A TURN client: one connection (UDP socket, TCP or TLS stream) to one
/// relay server, and the allocation made there.
pub struct TurnClient {
    link: Link,
    server_addr: SocketAddr,
    transport: TurnTransport,
    local: SocketAddr,
    username: String,
    credential: String,
    auth: Mutex<Auth>,
    allocation: Mutex<Allocation>,
    /// Peers' addresses with a permission.
    permitted: Mutex<HashSet<IpAddr>>,
    inbox: Arc<Inbox>,
    data: tokio::sync::Mutex<mpsc::Receiver<(SocketAddr, Vec<u8>)>>,
    /// The reader (and, for a stream, the writer).
    _tasks: Vec<AbortOnDrop<()>>,
}

/// The any-address of `server`'s family, port 0.
fn unspecified_for(server: SocketAddr) -> SocketAddr {
    let ip: std::net::IpAddr = if server.is_ipv6() {
        std::net::Ipv6Addr::UNSPECIFIED.into()
    } else {
        std::net::Ipv4Addr::UNSPECIFIED.into()
    };
    SocketAddr::new(ip, 0)
}

/// A relay's answer to an Allocate: use another relay. Its realm and nonce
/// go with the request there (as WebRTC sends it).
#[derive(Debug)]
pub struct TryAlternate {
    pub server: SocketAddr,
    realm: Option<String>,
    nonce: Option<String>,
}

impl std::fmt::Display for TryAlternate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TURN: 300 Try Alternate {}", self.server)
    }
}

impl std::error::Error for TryAlternate {}

impl TurnClient {
    /// Connect to `server` (resolving its name): a UDP socket of the
    /// server's family, or a TCP or TLS connection.
    pub async fn new(server: &TurnServer, username: &str, credential: &str) -> Result<Self> {
        // (host, port), not "host:port" text: an IPv6 literal has colons.
        let host = server.host.trim_start_matches('[').trim_end_matches(']');
        let addr: SocketAddr = tokio::net::lookup_host((host, server.port))
            .await
            .context("Failed to resolve TURN server")?
            .next()
            .context("No address for TURN server")?;
        Self::connect(addr, server.transport, host, username, credential).await
    }

    /// Connect to the relay at `addr` over `transport`; `name` is the
    /// relay's name for TLS (its certificate is checked against it).
    pub async fn connect(
        addr: SocketAddr,
        transport: TurnTransport,
        name: &str,
        username: &str,
        credential: &str,
    ) -> Result<Self> {
        let (data_tx, data_rx) = mpsc::channel(DATA_QUEUE);
        let inbox = Arc::new(Inbox {
            waiting: Mutex::default(),
            channels: Mutex::default(),
            data: data_tx,
        });
        let (link, local, tasks) = match transport {
            TurnTransport::Udp => {
                // Our socket is of the server's family (an IPv4 socket
                // can't reach an IPv6 server).
                let socket = Arc::new(
                    UdpSocket::bind(unspecified_for(addr))
                        .await
                        .context("Failed to bind TURN client socket")?,
                );
                let local = socket.local_addr()?;
                let reader = {
                    let (socket, inbox) = (socket.clone(), inbox.clone());
                    AbortOnDrop::spawn(async move {
                        let mut buf = vec![0u8; 65536];
                        loop {
                            match socket.recv_from(&mut buf).await {
                                // Only the server answers or relays (anyone
                                // else's datagram is nothing of ours).
                                Ok((n, from)) if from == addr => inbox.take(&buf[..n]),
                                Ok(_) => {}
                                // (An ICMP error on some systems.)
                                Err(_) => tokio::time::sleep(Duration::from_millis(5)).await,
                            }
                        }
                    })
                };
                (Link::Udp(socket), local, vec![reader])
            }
            TurnTransport::Tcp | TurnTransport::Tls => {
                let tcp = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(addr))
                    .await
                    .context("TURN connection timed out")?
                    .context("TURN connection failed")?;
                let _ = tcp.set_nodelay(true);
                let local = tcp.local_addr()?;
                let (tx, tasks) = if transport == TurnTransport::Tls {
                    let mut builder = native_tls::TlsConnector::builder();
                    builder.min_protocol_version(Some(native_tls::Protocol::Tlsv12));
                    // Tests: the loopback relay's own certificate.
                    #[cfg(test)]
                    for root in loopback::tls_roots() {
                        builder.add_root_certificate(root);
                    }
                    let connector = tokio_native_tls::TlsConnector::from(
                        builder.build().context("TLS for the relay")?,
                    );
                    let tls = tokio::time::timeout(CONNECT_TIMEOUT, connector.connect(name, tcp))
                        .await
                        .context("TURN TLS handshake timed out")?
                        .context("TURN TLS handshake failed")?;
                    run_stream(tls, inbox.clone())
                } else {
                    run_stream(tcp, inbox.clone())
                };
                (Link::Stream(tx), local, tasks)
            }
        };
        Ok(TurnClient {
            link,
            server_addr: addr,
            transport,
            local,
            username: username.to_string(),
            credential: credential.to_string(),
            auth: Mutex::default(),
            allocation: Mutex::new(Allocation {
                lifetime: 600,
                ..Allocation::default()
            }),
            permitted: Mutex::default(),
            inbox,
            data: tokio::sync::Mutex::new(data_rx),
            _tasks: tasks,
        })
    }

    /// A client over an in-memory stream (for paused-clock tests, without
    /// OS threads or loopback sockets).
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    fn over_stream<S>(stream: S, username: &str, credential: &str) -> Self
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        let (data_tx, data_rx) = mpsc::channel(DATA_QUEUE);
        let inbox = Arc::new(Inbox {
            waiting: Mutex::default(),
            channels: Mutex::default(),
            data: data_tx,
        });
        let (tx, tasks) = run_stream(stream, inbox.clone());
        let addr: SocketAddr = "127.0.0.1:3478".parse().unwrap();
        TurnClient {
            link: Link::Stream(tx),
            server_addr: addr,
            transport: TurnTransport::Tcp,
            local: "127.0.0.1:50000".parse().unwrap(),
            username: username.to_string(),
            credential: credential.to_string(),
            auth: Mutex::default(),
            allocation: Mutex::new(Allocation {
                lifetime: 600,
                ..Allocation::default()
            }),
            permitted: Mutex::default(),
            inbox,
            data: tokio::sync::Mutex::new(data_rx),
            _tasks: tasks,
        }
    }

    /// The local address of this client's socket or connection.
    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.local)
    }

    /// The relay server's address.
    pub fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }

    /// How this client reaches the relay.
    pub fn transport(&self) -> TurnTransport {
        self.transport
    }

    /// The allocated relay address, if any.
    pub fn relay_addr(&self) -> Option<SocketAddr> {
        lock(&self.allocation).relay
    }

    /// Our address as the relay saw it when allocating (the relay
    /// candidate's related address).
    pub fn mapped_addr(&self) -> Option<SocketAddr> {
        lock(&self.allocation).mapped
    }

    /// The allocation's lifetime in seconds, as last granted.
    pub fn lifetime(&self) -> u32 {
        lock(&self.allocation).lifetime
    }

    /// Perform TURN Allocate (RFC 5766 section 6).
    ///
    /// The first request goes without credentials (unless a redirecting
    /// relay gave a realm and nonce); the relay answers 401 with its realm
    /// and nonce, and the request is made again, signed. A 438 Stale Nonce
    /// with a new nonce is tried once more. A 300 Try Alternate ends with
    /// [`TryAlternate`] ([`allocate_at`] follows it).
    pub async fn allocate(&self) -> Result<SocketAddr> {
        let mut asked = false;
        let mut stale = false;
        loop {
            let (signed, key) = match self.credentials() {
                Some((realm, nonce, key)) => (Some((realm, nonce)), Some(key)),
                None => (None, None),
            };
            let txn = ice::generate_transaction_id();
            let request = match &signed {
                Some((realm, nonce)) => add_message_integrity_and_fingerprint(
                    build_allocate_request(&txn, Some(&self.username), Some(realm), Some(nonce)),
                    key.as_deref().unwrap_or_default(),
                ),
                None => build_allocate_request(&txn, None, None, None),
            };
            let answer = self.transact(txn, request, key.as_deref()).await;
            let answer = match (answer, signed.is_some()) {
                (Ok(a), _) => a,
                (Err(e), false) => bail!("TURN allocate failed (no response): {:#}", e),
                (Err(e), true) => return Err(e),
            };
            match answer {
                TurnResponse::AllocateSuccess {
                    relay_addr,
                    mapped_addr,
                    lifetime,
                } if signed.is_some() => {
                    tracing::debug!(
                        ?mapped_addr,
                        "TURN allocation: our address as the server sees it"
                    );
                    *lock(&self.allocation) = Allocation {
                        relay: Some(relay_addr),
                        mapped: mapped_addr,
                        lifetime,
                        granted: Some(tokio::time::Instant::now()),
                    };
                    tracing::info!(
                        relay = %relay_addr,
                        lifetime,
                        transport = ?self.transport,
                        "TURN allocated"
                    );
                    return Ok(relay_addr);
                }
                // Teams' relays always ask for credentials first; an
                // allocation nobody signed could come from anyone on the
                // path, so it isn't used.
                TurnResponse::AllocateSuccess { .. } => {
                    bail!("TURN allocate answered without authentication: not used")
                }
                TurnResponse::Error {
                    code: 401,
                    realm,
                    nonce,
                    ..
                } if !asked => {
                    asked = true;
                    let realm = realm.context("No realm from TURN server")?;
                    let nonce = nonce.context("No nonce from TURN server")?;
                    tracing::debug!(%realm, "TURN 401 received");
                    *lock(&self.auth) = Auth {
                        realm: Some(realm),
                        nonce: Some(nonce),
                    };
                }
                TurnResponse::Error {
                    code: 438,
                    nonce: Some(nonce),
                    ..
                } if signed.is_some() && !stale => {
                    stale = true;
                    lock(&self.auth).nonce = Some(nonce);
                }
                TurnResponse::Error {
                    code: 300,
                    alternate: Some(server),
                    realm,
                    nonce,
                    ..
                } => {
                    return Err(TryAlternate {
                        server,
                        realm,
                        nonce,
                    }
                    .into());
                }
                TurnResponse::Error { code, reason, .. } if signed.is_none() => {
                    bail!("TURN allocate rejected: {} {}", code, reason)
                }
                TurnResponse::Error { code, reason, .. } => {
                    bail!("TURN allocate failed: {} {}", code, reason)
                }
                _ if signed.is_none() => bail!("Unexpected TURN response to initial allocate"),
                _ => bail!("Unexpected TURN allocate response"),
            }
        }
    }

    /// Realm, nonce and the long-term key, once the server gave them.
    fn credentials(&self) -> Option<(String, String, Vec<u8>)> {
        let auth = lock(&self.auth);
        let (realm, nonce) = (auth.realm.clone()?, auth.nonce.clone()?);
        let key = compute_long_term_key(&self.username, &realm, &self.credential);
        Some((realm, nonce, key))
    }

    /// Make a signed request of type `ty` with `attrs` (made for its
    /// transaction, as XOR-PEER-ADDRESS depends on it), trying once more
    /// with a new nonce after 438 Stale Nonce.
    async fn signed_request(
        &self,
        ty: u16,
        attrs: impl Fn(&[u8; 12]) -> Vec<(u16, Vec<u8>)>,
    ) -> Result<TurnResponse> {
        let mut stale = false;
        loop {
            let (realm, nonce, key) = self
                .credentials()
                .context("No realm set (call allocate first)")?;
            let txn = ice::generate_transaction_id();
            let mut buf = build_stun_header(ty, &txn);
            for (t, v) in attrs(&txn) {
                append_attr(&mut buf, t, &v);
            }
            append_auth_attrs(&mut buf, &self.username, Some(&realm), Some(&nonce));
            let buf = add_message_integrity_and_fingerprint(buf, &key);
            match self.transact(txn, buf, Some(&key)).await? {
                TurnResponse::Error {
                    code: 438,
                    nonce: Some(nonce),
                    ..
                } if !stale => {
                    stale = true;
                    lock(&self.auth).nonce = Some(nonce);
                }
                other => return Ok(other),
            }
        }
    }

    /// Create a TURN permission for `peer_addr`'s address (RFC 5766
    /// section 9): the relay passes on only what permitted addresses send.
    pub async fn create_permission(&self, peer_addr: SocketAddr) -> Result<()> {
        let answer = self
            .signed_request(CREATE_PERMISSION_REQUEST, |txn| {
                vec![(ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer_addr, txn))]
            })
            .await?;
        match answer {
            TurnResponse::Success => {
                lock(&self.permitted).insert(peer_addr.ip());
                tracing::debug!("TURN permission created for {}", peer_addr.ip());
                Ok(())
            }
            TurnResponse::Error { code, reason, .. } => {
                bail!("TURN CreatePermission failed: {} {}", code, reason)
            }
            _ => bail!("Unexpected TURN CreatePermission response"),
        }
    }

    /// Permissions for `peers`' addresses, one request each, as each of
    /// WebRTC's TURN entries asks for its own (a relay refuses an address
    /// it won't relay to, 403, without refusing the others): the first
    /// [`MAX_PERMISSIONS`] distinct addresses, [`PERMISSION_CONCURRENCY`]
    /// requests at a time (a peer's SDP naming thousands of addresses
    /// gets no more); how many were granted.
    pub async fn create_permissions(&self, peers: &[SocketAddr]) -> usize {
        use futures::StreamExt;
        let mut seen = HashSet::new();
        let ips: Vec<SocketAddr> = peers
            .iter()
            .filter(|p| seen.insert(p.ip()))
            .take(MAX_PERMISSIONS)
            .copied()
            .collect();
        let results: Vec<(SocketAddr, Result<()>)> = futures::stream::iter(ips)
            .map(|p| async move { (p, self.create_permission(p).await) })
            .buffer_unordered(PERMISSION_CONCURRENCY)
            .collect()
            .await;
        let mut granted = 0;
        for (p, r) in results {
            match r {
                Ok(()) => granted += 1,
                Err(e) => tracing::debug!(peer = %p.ip(), "{:#}", e),
            }
        }
        granted
    }

    /// Whether `ip` has a permission (relayed checks go only there).
    pub fn permits(&self, ip: IpAddr) -> bool {
        lock(&self.permitted).contains(&ip)
    }

    /// Bind `channel` to `peer_addr` (RFC 5766 section 11): relayed data
    /// then goes with a 4-byte header instead of a 36-byte indication.
    pub async fn channel_bind(&self, peer_addr: SocketAddr, channel: u16) -> Result<()> {
        if !(FIRST_CHANNEL..=LAST_CHANNEL).contains(&channel) {
            bail!("Channel number must be in range 0x4000..0x7FFE");
        }
        let answer = self
            .signed_request(CHANNEL_BIND_REQUEST, |txn| {
                // CHANNEL-NUMBER: the number and two bytes RFFU.
                let mut cn = vec![0u8; 4];
                cn[0..2].copy_from_slice(&channel.to_be_bytes());
                vec![
                    (ATTR_CHANNEL_NUMBER, cn),
                    (ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer_addr, txn)),
                ]
            })
            .await?;
        match answer {
            TurnResponse::Success => {
                let mut ch = lock(&self.inbox.channels);
                ch.by_peer.insert(peer_addr, channel);
                ch.by_number.insert(channel, peer_addr);
                drop(ch);
                // A binding is a permission too.
                lock(&self.permitted).insert(peer_addr.ip());
                tracing::debug!("TURN channel {:#06x} bound to {}", channel, peer_addr);
                Ok(())
            }
            TurnResponse::Error { code, reason, .. } => {
                bail!("TURN ChannelBind failed: {} {}", code, reason)
            }
            _ => bail!("Unexpected TURN ChannelBind response"),
        }
    }

    /// Bind a channel to `peer_addr` (the next free number) unless one is
    /// bound already; its number.
    pub async fn bind(&self, peer_addr: SocketAddr) -> Result<u16> {
        let number = {
            let ch = lock(&self.inbox.channels);
            if let Some(n) = ch.by_peer.get(&peer_addr) {
                return Ok(*n);
            }
            (FIRST_CHANNEL..=LAST_CHANNEL)
                .find(|n| !ch.by_number.contains_key(n))
                .context("No free TURN channel")?
        };
        self.channel_bind(peer_addr, number).await?;
        Ok(number)
    }

    /// Refresh the allocation for `lifetime` seconds (0 releases it, RFC
    /// 5766 section 7); the lifetime the relay granted.
    pub async fn refresh(&self, lifetime: u32) -> Result<u32> {
        let answer = self
            .signed_request(REFRESH_REQUEST, |_| {
                vec![(ATTR_LIFETIME, lifetime.to_be_bytes().to_vec())]
            })
            .await?;
        match answer {
            // (An answer without a LIFETIME granted what was asked.)
            TurnResponse::Refreshed { lifetime: granted } => {
                let granted = if granted == 0 { lifetime } else { granted };
                let mut a = lock(&self.allocation);
                a.lifetime = granted;
                a.granted = Some(tokio::time::Instant::now());
                Ok(granted)
            }
            TurnResponse::Error { code, reason, .. } => {
                bail!("TURN Refresh failed: {} {}", code, reason)
            }
            _ => bail!("Unexpected TURN Refresh response"),
        }
    }

    /// Keep the allocation, its permissions and its channels alive until
    /// dropped: the allocation is refreshed a minute before it ends (half
    /// way through a lifetime under two minutes, as WebRTC does), the
    /// permissions and bindings every `every` (a minute before a
    /// permission ends). A refresh that fails renewed nothing: it is tried
    /// again after [`REFRESH_RETRY`] (sooner when less time is left)
    /// while what it refreshes still lasts.
    pub async fn keep_alive(self: Arc<Self>, every: Duration) {
        // From when the allocation was granted: a call that rang for a
        // while before using it refreshes it on time (at once if due).
        let started = tokio::time::Instant::now();
        let (lifetime, granted) = {
            let a = lock(&self.allocation);
            (a.lifetime, a.granted.unwrap_or(started))
        };
        let mut expires = granted + Duration::from_secs(u64::from(lifetime));
        let mut next_alloc = granted + refresh_delay(lifetime);
        let mut next_perm = started + every;
        loop {
            tokio::time::sleep_until(next_alloc.min(next_perm)).await;
            let now = tokio::time::Instant::now();
            if now >= next_alloc {
                let lifetime = self.lifetime();
                let result = self.refresh(lifetime).await;
                let now = tokio::time::Instant::now();
                match result {
                    Ok(granted) => {
                        tracing::debug!(granted, "TURN allocation refreshed");
                        expires = now + Duration::from_secs(u64::from(granted));
                        next_alloc = now + refresh_delay(granted);
                    }
                    Err(e) => {
                        let left = expires.saturating_duration_since(now);
                        tracing::warn!(
                            left_s = left.as_secs(),
                            "TURN allocation refresh failed: {:#}",
                            e
                        );
                        next_alloc = now + retry_delay(left).unwrap_or(every);
                    }
                }
            }
            if now >= next_perm {
                let ips: Vec<SocketAddr> = lock(&self.permitted)
                    .iter()
                    .map(|ip| SocketAddr::new(*ip, 0))
                    .collect();
                let granted = self.create_permissions(&ips).await;
                let mut failed = granted < ips.len();
                if failed {
                    tracing::warn!(granted, of = ips.len(), "TURN permission refresh failed");
                }
                let bound: Vec<(SocketAddr, u16)> = lock(&self.inbox.channels)
                    .by_peer
                    .iter()
                    .map(|(p, n)| (*p, *n))
                    .collect();
                for (peer, n) in bound {
                    if let Err(e) = self.channel_bind(peer, n).await {
                        tracing::warn!("TURN channel refresh failed: {:#}", e);
                        failed = true;
                    }
                }
                // A permission lasts a minute past its refresh: a failed
                // one is tried again soon.
                next_perm = tokio::time::Instant::now()
                    + if failed {
                        REFRESH_RETRY.min(every)
                    } else {
                        every
                    };
            }
        }
    }

    /// Release the allocation now, without waiting for an answer (a
    /// Refresh with lifetime 0; over TCP or TLS, closing the connection
    /// releases it too).
    pub fn release(&self) {
        if lock(&self.allocation).relay.take().is_none() {
            return;
        }
        let Some((realm, nonce, key)) = self.credentials() else {
            return;
        };
        let txn = ice::generate_transaction_id();
        let mut buf = build_stun_header(REFRESH_REQUEST, &txn);
        append_attr(&mut buf, ATTR_LIFETIME, &0u32.to_be_bytes());
        append_auth_attrs(&mut buf, &self.username, Some(&realm), Some(&nonce));
        let buf = add_message_integrity_and_fingerprint(buf, &key);
        let _ = self.try_send_raw(&buf);
        tracing::debug!("TURN allocation released");
    }

    /// Send data through the TURN relay via Send Indication (RFC 5766
    /// section 10).
    pub async fn send_indication(&self, peer_addr: SocketAddr, data: &[u8]) -> Result<()> {
        let buf = send_indication(peer_addr, data);
        self.send_raw(buf).await?;
        Ok(())
    }

    /// `data` for `peer` as the relay takes it: ChannelData on its channel,
    /// else a Send indication.
    fn wrap(&self, data: &[u8], peer: SocketAddr) -> Vec<u8> {
        let channel = lock(&self.inbox.channels).by_peer.get(&peer).copied();
        match channel {
            Some(n) => {
                let mut buf = Vec::with_capacity(data.len() + 7);
                buf.extend_from_slice(&n.to_be_bytes());
                buf.extend_from_slice(&(data.len() as u16).to_be_bytes());
                buf.extend_from_slice(data);
                // Over TCP and TLS, ChannelData is padded to four bytes.
                if matches!(self.link, Link::Stream(_)) {
                    buf.resize(buf.len().next_multiple_of(4), 0);
                }
                buf
            }
            None => send_indication(peer, data),
        }
    }

    /// Send `data` to `peer` through the relay.
    pub async fn send_to(&self, data: &[u8], peer: SocketAddr) -> std::io::Result<usize> {
        self.send_raw(self.wrap(data, peer)).await?;
        Ok(data.len())
    }

    /// [`Self::send_to`] without waiting: a full buffer drops it.
    pub fn try_send_to(&self, data: &[u8], peer: SocketAddr) -> std::io::Result<usize> {
        self.try_send_raw(&self.wrap(data, peer))?;
        Ok(data.len())
    }

    async fn send_raw(&self, buf: Vec<u8>) -> std::io::Result<()> {
        match &self.link {
            Link::Udp(s) => s.send_to(&buf, self.server_addr).await.map(|_| ()),
            Link::Stream(tx) => tx
                .send(buf)
                .await
                .map_err(|_| std::io::ErrorKind::BrokenPipe.into()),
        }
    }

    fn try_send_raw(&self, buf: &[u8]) -> std::io::Result<()> {
        match &self.link {
            Link::Udp(s) => match s.try_send_to(buf, self.server_addr) {
                Ok(_) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
                Err(e) => Err(e),
            },
            Link::Stream(tx) => match tx.try_send(buf.to_vec()) {
                Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => Ok(()),
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    Err(std::io::ErrorKind::BrokenPipe.into())
                }
            },
        }
    }

    /// The next relayed datagram: (the peer it came from, the datagram).
    /// None once the connection to the relay is gone.
    pub async fn recv(&self) -> Option<(SocketAddr, Vec<u8>)> {
        self.data.lock().await.recv().await
    }

    /// The next relayed datagram within `timeout`, or None.
    pub async fn recv_data(&self, timeout: Duration) -> Result<Option<(SocketAddr, Vec<u8>)>> {
        Ok(tokio::time::timeout(timeout, self.recv())
            .await
            .ok()
            .flatten())
    }

    /// Send `request` (transaction `txn`) and wait for its answer: an
    /// error always counts (it only fails the request); a success, when
    /// the request was signed with `key`, only with a MESSAGE-INTEGRITY
    /// made with it (others are ignored as if they never came). Over UDP
    /// the request is sent again as RFC 5389 says.
    async fn transact(
        &self,
        txn: [u8; 12],
        request: Vec<u8>,
        key: Option<&[u8]>,
    ) -> Result<TurnResponse> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        lock(&self.inbox.waiting).insert(txn, tx);
        let _waiting = Waiting(&self.inbox, txn);
        let udp = matches!(self.link, Link::Udp(_));
        self.send_raw(request.clone())
            .await
            .context("TURN request send")?;
        let deadline = tokio::time::Instant::now() + TRANSACTION_TIMEOUT;
        let mut rto = INITIAL_RTO;
        let mut resend = tokio::time::Instant::now() + rto;
        loop {
            let wake = if udp { resend.min(deadline) } else { deadline };
            match tokio::time::timeout_at(wake, rx.recv()).await {
                Ok(Some(msg)) => {
                    let ty = u16::from_be_bytes([msg[0], msg[1]]);
                    if response_signed(&msg, ty, key) {
                        return parse_turn_response(&msg, ty);
                    }
                    tracing::debug!("TURN: a response not signed with our key: ignored");
                }
                Ok(None) => bail!("TURN connection closed"),
                Err(_) if tokio::time::Instant::now() >= deadline => {
                    bail!("TURN response timeout")
                }
                Err(_) => {
                    let _ = self.send_raw(request.clone()).await;
                    rto *= 2;
                    resend = tokio::time::Instant::now() + rto;
                }
            }
        }
    }
}

impl Drop for TurnClient {
    fn drop(&mut self) {
        // The call (or the gathering that made it) is over.
        self.release();
    }
}

/// How long after a failed refresh it is tried again, at most.
pub const REFRESH_RETRY: Duration = Duration::from_secs(5);

/// When to try a failed allocation refresh again, with `left` before the
/// allocation ends: after [`REFRESH_RETRY`], or half of what is left when
/// that is less. None once it has ended (nothing is left to refresh).
pub fn retry_delay(left: Duration) -> Option<Duration> {
    if left.is_zero() {
        return None;
    }
    Some(REFRESH_RETRY.min(left / 2).max(Duration::from_millis(100)))
}

/// When to refresh an allocation of `lifetime` seconds: a minute before it
/// ends, or half way through one under two minutes (WebRTC's TurnPort).
pub fn refresh_delay(lifetime: u32) -> Duration {
    let secs = if lifetime < 120 {
        u64::from(lifetime) / 2
    } else {
        u64::from(lifetime) - 60
    };
    Duration::from_secs(secs.max(1))
}

/// Reads and writes TURN messages on a TCP or TLS stream: the reader
/// splits the stream into messages for `inbox`, the writer writes what
/// the returned sender gets.
fn run_stream<S>(stream: S, inbox: Arc<Inbox>) -> (mpsc::Sender<Vec<u8>>, Vec<AbortOnDrop<()>>)
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let (mut read, mut write) = tokio::io::split(stream);
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(WRITE_QUEUE);
    let reader = AbortOnDrop::spawn(async move {
        let mut head = [0u8; 4];
        loop {
            if read.read_exact(&mut head).await.is_err() {
                return;
            }
            let len = usize::from(u16::from_be_bytes([head[2], head[3]]));
            // A STUN message (its two first bits 00): a 20-byte header and
            // `len` bytes; ChannelData: 4 bytes and `len`, padded to four.
            let (whole, padded) = if head[0] & 0xC0 == 0 {
                (STUN_HEADER_SIZE + len, STUN_HEADER_SIZE + len)
            } else {
                (4 + len, (4 + len).next_multiple_of(4))
            };
            let mut msg = vec![0u8; padded];
            msg[..4].copy_from_slice(&head);
            if read.read_exact(&mut msg[4..]).await.is_err() {
                return;
            }
            msg.truncate(whole);
            inbox.take(&msg);
        }
    });
    let writer = AbortOnDrop::spawn(async move {
        while let Some(m) = rx.recv().await {
            // (Flushed: TLS may hold a record back otherwise.)
            if write.write_all(&m).await.is_err() || write.flush().await.is_err() {
                return;
            }
        }
    });
    (tx, vec![reader, writer])
}

/// Allocate at `server`, following its redirections (300 Try Alternate,
/// as Teams' default relay answers over UDP) to the relay it names.
pub async fn allocate_at(
    server: &TurnServer,
    username: &str,
    credential: &str,
) -> Result<TurnClient> {
    let name = server.host.trim_start_matches('[').trim_end_matches(']');
    let mut client = TurnClient::new(server, username, credential).await?;
    for _ in 0..=MAX_REDIRECTS {
        let err = match client.allocate().await {
            Ok(_) => return Ok(client),
            Err(e) => e,
        };
        let Some(alt) = err.downcast_ref::<TryAlternate>() else {
            return Err(err);
        };
        tracing::info!(from = %client.server_addr, to = %alt.server, "TURN: the relay redirects");
        let next =
            TurnClient::connect(alt.server, server.transport, name, username, credential).await?;
        *lock(&next.auth) = Auth {
            realm: alt.realm.clone(),
            nonce: alt.nonce.clone(),
        };
        client = next;
    }
    bail!("TURN: too many redirections")
}

/// Whether a response to a request made with `key` may be used: an error
/// always (it only fails the request), a success only when its
/// MESSAGE-INTEGRITY was made with `key`. Without a key (the first,
/// unauthenticated Allocate) nothing can be checked.
fn response_signed(data: &[u8], msg_type: u16, key: Option<&[u8]>) -> bool {
    let error = (msg_type & 0x0110) == 0x0110;
    match key {
        Some(key) if !error => ice::verify_message_integrity(data, key),
        _ => true,
    }
}

// ---------------------------------------------------------------------------
// TURN message building helpers
// ---------------------------------------------------------------------------

fn build_stun_header(msg_type: u16, txn_id: &[u8; 12]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(128);
    buf.extend_from_slice(&msg_type.to_be_bytes());
    buf.extend_from_slice(&0u16.to_be_bytes()); // length placeholder
    buf.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    buf.extend_from_slice(txn_id);
    buf
}

fn build_allocate_request(
    txn_id: &[u8; 12],
    username: Option<&str>,
    realm: Option<&str>,
    nonce: Option<&str>,
) -> Vec<u8> {
    let mut buf = build_stun_header(ALLOCATE_REQUEST, txn_id);

    // REQUESTED-TRANSPORT: UDP (17)
    let mut transport_val = [0u8; 4];
    transport_val[0] = TRANSPORT_UDP;
    append_attr(&mut buf, ATTR_REQUESTED_TRANSPORT, &transport_val);

    // Auth attributes if provided
    if let Some(username) = username {
        append_auth_attrs(&mut buf, username, realm, nonce);
    }

    // Update length
    let attr_len = (buf.len() - STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&attr_len.to_be_bytes());

    buf
}

/// A Send indication carrying `data` to `peer` (unsigned, RFC 5766 10.1).
fn send_indication(peer: SocketAddr, data: &[u8]) -> Vec<u8> {
    let txn = ice::generate_transaction_id();
    let mut buf = build_stun_header(SEND_INDICATION, &txn);
    append_attr(
        &mut buf,
        ATTR_XOR_PEER_ADDRESS,
        &encode_xor_address(peer, &txn),
    );
    append_attr(&mut buf, ATTR_DATA, data);
    let attr_len = (buf.len() - STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&attr_len.to_be_bytes());
    buf
}

fn append_auth_attrs(buf: &mut Vec<u8>, username: &str, realm: Option<&str>, nonce: Option<&str>) {
    append_attr(buf, ATTR_USERNAME, username.as_bytes());
    if let Some(realm) = realm {
        append_attr(buf, ATTR_REALM, realm.as_bytes());
    }
    if let Some(nonce) = nonce {
        append_attr(buf, ATTR_NONCE, nonce.as_bytes());
    }
}

fn append_attr(buf: &mut Vec<u8>, attr_type: u16, value: &[u8]) {
    buf.extend_from_slice(&attr_type.to_be_bytes());
    buf.extend_from_slice(&(value.len() as u16).to_be_bytes());
    buf.extend_from_slice(value);
    let pad = (4 - (value.len() % 4)) % 4;
    for _ in 0..pad {
        buf.push(0);
    }
}

fn add_message_integrity_and_fingerprint(mut buf: Vec<u8>, key: &[u8]) -> Vec<u8> {
    // MESSAGE-INTEGRITY
    let mi_offset = buf.len();
    let mi_length = (mi_offset - STUN_HEADER_SIZE + 24) as u16;
    buf[2..4].copy_from_slice(&mi_length.to_be_bytes());

    let mut mac = HmacSha1::new_from_slice(key).expect("HMAC key");
    mac.update(&buf);
    let hmac_result = mac.finalize().into_bytes();
    append_attr(&mut buf, ATTR_MESSAGE_INTEGRITY, &hmac_result[..20]);

    // FINGERPRINT
    let fp_offset = buf.len();
    let fp_length = (fp_offset - STUN_HEADER_SIZE + 8) as u16;
    buf[2..4].copy_from_slice(&fp_length.to_be_bytes());

    let crc = crc32(&buf);
    let fingerprint = crc ^ FINGERPRINT_XOR;
    append_attr(&mut buf, ATTR_FINGERPRINT, &fingerprint.to_be_bytes());

    buf
}

/// The TURN long-term credential key (RFC 5389 15.4):
/// MD5(username ":" realm ":" password). The password is used as given
/// (SASLprep is the identity for the ASCII credentials TURN servers issue).
fn compute_long_term_key(username: &str, realm: &str, password: &str) -> Vec<u8> {
    use md5::{Digest, Md5};
    Md5::digest(format!("{username}:{realm}:{password}").as_bytes()).to_vec()
}

fn encode_xor_address(addr: SocketAddr, txn_id: &[u8]) -> Vec<u8> {
    let mut val = Vec::new();
    val.push(0); // reserved
    match addr.ip() {
        IpAddr::V4(ip) => {
            val.push(0x01);
            let xport = addr.port() ^ (MAGIC_COOKIE >> 16) as u16;
            val.extend_from_slice(&xport.to_be_bytes());
            let ip_bytes = ip.octets();
            let cookie = MAGIC_COOKIE.to_be_bytes();
            for i in 0..4 {
                val.push(ip_bytes[i] ^ cookie[i]);
            }
        }
        IpAddr::V6(ip) => {
            val.push(0x02);
            let xport = addr.port() ^ (MAGIC_COOKIE >> 16) as u16;
            val.extend_from_slice(&xport.to_be_bytes());
            let ip_bytes = ip.octets();
            let mut xor_key = [0u8; 16];
            xor_key[..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
            if txn_id.len() >= 12 {
                xor_key[4..16].copy_from_slice(&txn_id[..12]);
            }
            for i in 0..16 {
                val.push(ip_bytes[i] ^ xor_key[i]);
            }
        }
    }
    val
}

fn decode_xor_address(value: &[u8], txn_id: &[u8]) -> Option<SocketAddr> {
    if value.len() < 4 {
        return None;
    }
    let family = value[1];
    let xport = u16::from_be_bytes([value[2], value[3]]);
    let port = xport ^ (MAGIC_COOKIE >> 16) as u16;

    match family {
        0x01 if value.len() >= 8 => {
            let cookie = MAGIC_COOKIE.to_be_bytes();
            let ip = Ipv4Addr::new(
                value[4] ^ cookie[0],
                value[5] ^ cookie[1],
                value[6] ^ cookie[2],
                value[7] ^ cookie[3],
            );
            Some(SocketAddr::new(IpAddr::V4(ip), port))
        }
        0x02 if value.len() >= 20 => {
            let mut xor_key = [0u8; 16];
            xor_key[..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
            if txn_id.len() >= 12 {
                xor_key[4..16].copy_from_slice(&txn_id[..12]);
            }
            let mut octets = [0u8; 16];
            for i in 0..16 {
                octets[i] = value[4 + i] ^ xor_key[i];
            }
            let ip = std::net::Ipv6Addr::from(octets);
            Some(SocketAddr::new(IpAddr::V6(ip), port))
        }
        _ => None,
    }
}

/// A plain (not XORed) address attribute, as ALTERNATE-SERVER is written.
fn decode_plain_address(value: &[u8]) -> Option<SocketAddr> {
    let port = u16::from_be_bytes([*value.get(2)?, *value.get(3)?]);
    match value.get(1)? {
        0x01 => {
            let o: [u8; 4] = value.get(4..8)?.try_into().ok()?;
            Some(SocketAddr::new(IpAddr::from(o), port))
        }
        0x02 => {
            let o: [u8; 16] = value.get(4..20)?.try_into().ok()?;
            Some(SocketAddr::new(IpAddr::from(o), port))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// TURN response parsing
// ---------------------------------------------------------------------------

enum TurnResponse {
    AllocateSuccess {
        relay_addr: SocketAddr,
        mapped_addr: Option<SocketAddr>,
        lifetime: u32,
    },
    /// A Refresh's success: the lifetime granted.
    Refreshed {
        lifetime: u32,
    },
    Success,
    Error {
        code: u16,
        reason: String,
        realm: Option<String>,
        nonce: Option<String>,
        /// With 300 Try Alternate: the relay to use.
        alternate: Option<SocketAddr>,
    },
}

fn parse_turn_response(data: &[u8], msg_type: u16) -> Result<TurnResponse> {
    let txn_id = &data[8..20];
    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let attrs_end = std::cmp::min(STUN_HEADER_SIZE + msg_len, data.len());

    // Check for error response
    if msg_type == ALLOCATE_ERROR_RESPONSE || (msg_type & 0x0110) == 0x0110 {
        let mut code: u16 = 0;
        let mut reason = String::new();
        let mut realm = None;
        let mut nonce = None;
        let mut alternate = None;

        iter_attrs(data, attrs_end, |attr_type, value| match attr_type {
            ATTR_ERROR_CODE if value.len() >= 4 => {
                let class = (value[2] & 0x07) as u16;
                let number = value[3] as u16;
                code = class * 100 + number;
                if value.len() > 4 {
                    reason = String::from_utf8_lossy(&value[4..]).to_string();
                }
            }
            ATTR_REALM => {
                realm = Some(String::from_utf8_lossy(value).to_string());
            }
            ATTR_NONCE => {
                nonce = Some(String::from_utf8_lossy(value).to_string());
            }
            ATTR_ALTERNATE_SERVER => {
                alternate = decode_plain_address(value);
            }
            _ => {}
        });

        return Ok(TurnResponse::Error {
            code,
            reason,
            realm,
            nonce,
            alternate,
        });
    }

    // Allocate success
    if msg_type == ALLOCATE_RESPONSE {
        let mut relay_addr = None;
        let mut mapped_addr = None;
        let mut lifetime = 600u32;

        iter_attrs(data, attrs_end, |attr_type, value| match attr_type {
            ATTR_XOR_RELAYED_ADDRESS => {
                relay_addr = decode_xor_address(value, txn_id);
            }
            ATTR_XOR_MAPPED_ADDRESS => {
                mapped_addr = decode_xor_address(value, txn_id);
            }
            ATTR_LIFETIME if value.len() >= 4 => {
                lifetime = u32::from_be_bytes([value[0], value[1], value[2], value[3]]);
            }
            _ => {}
        });

        if let Some(relay_addr) = relay_addr {
            return Ok(TurnResponse::AllocateSuccess {
                relay_addr,
                mapped_addr,
                lifetime,
            });
        }
        bail!("Allocate response missing XOR-RELAYED-ADDRESS");
    }

    if msg_type == REFRESH_RESPONSE {
        let mut lifetime = 0u32;
        iter_attrs(data, attrs_end, |attr_type, value| {
            if attr_type == ATTR_LIFETIME && value.len() >= 4 {
                lifetime = u32::from_be_bytes([value[0], value[1], value[2], value[3]]);
            }
        });
        return Ok(TurnResponse::Refreshed { lifetime });
    }

    // Generic success (CreatePermission, ChannelBind responses)
    if msg_type == CREATE_PERMISSION_RESPONSE || msg_type == CHANNEL_BIND_RESPONSE {
        return Ok(TurnResponse::Success);
    }

    bail!("Unknown TURN response type: 0x{:04x}", msg_type);
}

/// A Data indication's peer and where its DATA is in `data`.
fn data_indication(data: &[u8]) -> Option<(SocketAddr, std::ops::Range<usize>)> {
    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let attrs_end = std::cmp::min(STUN_HEADER_SIZE + msg_len, data.len());
    let txn_id = &data[8..20];
    let mut peer_addr = None;
    let mut payload = None;
    let mut pos = STUN_HEADER_SIZE;
    while pos + 4 <= attrs_end {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        let start = pos + 4;
        let end = start + attr_len;
        if end > attrs_end {
            break;
        }
        match attr_type {
            ATTR_XOR_PEER_ADDRESS => peer_addr = decode_xor_address(&data[start..end], txn_id),
            ATTR_DATA => payload = Some(start..end),
            _ => {}
        }
        pos = start + ((attr_len + 3) & !3);
    }
    Some((peer_addr?, payload?))
}

/// Iterate over STUN/TURN attributes in a message.
fn iter_attrs(data: &[u8], attrs_end: usize, mut f: impl FnMut(u16, &[u8])) {
    let mut pos = STUN_HEADER_SIZE;
    while pos + 4 <= attrs_end {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        let attr_start = pos + 4;
        let attr_end = attr_start + attr_len;
        if attr_end > attrs_end {
            break;
        }
        f(attr_type, &data[attr_start..attr_end]);
        pos = attr_start + ((attr_len + 3) & !3);
    }
}

/// Check if a packet is a TURN message (Data Indication or Send Indication).
pub fn is_turn_data_message(data: &[u8]) -> bool {
    if data.len() < STUN_HEADER_SIZE {
        return false;
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    let magic = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    magic == MAGIC_COOKIE && (msg_type == DATA_INDICATION || msg_type == SEND_INDICATION)
}

/// Check if a packet is a ChannelData message (first two bits nonzero).
pub fn is_channel_data(data: &[u8]) -> bool {
    data.len() >= 4 && (data[0] & 0xC0) != 0
}

// ---------------------------------------------------------------------------
// CRC-32 (reused from ice.rs pattern, needed for FINGERPRINT)
// ---------------------------------------------------------------------------

const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0u32;
    while i < 256 {
        let mut crc = i;
        let mut j = 0;
        while j < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        table[i as usize] = crc;
        i += 1;
    }
    table
};

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for &byte in data {
        let idx = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[idx];
    }
    crc ^ 0xFFFFFFFF
}

/// The TURN server's replies as [`TurnClient`] reads them (relayed data,
/// else an answer to our request), for the fuzzers in `fuzz/` only (the
/// `fuzzing` feature; never in a normal build).
#[cfg(feature = "fuzzing")]
#[cfg_attr(ost_coverage, coverage(off))]
#[doc(hidden)]
pub mod fuzzing {
    use super::*;

    /// One datagram from the TURN server, past the checks the reader makes
    /// (a whole STUN header; the magic cookie for an answer) and into the
    /// parsers it hands it to.
    pub fn turn_message(data: &[u8]) {
        let (data_tx, _data_rx) = mpsc::channel(1);
        let inbox = Inbox {
            waiting: Mutex::default(),
            channels: Mutex::default(),
            data: data_tx,
        };
        lock(&inbox.channels)
            .by_number
            .insert(0x4000, SocketAddr::from(([192, 0, 2, 1], 9)));
        inbox.take(data);
        if data.len() < STUN_HEADER_SIZE {
            return;
        }
        let msg_type = u16::from_be_bytes([data[0], data[1]]);
        if u32::from_be_bytes([data[4], data[5], data[6], data[7]]) == MAGIC_COOKIE {
            let _ = parse_turn_response(data, msg_type);
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_client_socket_follows_the_servers_family() {
        let v6: SocketAddr = "[2001:db8::1]:3478".parse().unwrap();
        let v4: SocketAddr = "192.0.2.1:3478".parse().unwrap();
        assert_eq!(unspecified_for(v6), "[::]:0".parse().unwrap());
        assert_eq!(unspecified_for(v4), "0.0.0.0:0".parse().unwrap());
    }

    /// A STUN message from `buf` with its length set (unsigned).
    fn sealed(mut buf: Vec<u8>) -> Vec<u8> {
        let len = (buf.len() - STUN_HEADER_SIZE) as u16;
        buf[2..4].copy_from_slice(&len.to_be_bytes());
        buf
    }

    /// An Allocate is taken only from the server's address and, once
    /// credentials are used, only when signed with them; an allocation
    /// granted without credentials isn't used, and relayed data from
    /// another address isn't the peer's.
    #[tokio::test]
    async fn turn_answers_count_only_from_the_server_and_signed() {
        let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let stranger = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let ts = TurnServer {
            host: "127.0.0.1".into(),
            port: server.local_addr().unwrap().port(),
            transport: TurnTransport::Udp,
        };
        // (Passwords made at run time: tests keep no fixed keys.)
        let pass = uuid::Uuid::new_v4().simple().to_string();
        let other = uuid::Uuid::new_v4().simple().to_string();
        let key = compute_long_term_key("user", "realm", &pass);
        let wrong = compute_long_term_key("user", "realm", &other);
        let relay = |n: u8| -> SocketAddr { format!("192.0.2.{n}:50000").parse().unwrap() };
        let allocated = |txn: &[u8; 12], at: SocketAddr| {
            let mut b = build_stun_header(ALLOCATE_RESPONSE, txn);
            append_attr(
                &mut b,
                ATTR_XOR_RELAYED_ADDRESS,
                &encode_xor_address(at, txn),
            );
            b
        };
        let client = TurnClient::new(&ts, "user", &pass).await.unwrap();
        let srv = tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            // The first Allocate: 401 with realm and nonce.
            let (_, from) = server.recv_from(&mut buf).await.unwrap();
            let txn: [u8; 12] = buf[8..20].try_into().unwrap();
            let mut e = build_stun_header(ALLOCATE_ERROR_RESPONSE, &txn);
            append_attr(&mut e, ATTR_ERROR_CODE, &[0, 0, 4, 1]);
            append_attr(&mut e, ATTR_REALM, b"realm");
            append_attr(&mut e, ATTR_NONCE, b"nonce");
            server.send_to(&sealed(e), from).await.unwrap();
            // The signed one.
            let (n, from) = server.recv_from(&mut buf).await.unwrap();
            assert!(ice::verify_message_integrity(&buf[..n], &key));
            let txn: [u8; 12] = buf[8..20].try_into().unwrap();
            // Signed, from elsewhere: ignored.
            let signed = add_message_integrity_and_fingerprint(allocated(&txn, relay(1)), &key);
            stranger.send_to(&signed, from).await.unwrap();
            // From the server, unsigned or signed with another key: ignored.
            server
                .send_to(&sealed(allocated(&txn, relay(2))), from)
                .await
                .unwrap();
            let forged = add_message_integrity_and_fingerprint(allocated(&txn, relay(3)), &wrong);
            server.send_to(&forged, from).await.unwrap();
            // From the server, signed: taken.
            let good = add_message_integrity_and_fingerprint(allocated(&txn, relay(4)), &key);
            server.send_to(&good, from).await.unwrap();
            // Relayed data: only the server's counts.
            let ind_txn = [7u8; 12];
            let data = |byte: u8| {
                let mut d = build_stun_header(DATA_INDICATION, &ind_txn);
                append_attr(
                    &mut d,
                    ATTR_XOR_PEER_ADDRESS,
                    &encode_xor_address(relay(9), &ind_txn),
                );
                append_attr(&mut d, ATTR_DATA, &[byte, 2, 3]);
                sealed(d)
            };
            stranger.send_to(&data(1), from).await.unwrap();
            server.send_to(&data(9), from).await.unwrap();
            // ChannelData on a channel nobody bound is nobody's.
            server
                .send_to(&[0x40, 0x00, 0x00, 0x03, 5, 5, 5, 0], from)
                .await
                .unwrap();
            (server, stranger)
        });
        assert_eq!(client.allocate().await.unwrap(), relay(4));
        let got = client.recv_data(Duration::from_secs(5)).await.unwrap();
        assert_eq!(got, Some((relay(9), vec![9, 2, 3])));
        assert_eq!(
            client.recv_data(Duration::from_millis(200)).await.unwrap(),
            None
        );
        let (server, _stranger) = srv.await.unwrap();

        // A server that allocates without asking for credentials isn't
        // used.
        let client = TurnClient::new(&ts, "user", &pass).await.unwrap();
        let srv = tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            let (_, from) = server.recv_from(&mut buf).await.unwrap();
            let txn: [u8; 12] = buf[8..20].try_into().unwrap();
            server
                .send_to(&sealed(allocated(&txn, relay(5))), from)
                .await
                .unwrap();
        });
        let err = client.allocate().await.unwrap_err();
        assert!(
            format!("{err:#}").contains("without authentication"),
            "{err:#}"
        );
        srv.await.unwrap();
    }

    #[tokio::test]
    async fn an_ipv6_literal_server_resolves() {
        for host in ["::1", "[::1]"] {
            let server = TurnServer {
                host: host.into(),
                port: 3478,
                transport: TurnTransport::Udp,
            };
            // Hosts without IPv6 can't bind the socket; the address
            // must still resolve (it didn't as "::1:3478").
            match TurnClient::new(&server, "u", "p").await {
                Ok(c) => {
                    assert_eq!(c.server_addr(), "[::1]:3478".parse().unwrap());
                    assert!(c.local_addr().unwrap().is_ipv6());
                }
                Err(e) => assert!(!format!("{e:#}").contains("resolve"), "{host}: {e:#}"),
            }
        }
    }

    #[test]
    fn long_term_key_is_md5_of_user_realm_password() {
        let key = compute_long_term_key("alice", "example.org", "pa55");
        let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "88be51cf16421966264ea36d34b4ae1e");
    }

    #[test]
    fn refreshes_come_a_minute_early_or_half_way() {
        assert_eq!(refresh_delay(600), Duration::from_secs(540));
        assert_eq!(refresh_delay(120), Duration::from_secs(60));
        assert_eq!(refresh_delay(100), Duration::from_secs(50));
        // Never at once, even for a lifetime of 0 or 1.
        assert_eq!(refresh_delay(0), Duration::from_secs(1));
        assert_eq!(refresh_delay(1), Duration::from_secs(1));
    }

    #[test]
    fn failed_refreshes_are_tried_again_while_the_allocation_lasts() {
        assert_eq!(
            retry_delay(Duration::from_secs(60)),
            Some(Duration::from_secs(5))
        );
        assert_eq!(
            retry_delay(Duration::from_secs(4)),
            Some(Duration::from_secs(2))
        );
        assert_eq!(
            retry_delay(Duration::from_millis(50)),
            Some(Duration::from_millis(100))
        );
        assert_eq!(retry_delay(Duration::ZERO), None);
    }

    #[test]
    fn alternate_servers_are_plain_addresses() {
        let v4 = [0, 1, 0x0D, 0x96, 52, 115, 173, 40];
        assert_eq!(
            decode_plain_address(&v4),
            Some("52.115.173.40:3478".parse().unwrap())
        );
        let mut v6 = vec![0, 2, 0x0D, 0x96];
        v6.extend_from_slice(
            &"2001:db8::5"
                .parse::<std::net::Ipv6Addr>()
                .unwrap()
                .octets(),
        );
        assert_eq!(
            decode_plain_address(&v6),
            Some("[2001:db8::5]:3478".parse().unwrap())
        );
        assert_eq!(decode_plain_address(&v4[..6]), None);
        assert_eq!(decode_plain_address(&[0, 3, 0, 1, 1, 2, 3, 4]), None);
    }

    #[test]
    fn test_build_allocate_request_basic() {
        let txn = [0x42u8; 12];
        let req = build_allocate_request(&txn, None, None, None);

        // Should be a valid STUN message
        assert!(req.len() >= STUN_HEADER_SIZE);
        let msg_type = u16::from_be_bytes([req[0], req[1]]);
        assert_eq!(msg_type, ALLOCATE_REQUEST);
        let magic = u32::from_be_bytes([req[4], req[5], req[6], req[7]]);
        assert_eq!(magic, MAGIC_COOKIE);

        // Should contain REQUESTED-TRANSPORT attribute
        let mut found_transport = false;
        iter_attrs(&req, req.len(), |attr_type, value| {
            if attr_type == ATTR_REQUESTED_TRANSPORT {
                found_transport = true;
                assert_eq!(value[0], TRANSPORT_UDP);
            }
        });
        assert!(found_transport);
    }

    #[test]
    fn test_encode_decode_xor_address_roundtrip() {
        let txn = [0x01u8; 12];
        let addr: SocketAddr = "192.168.1.100:12345".parse().unwrap();
        let encoded = encode_xor_address(addr, &txn);
        let decoded = decode_xor_address(&encoded, &txn).unwrap();
        assert_eq!(decoded, addr);
    }

    #[test]
    fn test_is_turn_data_message() {
        let mut msg = vec![0u8; 24];
        // Data Indication type
        msg[0] = 0x00;
        msg[1] = 0x17;
        // Magic cookie
        msg[4] = 0x21;
        msg[5] = 0x12;
        msg[6] = 0xA4;
        msg[7] = 0x42;
        assert!(is_turn_data_message(&msg));

        // Not a TURN message
        assert!(!is_turn_data_message(&[0u8; 10]));
    }

    #[test]
    fn test_is_channel_data() {
        // Channel number 0x4000
        let msg = [0x40, 0x00, 0x00, 0x04, 0x01, 0x02, 0x03, 0x04];
        assert!(is_channel_data(&msg));

        // STUN message (first two bits = 00)
        let stun = [0x00, 0x01, 0x00, 0x00];
        assert!(!is_channel_data(&stun));
    }

    #[test]
    fn test_message_integrity_and_fingerprint() {
        let txn = [0xABu8; 12];
        let req = build_allocate_request(&txn, Some("testuser"), Some("realm"), Some("nonce"));
        let key = b"testpassword";
        let final_msg = add_message_integrity_and_fingerprint(req, key);

        // Should have FINGERPRINT as last attribute
        let len = final_msg.len();
        let fp_type = u16::from_be_bytes([final_msg[len - 8], final_msg[len - 7]]);
        assert_eq!(fp_type, ATTR_FINGERPRINT);

        // Verify CRC
        let fp_val = u32::from_be_bytes([
            final_msg[len - 4],
            final_msg[len - 3],
            final_msg[len - 2],
            final_msg[len - 1],
        ]);
        let computed_crc = crc32(&final_msg[..len - 8]);
        assert_eq!(fp_val, computed_crc ^ FINGERPRINT_XOR);
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod relay_tests;

/// A TURN server on 127.0.0.1 that relays, for the relay media path's
/// tests.
#[cfg(test)]
#[path = "turn_loopback_tests.rs"]
pub(in crate::calling) mod loopback;
