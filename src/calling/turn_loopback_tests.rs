// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A TURN server on 127.0.0.1 that really relays (RFC 5766 over UDP and
//! TCP), for tests of the relay media path: allocations with long-term
//! credentials (401 first), 300 Try Alternate when told to, refreshes and
//! releases, permissions, channel bindings, Send and Data indications and
//! ChannelData. It counts what it relays each way.

use super::*;
use openssl::ssl::{SslAcceptor, SslMethod, SslStream};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream as StdTcpStream, UdpSocket as StdUdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};

pub(in crate::calling) const REALM: &str = "rtcmedia";
pub(in crate::calling) const USER: &str = "loopback-user";

/// The relay's password, made up at run time (tests keep no fixed keys).
pub(in crate::calling) fn pass() -> &'static str {
    static PASS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASS.get_or_init(|| uuid::Uuid::new_v4().simple().to_string())
}

/// How the server behaves.
#[derive(Clone, Default)]
pub(in crate::calling) struct Options {
    /// Allocation lifetime granted (default 600 s).
    pub lifetime: Option<u32>,
    /// Answer every Allocate with 300 Try Alternate to this relay.
    pub redirect: Option<SocketAddr>,
    /// Refuse allocations (486 Allocation Quota Reached).
    pub refuse: bool,
    /// Answer nothing at all (a relay that can't be reached).
    pub silent: bool,
    /// Refuse this many Refresh requests (500) before granting them.
    pub refuse_refreshes: usize,
    /// Refuse every ChannelBind (403): Send indications only.
    pub refuse_channels: bool,
}

/// What the server saw and did.
#[derive(Default, Clone, Debug)]
pub(in crate::calling) struct Counts {
    pub allocations: usize,
    /// Lifetimes asked for in Refresh requests (0: a release).
    pub refreshes: Vec<u32>,
    pub permissions: usize,
    pub bindings: usize,
    pub bindings_refused: usize,
    /// Datagrams relayed from the client to peers, and from peers to the
    /// client.
    pub to_peers: usize,
    pub to_client: usize,
    /// Signed requests whose MESSAGE-INTEGRITY was wrong.
    pub bad_signatures: usize,
    /// STUN Binding requests answered (the relay as a STUN server).
    pub bindings_answered: usize,
}

/// How the server reaches one client.
#[derive(Clone)]
enum Client {
    Udp(Arc<StdUdpSocket>, SocketAddr),
    Tcp(Arc<Mutex<StdTcpStream>>),
    Tls(Arc<Mutex<SslStream<StdTcpStream>>>),
}

/// `msg` on a stream: ChannelData padded to four bytes (RFC 5766 2.1).
fn write_framed(w: &mut impl Write, msg: &[u8]) {
    let mut m = msg.to_vec();
    if (0x40..=0x7F).contains(&m[0]) {
        m.resize(m.len().next_multiple_of(4), 0);
    }
    let _ = w.write_all(&m).and_then(|()| w.flush());
}

impl Client {
    fn send(&self, msg: &[u8]) {
        match self {
            Client::Udp(s, to) => {
                let _ = s.send_to(msg, to);
            }
            Client::Tcp(s) => write_framed(&mut *lock(s), msg),
            Client::Tls(s) => write_framed(&mut *lock(s), msg),
        }
    }
}

/// The loopback relays' TLS certificate (self-signed, for 127.0.0.1) and
/// key, made once at run time.
fn tls_identity() -> &'static (
    openssl::x509::X509,
    openssl::pkey::PKey<openssl::pkey::Private>,
) {
    use openssl::x509::extension::{BasicConstraints, SubjectAlternativeName};
    static ID: std::sync::OnceLock<(
        openssl::x509::X509,
        openssl::pkey::PKey<openssl::pkey::Private>,
    )> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        let group =
            openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1).unwrap();
        let key = openssl::pkey::PKey::from_ec_key(openssl::ec::EcKey::generate(&group).unwrap())
            .unwrap();
        let mut name = openssl::x509::X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "loopback relay").unwrap();
        let name = name.build();
        let mut serial = openssl::bn::BigNum::new().unwrap();
        serial
            .rand(64, openssl::bn::MsbOption::MAYBE_ZERO, false)
            .unwrap();
        let mut b = openssl::x509::X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_serial_number(&serial.to_asn1_integer().unwrap())
            .unwrap();
        b.set_subject_name(&name).unwrap();
        b.set_issuer_name(&name).unwrap();
        b.set_pubkey(&key).unwrap();
        // (From a day ago: a clock stepping back mustn't make it not yet valid; TASK-0900.)
        b.set_not_before(&crate::test_support::cert_valid_from())
            .unwrap();
        b.set_not_after(&openssl::asn1::Asn1Time::days_from_now(2).unwrap())
            .unwrap();
        b.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
            .unwrap();
        let san = SubjectAlternativeName::new()
            .ip("127.0.0.1")
            .build(&b.x509v3_context(None, None))
            .unwrap();
        b.append_extension(san).unwrap();
        b.sign(&key, openssl::hash::MessageDigest::sha256())
            .unwrap();
        (b.build(), key)
    })
}

/// The certificates a TURN client in a test trusts besides the system's:
/// the loopback relays' own.
pub(in crate::calling) fn tls_roots() -> Vec<native_tls::Certificate> {
    let der = tls_identity().0.to_der().unwrap();
    vec![native_tls::Certificate::from_der(&der).unwrap()]
}

/// Reads a connection's next bytes.
type Reader = Box<dyn FnMut(&mut [u8]) -> std::io::Result<usize> + Send>;

/// Accepts TCP (or, with `tls`, TLS) connections on `listener` until
/// `stop`, each served on a thread of its own: whole TURN messages in,
/// as RFC 5766 2.1 frames them.
fn serve_streams(
    listener: TcpListener,
    tls: Option<Arc<SslAcceptor>>,
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    options: Options,
) {
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let Ok((stream, from)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            };
            let (state, stop, options, tls) =
                (state.clone(), stop.clone(), options.clone(), tls.clone());
            std::thread::spawn(move || {
                stream.set_nonblocking(false).unwrap();
                // Plain TCP reads from a clone of its own; TLS shares one
                // stream with the writers, so it reads in short turns.
                let (client, mut read): (Client, Reader) = match tls {
                    None => {
                        stream
                            .set_read_timeout(Some(Duration::from_millis(100)))
                            .unwrap();
                        let mut r = stream.try_clone().unwrap();
                        (
                            Client::Tcp(Arc::new(Mutex::new(stream))),
                            Box::new(move |buf: &mut [u8]| r.read(buf)),
                        )
                    }
                    Some(acceptor) => {
                        let Ok(tls) = acceptor.accept(stream) else {
                            return;
                        };
                        tls.get_ref()
                            .set_read_timeout(Some(Duration::from_millis(20)))
                            .unwrap();
                        let shared = Arc::new(Mutex::new(tls));
                        let r = shared.clone();
                        (
                            Client::Tls(shared),
                            Box::new(move |buf: &mut [u8]| {
                                let got = lock(&r).read(buf);
                                if got.is_err() {
                                    // (Writers' turn.)
                                    std::thread::sleep(Duration::from_millis(1));
                                }
                                got
                            }),
                        )
                    }
                };
                let mut pending: Vec<u8> = Vec::new();
                let mut buf = vec![0u8; 65536];
                while !stop.load(Ordering::Relaxed) {
                    match read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => pending.extend_from_slice(&buf[..n]),
                        Err(e)
                            if matches!(
                                e.kind(),
                                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                            ) =>
                        {
                            continue;
                        }
                        Err(_) => break,
                    }
                    while pending.len() >= 4 {
                        let len = usize::from(u16::from_be_bytes([pending[2], pending[3]]));
                        let (whole, padded) = if pending[0] & 0xC0 == 0 {
                            (STUN_HEADER_SIZE + len, STUN_HEADER_SIZE + len)
                        } else {
                            (4 + len, (4 + len).next_multiple_of(4))
                        };
                        if pending.len() < padded {
                            break;
                        }
                        let msg: Vec<u8> = pending.drain(..padded).take(whole).collect();
                        handle(&msg, from, &client, &state, &stop, &options);
                    }
                }
                // The connection closed: its allocation goes too.
                lock(&state).allocations.remove(&from);
            });
        }
    });
}

struct Alloc {
    relayed: Arc<StdUdpSocket>,
    permitted: HashSet<IpAddr>,
    channels: HashMap<u16, SocketAddr>,
}

#[derive(Default)]
struct State {
    /// By the client's address (its UDP source, or its TCP peer).
    allocations: HashMap<SocketAddr, Arc<Mutex<Alloc>>>,
    counts: Counts,
}

/// The server. It stops when dropped.
pub(in crate::calling) struct LoopbackTurn {
    pub addr: SocketAddr,
    /// The TCP and TLS listeners' addresses.
    pub tcp_addr: SocketAddr,
    pub tls_addr: SocketAddr,
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
}

fn key() -> Vec<u8> {
    compute_long_term_key(USER, REALM, pass())
}

fn message(ty: u16, txn: &[u8], attrs: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let mut t = [0u8; 12];
    t.copy_from_slice(&txn[..12]);
    let mut buf = build_stun_header(ty, &t);
    for (a, v) in attrs {
        append_attr(&mut buf, *a, v);
    }
    let len = (buf.len() - STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&len.to_be_bytes());
    buf
}

fn error(ty: u16, txn: &[u8], code: u16, reason: &str, extra: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let mut v = vec![0, 0, (code / 100) as u8, (code % 100) as u8];
    v.extend_from_slice(reason.as_bytes());
    let mut attrs = vec![(ATTR_ERROR_CODE, v)];
    attrs.extend_from_slice(extra);
    message(ty | 0x0110, txn, &attrs)
}

fn attr_of(data: &[u8], ty: u16) -> Option<Vec<u8>> {
    let len = usize::from(u16::from_be_bytes([data[2], data[3]]));
    let mut out = None;
    iter_attrs(data, (STUN_HEADER_SIZE + len).min(data.len()), |t, v| {
        if t == ty && out.is_none() {
            out = Some(v.to_vec());
        }
    });
    out
}

fn attrs_of(data: &[u8], ty: u16) -> Vec<Vec<u8>> {
    let len = usize::from(u16::from_be_bytes([data[2], data[3]]));
    let mut out = Vec::new();
    iter_attrs(data, (STUN_HEADER_SIZE + len).min(data.len()), |t, v| {
        if t == ty {
            out.push(v.to_vec());
        }
    });
    out
}

impl LoopbackTurn {
    pub(in crate::calling) fn start() -> Self {
        Self::with(Options::default())
    }

    pub(in crate::calling) fn with(options: Options) -> Self {
        let sock = Arc::new(StdUdpSocket::bind("127.0.0.1:0").unwrap());
        sock.set_read_timeout(Some(Duration::from_millis(100)))
            .unwrap();
        let addr = sock.local_addr().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let tcp_addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let stop = Arc::new(AtomicBool::new(false));
        {
            let (state, stop, options) = (state.clone(), stop.clone(), options.clone());
            std::thread::spawn(move || {
                let mut buf = vec![0u8; 65536];
                while !stop.load(Ordering::Relaxed) {
                    let Ok((n, from)) = sock.recv_from(&mut buf) else {
                        continue;
                    };
                    let client = Client::Udp(sock.clone(), from);
                    handle(&buf[..n], from, &client, &state, &stop, &options);
                }
            });
        }
        let tls_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        tls_listener.set_nonblocking(true).unwrap();
        let tls_addr = tls_listener.local_addr().unwrap();
        let acceptor = {
            let (cert, key) = tls_identity();
            let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
            b.set_certificate(cert).unwrap();
            b.set_private_key(key).unwrap();
            Arc::new(b.build())
        };
        serve_streams(listener, None, state.clone(), stop.clone(), options.clone());
        serve_streams(
            tls_listener,
            Some(acceptor),
            state.clone(),
            stop.clone(),
            options,
        );
        Self {
            addr,
            tcp_addr,
            tls_addr,
            state,
            stop,
        }
    }

    /// The server as a UDP TurnServer.
    pub(in crate::calling) fn udp(&self) -> TurnServer {
        TurnServer {
            host: "127.0.0.1".into(),
            port: self.addr.port(),
            transport: TurnTransport::Udp,
        }
    }

    /// The server as a TLS TurnServer (its certificate is for 127.0.0.1;
    /// test builds trust it, [`tls_roots`]).
    pub(in crate::calling) fn tls(&self) -> TurnServer {
        TurnServer {
            host: "127.0.0.1".into(),
            port: self.tls_addr.port(),
            transport: TurnTransport::Tls,
        }
    }

    /// The server as a TCP TurnServer.
    pub(in crate::calling) fn tcp(&self) -> TurnServer {
        TurnServer {
            host: "127.0.0.1".into(),
            port: self.tcp_addr.port(),
            transport: TurnTransport::Tcp,
        }
    }

    pub(in crate::calling) fn counts(&self) -> Counts {
        lock(&self.state).counts.clone()
    }

    /// Allocations alive now.
    pub(in crate::calling) fn allocations(&self) -> usize {
        lock(&self.state).allocations.len()
    }
}

impl Drop for LoopbackTurn {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// One message from a client.
fn handle(
    msg: &[u8],
    from: SocketAddr,
    client: &Client,
    state: &Arc<Mutex<State>>,
    stop: &Arc<AtomicBool>,
    options: &Options,
) {
    if options.silent || msg.len() < 4 {
        return;
    }
    // ChannelData from the client: to the bound peer.
    if (0x40..=0x7F).contains(&msg[0]) {
        let number = u16::from_be_bytes([msg[0], msg[1]]);
        let len = usize::from(u16::from_be_bytes([msg[2], msg[3]]));
        let Some(alloc) = lock(state).allocations.get(&from).cloned() else {
            return;
        };
        let a = lock(&alloc);
        if let (Some(peer), Some(data)) = (a.channels.get(&number), msg.get(4..4 + len)) {
            // Counted before it goes: whoever receives it sees the count.
            lock(state).counts.to_peers += 1;
            let _ = a.relayed.send_to(data, peer);
        }
        return;
    }
    if msg.len() < STUN_HEADER_SIZE {
        return;
    }
    let ty = u16::from_be_bytes([msg[0], msg[1]]);
    let txn = msg[8..20].to_vec();
    // The relay is a STUN server too.
    if ty == 0x0001 {
        lock(state).counts.bindings_answered += 1;
        let mut t = [0u8; 12];
        t.copy_from_slice(&txn);
        client.send(&message(
            0x0101,
            &txn,
            &[(ATTR_XOR_MAPPED_ADDRESS, encode_xor_address(from, &t))],
        ));
        return;
    }
    if ty == SEND_INDICATION {
        let Some(alloc) = lock(state).allocations.get(&from).cloned() else {
            return;
        };
        let peer = attr_of(msg, ATTR_XOR_PEER_ADDRESS).and_then(|v| decode_xor_address(&v, &txn));
        let data = attr_of(msg, ATTR_DATA);
        let a = lock(&alloc);
        if let (Some(peer), Some(data)) = (peer, data)
            && a.permitted.contains(&peer.ip())
        {
            lock(state).counts.to_peers += 1;
            let _ = a.relayed.send_to(&data, peer);
        }
        return;
    }
    // 300 Try Alternate, with the relay to use (a plain address), and a
    // realm and nonce as Teams' default relay gives them.
    let redirect = |alt: SocketAddr| {
        let mut v = vec![0, 1];
        v.extend_from_slice(&alt.port().to_be_bytes());
        if let IpAddr::V4(ip) = alt.ip() {
            v.extend_from_slice(&ip.octets());
        }
        error(
            ty,
            &txn,
            300,
            "Try Alternate",
            &[
                (ATTR_ALTERNATE_SERVER, v),
                (ATTR_REALM, REALM.as_bytes().to_vec()),
                (ATTR_NONCE, b"nonce-alt".to_vec()),
            ],
        )
    };
    let signed = attr_of(msg, ATTR_USERNAME).is_some();
    if !signed {
        let reply = match (ty, options.redirect) {
            (ALLOCATE_REQUEST, Some(alt)) => redirect(alt),
            _ => error(
                ty,
                &txn,
                401,
                "Unauthorized",
                &[
                    (ATTR_REALM, REALM.as_bytes().to_vec()),
                    (ATTR_NONCE, b"nonce-1".to_vec()),
                ],
            ),
        };
        client.send(&reply);
        return;
    }
    if !ice::verify_message_integrity(msg, &key()) {
        lock(state).counts.bad_signatures += 1;
        client.send(&error(ty, &txn, 401, "Unauthorized", &[]));
        return;
    }
    let mut t = [0u8; 12];
    t.copy_from_slice(&txn);
    let reply = match ty {
        ALLOCATE_REQUEST if options.refuse => error(ty, &txn, 486, "Allocation Quota Reached", &[]),
        ALLOCATE_REQUEST if options.redirect.is_some() => {
            client.send(&redirect(options.redirect.unwrap_or(from)));
            return;
        }
        ALLOCATE_REQUEST => {
            let relayed = Arc::new(StdUdpSocket::bind("127.0.0.1:0").unwrap());
            relayed
                .set_read_timeout(Some(Duration::from_millis(100)))
                .unwrap();
            let relayed_addr = relayed.local_addr().unwrap();
            let alloc = Arc::new(Mutex::new(Alloc {
                relayed: relayed.clone(),
                permitted: HashSet::new(),
                channels: HashMap::new(),
            }));
            {
                let mut s = lock(state);
                s.allocations.insert(from, alloc.clone());
                s.counts.allocations += 1;
            }
            // Peers' datagrams to the relayed address go to the client
            // when permitted: on its channel, else in a Data indication.
            let (state, stop, client) = (state.clone(), stop.clone(), client.clone());
            std::thread::spawn(move || {
                let mut buf = vec![0u8; 65536];
                while !stop.load(Ordering::Relaxed) {
                    let Ok((n, peer)) = relayed.recv_from(&mut buf) else {
                        // Released: the thread ends with the allocation.
                        if !lock(&state)
                            .allocations
                            .values()
                            .any(|a| Arc::ptr_eq(a, &alloc))
                        {
                            return;
                        }
                        continue;
                    };
                    let out = {
                        let a = lock(&alloc);
                        if !a.permitted.contains(&peer.ip()) {
                            continue;
                        }
                        match a.channels.iter().find(|(_, p)| **p == peer) {
                            Some((number, _)) => {
                                let mut m = number.to_be_bytes().to_vec();
                                m.extend_from_slice(&(n as u16).to_be_bytes());
                                m.extend_from_slice(&buf[..n]);
                                m
                            }
                            None => {
                                let ind = [9u8; 12];
                                message(
                                    DATA_INDICATION,
                                    &ind,
                                    &[
                                        (ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer, &ind)),
                                        (ATTR_DATA, buf[..n].to_vec()),
                                    ],
                                )
                            }
                        }
                    };
                    lock(&state).counts.to_client += 1;
                    client.send(&out);
                }
            });
            message(
                ALLOCATE_RESPONSE,
                &txn,
                &[
                    (
                        ATTR_XOR_RELAYED_ADDRESS,
                        encode_xor_address(relayed_addr, &t),
                    ),
                    (ATTR_XOR_MAPPED_ADDRESS, encode_xor_address(from, &t)),
                    (
                        ATTR_LIFETIME,
                        options.lifetime.unwrap_or(600).to_be_bytes().to_vec(),
                    ),
                ],
            )
        }
        REFRESH_REQUEST => {
            let asked = attr_of(msg, ATTR_LIFETIME)
                .and_then(|v| {
                    v.get(..4)
                        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
                })
                .unwrap_or(600);
            let mut s = lock(state);
            s.counts.refreshes.push(asked);
            if asked > 0 && s.counts.refreshes.len() <= options.refuse_refreshes {
                drop(s);
                client.send(&error(ty, &txn, 500, "Server Error", &[]));
                return;
            }
            if asked == 0 {
                s.allocations.remove(&from);
            }
            message(
                REFRESH_RESPONSE,
                &txn,
                &[(ATTR_LIFETIME, asked.to_be_bytes().to_vec())],
            )
        }
        CREATE_PERMISSION_REQUEST => {
            let Some(alloc) = lock(state).allocations.get(&from).cloned() else {
                client.send(&error(ty, &txn, 437, "Allocation Mismatch", &[]));
                return;
            };
            for v in attrs_of(msg, ATTR_XOR_PEER_ADDRESS) {
                if let Some(p) = decode_xor_address(&v, &txn) {
                    lock(&alloc).permitted.insert(p.ip());
                }
            }
            lock(state).counts.permissions += 1;
            message(CREATE_PERMISSION_RESPONSE, &txn, &[])
        }
        CHANNEL_BIND_REQUEST if options.refuse_channels => {
            lock(state).counts.bindings_refused += 1;
            error(ty, &txn, 403, "Forbidden", &[])
        }
        CHANNEL_BIND_REQUEST => {
            let Some(alloc) = lock(state).allocations.get(&from).cloned() else {
                client.send(&error(ty, &txn, 437, "Allocation Mismatch", &[]));
                return;
            };
            let number =
                attr_of(msg, ATTR_CHANNEL_NUMBER).map(|v| u16::from_be_bytes([v[0], v[1]]));
            let peer =
                attr_of(msg, ATTR_XOR_PEER_ADDRESS).and_then(|v| decode_xor_address(&v, &txn));
            if let (Some(number), Some(peer)) = (number, peer) {
                let mut a = lock(&alloc);
                a.channels.insert(number, peer);
                a.permitted.insert(peer.ip());
            }
            lock(state).counts.bindings += 1;
            message(CHANNEL_BIND_RESPONSE, &txn, &[])
        }
        _ => return,
    };
    client.send(&add_message_integrity_and_fingerprint(reply, &key()));
}
