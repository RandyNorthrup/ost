// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The TURN client against a fake TURN server on a local UDP socket (each
//! answer as a test needs it), and against the loopback relay (super::
//! loopback) over UDP and TCP: redirections, refreshes, releases and data
//! both ways.

use super::*;
use std::net::UdpSocket as StdUdpSocket;
use std::sync::{Arc, Mutex};

const REALM: &str = "rtcmedia";
const NONCE: &str = "nonce-1";
const USER: &str = "relay-user";
/// The relay password, made up at run time (tests keep no fixed keys).
fn pass() -> &'static str {
    static PASS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASS.get_or_init(|| uuid::Uuid::new_v4().simple().to_string())
}

fn relayed() -> SocketAddr {
    "203.0.113.5:50000".parse().unwrap()
}

fn peer() -> SocketAddr {
    "198.51.100.7:40000".parse().unwrap()
}

/// A STUN message from parts: the header with the right length, then the
/// attributes.
fn message(msg_type: u16, txn: &[u8], attrs: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let mut t = [0u8; 12];
    t.copy_from_slice(&txn[..12]);
    let mut buf = build_stun_header(msg_type, &t);
    for (ty, v) in attrs {
        append_attr(&mut buf, *ty, v);
    }
    let len = (buf.len() - STUN_HEADER_SIZE) as u16;
    buf[2..4].copy_from_slice(&len.to_be_bytes());
    buf
}

fn error_code(code: u16, reason: &str) -> Vec<u8> {
    let mut v = vec![0, 0, (code / 100) as u8, (code % 100) as u8];
    v.extend_from_slice(reason.as_bytes());
    v
}

fn attrs_of(data: &[u8]) -> Vec<(u16, Vec<u8>)> {
    let len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let mut out = Vec::new();
    iter_attrs(data, STUN_HEADER_SIZE + len, |t, v| {
        out.push((t, v.to_vec()))
    });
    out
}

fn attr(data: &[u8], ty: u16) -> Option<Vec<u8>> {
    attrs_of(data)
        .into_iter()
        .find(|(t, _)| *t == ty)
        .map(|(_, v)| v)
}

/// Checks a request's MESSAGE-INTEGRITY with the long-term key and its
/// FINGERPRINT, as a TURN server does.
fn signed_correctly(data: &[u8]) -> bool {
    let key = compute_long_term_key(USER, REALM, pass());
    let mut pos = STUN_HEADER_SIZE;
    let mut mi_at = None;
    while pos + 4 <= data.len() {
        let t = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let l = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        if t == ATTR_MESSAGE_INTEGRITY {
            mi_at = Some(pos);
            break;
        }
        pos += 4 + ((l + 3) & !3);
    }
    let Some(mi_at) = mi_at else { return false };
    let mut signed = data[..mi_at].to_vec();
    let len = (mi_at - STUN_HEADER_SIZE + 24) as u16;
    signed[2..4].copy_from_slice(&len.to_be_bytes());
    let mut mac = HmacSha1::new_from_slice(&key).unwrap();
    mac.update(&signed);
    let want = mac.finalize().into_bytes();
    if data[mi_at + 4..mi_at + 24] != want[..20] {
        return false;
    }
    // FINGERPRINT: the CRC of everything before it.
    let n = data.len();
    let fp = u32::from_be_bytes([data[n - 4], data[n - 3], data[n - 2], data[n - 1]]);
    u16::from_be_bytes([data[n - 8], data[n - 7]]) == ATTR_FINGERPRINT
        && fp == crc32(&data[..n - 8]) ^ FINGERPRINT_XOR
}

/// How the fake server answers.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// 401 with realm and nonce, then the allocation.
    Normal,
    /// Allocates without asking for credentials.
    NoAuth,
    /// Refuses the first request outright (403).
    Forbidden,
    /// 401 without a realm.
    NoRealm,
    /// 401, then 438 Stale Nonce on the signed request.
    StaleNonce,
    /// 401, then 438 with a new nonce once; the request signed with it
    /// is allocated.
    StaleOnce,
    /// Answers the allocation with a success that names no relayed address.
    NoRelay,
    /// Answers with a STUN Binding success (a type TURN doesn't expect).
    WrongType,
    /// Refuses permissions and channel bindings (403).
    RefusePermissions,
    /// Answers allocations with a Create Permission success.
    SuccessForAllocate,
}

/// Records what the fake server received.
#[derive(Default)]
struct Seen {
    requests: Vec<Vec<u8>>,
    unsigned_signed_requests: usize,
}

/// A fake TURN server on 127.0.0.1. It answers until the test ends (the
/// thread stops after a second without traffic once `stop` is set).
struct FakeTurn {
    addr: SocketAddr,
    seen: Arc<Mutex<Seen>>,
}

impl FakeTurn {
    fn start(mode: Mode) -> Self {
        let sock = StdUdpSocket::bind("127.0.0.1:0").unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let addr = sock.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Seen::default()));
        let record = seen.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            while let Ok((n, from)) = sock.recv_from(&mut buf) {
                let data = buf[..n].to_vec();
                let ty = u16::from_be_bytes([data[0], data[1]]);
                let txn = data[8..20].to_vec();
                let has_user = attr(&data, ATTR_USERNAME).is_some();
                {
                    let mut s = record.lock().unwrap();
                    if has_user && !signed_correctly(&data) {
                        s.unsigned_signed_requests += 1;
                    }
                    s.requests.push(data.clone());
                }
                let reply = match (ty, mode) {
                    (ALLOCATE_REQUEST, Mode::Forbidden) => Some(message(
                        ALLOCATE_ERROR_RESPONSE,
                        &txn,
                        &[(ATTR_ERROR_CODE, error_code(403, "Forbidden"))],
                    )),
                    (ALLOCATE_REQUEST, Mode::WrongType) => Some(message(0x0101, &txn, &[])),
                    (ALLOCATE_REQUEST, Mode::SuccessForAllocate) => {
                        Some(message(CREATE_PERMISSION_RESPONSE, &txn, &[]))
                    }
                    (ALLOCATE_REQUEST, Mode::NoRealm) if !has_user => Some(message(
                        ALLOCATE_ERROR_RESPONSE,
                        &txn,
                        &[
                            (ATTR_ERROR_CODE, error_code(401, "Unauthorized")),
                            (ATTR_NONCE, NONCE.as_bytes().to_vec()),
                        ],
                    )),
                    (ALLOCATE_REQUEST, m) if !has_user && m != Mode::NoAuth => {
                        // A stray datagram first: a short one, one without
                        // the cookie and one for another transaction; the
                        // client must skip them all.
                        let _ = sock.send_to(&[1, 2, 3], from);
                        let mut no_cookie = message(0x0113, &txn, &[]);
                        no_cookie[4] = 0;
                        let _ = sock.send_to(&no_cookie, from);
                        let _ = sock.send_to(&message(0x0113, &[9u8; 12], &[]), from);
                        Some(message(
                            ALLOCATE_ERROR_RESPONSE,
                            &txn,
                            &[
                                (ATTR_ERROR_CODE, error_code(401, "Unauthorized")),
                                (ATTR_REALM, REALM.as_bytes().to_vec()),
                                (ATTR_NONCE, NONCE.as_bytes().to_vec()),
                            ],
                        ))
                    }
                    (ALLOCATE_REQUEST, Mode::StaleNonce) => Some(message(
                        ALLOCATE_ERROR_RESPONSE,
                        &txn,
                        &[(ATTR_ERROR_CODE, error_code(438, "Stale Nonce"))],
                    )),
                    (ALLOCATE_REQUEST, Mode::StaleOnce)
                        if attr(&data, ATTR_NONCE).as_deref() == Some(NONCE.as_bytes()) =>
                    {
                        Some(message(
                            ALLOCATE_ERROR_RESPONSE,
                            &txn,
                            &[
                                (ATTR_ERROR_CODE, error_code(438, "Stale Nonce")),
                                (ATTR_NONCE, b"nonce-2".to_vec()),
                            ],
                        ))
                    }
                    (ALLOCATE_REQUEST, Mode::NoRelay) => Some(message(
                        ALLOCATE_RESPONSE,
                        &txn,
                        &[(ATTR_LIFETIME, 1200u32.to_be_bytes().to_vec())],
                    )),
                    (ALLOCATE_REQUEST, _) => Some(message(
                        ALLOCATE_RESPONSE,
                        &txn,
                        &[
                            (
                                ATTR_XOR_RELAYED_ADDRESS,
                                encode_xor_address(relayed(), &txn),
                            ),
                            (ATTR_XOR_MAPPED_ADDRESS, encode_xor_address(from, &txn)),
                            (ATTR_LIFETIME, 1200u32.to_be_bytes().to_vec()),
                        ],
                    )),
                    (CREATE_PERMISSION_REQUEST | CHANNEL_BIND_REQUEST, Mode::RefusePermissions) => {
                        Some(message(
                            ty | 0x0110,
                            &txn,
                            &[(ATTR_ERROR_CODE, error_code(403, "Forbidden IP"))],
                        ))
                    }
                    (CREATE_PERMISSION_REQUEST, _) => {
                        Some(message(CREATE_PERMISSION_RESPONSE, &txn, &[]))
                    }
                    (CHANNEL_BIND_REQUEST, _) => Some(message(CHANNEL_BIND_RESPONSE, &txn, &[])),
                    (SEND_INDICATION, _) => {
                        // Echo the data back from the peer, as a Data
                        // indication and then as ChannelData.
                        let data_attr = attr(&data, ATTR_DATA).unwrap_or_default();
                        let ind_txn = [7u8; 12];
                        let ind = message(
                            DATA_INDICATION,
                            &ind_txn,
                            &[
                                (ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer(), &ind_txn)),
                                (ATTR_DATA, data_attr.clone()),
                            ],
                        );
                        let _ = sock.send_to(&ind, from);
                        let mut cd = vec![0x40, 0x01];
                        cd.extend_from_slice(&(data_attr.len() as u16).to_be_bytes());
                        cd.extend_from_slice(&data_attr);
                        let _ = sock.send_to(&cd, from);
                        // A Data indication without DATA, and a Binding
                        // request: neither is relayed data.
                        let _ = sock.send_to(
                            &message(
                                DATA_INDICATION,
                                &ind_txn,
                                &[(ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer(), &ind_txn))],
                            ),
                            from,
                        );
                        let _ = sock.send_to(&message(0x0001, &ind_txn, &[]), from);
                        None
                    }
                    _ => None,
                };
                // A success to a signed request is signed too, with the
                // long-term key, as a TURN server signs it.
                let reply = reply.map(|r| {
                    let rty = u16::from_be_bytes([r[0], r[1]]);
                    if has_user && (rty & 0x0110) == 0x0100 {
                        let key = compute_long_term_key(USER, REALM, pass());
                        add_message_integrity_and_fingerprint(r, &key)
                    } else {
                        r
                    }
                });
                if let Some(r) = reply {
                    let _ = sock.send_to(&r, from);
                }
            }
        });
        Self { addr, seen }
    }

    fn server(&self) -> TurnServer {
        TurnServer {
            host: self.addr.ip().to_string(),
            port: self.addr.port(),
            transport: TurnTransport::Udp,
        }
    }

    /// The requests received, a retransmission (an earlier one's
    /// transaction) counted once.
    fn requests(&self) -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for r in &self.seen.lock().unwrap().requests {
            if r.len() < 20 || !out.iter().any(|o| o[8..20] == r[8..20]) {
                out.push(r.clone());
            }
        }
        out
    }
}

async fn client_for(turn: &FakeTurn) -> TurnClient {
    TurnClient::new(&turn.server(), USER, pass()).await.unwrap()
}

#[tokio::test]
async fn allocates_after_the_401_then_relays_through_permissions_and_channels() {
    let turn = FakeTurn::start(Mode::Normal);
    let client = client_for(&turn).await;
    assert_eq!(client.relay_addr(), None);
    assert!(client.local_addr().unwrap().is_ipv4());

    let relay = client.allocate().await.unwrap();
    assert_eq!(relay, relayed());
    assert_eq!(client.relay_addr(), Some(relayed()));
    // Our address as the relay saw it: the relay candidate's base.
    assert_eq!(
        client.mapped_addr().map(|a| a.port()),
        Some(client.local_addr().unwrap().port())
    );
    assert_eq!(client.lifetime(), 1200);
    assert_eq!(client.transport(), TurnTransport::Udp);
    assert_eq!(lock(&client.auth).realm.as_deref(), Some(REALM));
    assert_eq!(lock(&client.auth).nonce.as_deref(), Some(NONCE));

    client.create_permission(peer()).await.unwrap();
    client.channel_bind(peer(), 0x4001).await.unwrap();

    let reqs = turn.requests();
    assert_eq!(reqs.len(), 4);
    // The first Allocate carries no credentials; the second is signed.
    assert_eq!(
        u16::from_be_bytes([reqs[0][0], reqs[0][1]]),
        ALLOCATE_REQUEST
    );
    assert!(attr(&reqs[0], ATTR_USERNAME).is_none());
    assert_eq!(attr(&reqs[0], ATTR_REQUESTED_TRANSPORT).unwrap()[0], 17);
    assert_eq!(attr(&reqs[1], ATTR_USERNAME).unwrap(), USER.as_bytes());
    assert_eq!(attr(&reqs[1], ATTR_REALM).unwrap(), REALM.as_bytes());
    assert_eq!(attr(&reqs[1], ATTR_NONCE).unwrap(), NONCE.as_bytes());
    // The permission and the binding name the peer, XORed with their own
    // transaction.
    assert_eq!(
        u16::from_be_bytes([reqs[2][0], reqs[2][1]]),
        CREATE_PERMISSION_REQUEST
    );
    let xpa = attr(&reqs[2], ATTR_XOR_PEER_ADDRESS).unwrap();
    assert_eq!(decode_xor_address(&xpa, &reqs[2][8..20]), Some(peer()));
    assert_eq!(
        u16::from_be_bytes([reqs[3][0], reqs[3][1]]),
        CHANNEL_BIND_REQUEST
    );
    assert_eq!(
        attr(&reqs[3], ATTR_CHANNEL_NUMBER).unwrap(),
        vec![0x40, 0x01, 0, 0]
    );
    // Every signed request had a valid MESSAGE-INTEGRITY and FINGERPRINT.
    assert_eq!(turn.seen.lock().unwrap().unsigned_signed_requests, 0);

    // A Send indication goes out unsigned with the data; the echo comes
    // back as a Data indication, then as ChannelData on the channel bound
    // to the peer.
    client.send_indication(peer(), b"rtp!").await.unwrap();
    let wait = Duration::from_secs(5);
    let got = client.recv_data(wait).await.unwrap();
    assert_eq!(got, Some((peer(), b"rtp!".to_vec())));
    let got = client.recv_data(wait).await.unwrap();
    assert_eq!(got, Some((peer(), b"rtp!".to_vec())));
    // Neither a Data indication without DATA nor a Binding request is
    // data: nothing more comes.
    assert_eq!(
        client.recv_data(Duration::from_millis(200)).await.unwrap(),
        None
    );
    let send = turn.requests().pop().unwrap();
    assert_eq!(u16::from_be_bytes([send[0], send[1]]), SEND_INDICATION);
    assert_eq!(attr(&send, ATTR_DATA).unwrap(), b"rtp!");
    assert!(attr(&send, ATTR_MESSAGE_INTEGRITY).is_none());
}

#[tokio::test]
async fn channel_numbers_outside_the_turn_range_are_refused_before_sending() {
    let turn = FakeTurn::start(Mode::Normal);
    let client = client_for(&turn).await;
    for bad in [0x3FFF, 0x7FFF, 0] {
        let err = client.channel_bind(peer(), bad).await.unwrap_err();
        assert!(format!("{err}").contains("0x4000"), "{err}");
    }
    assert!(turn.requests().is_empty());
}

#[tokio::test]
async fn permissions_need_an_allocation_first() {
    let turn = FakeTurn::start(Mode::Normal);
    let client = client_for(&turn).await;
    let err = client.create_permission(peer()).await.unwrap_err();
    assert!(format!("{err}").contains("No realm"), "{err}");
    let err = client.channel_bind(peer(), 0x4000).await.unwrap_err();
    assert!(format!("{err}").contains("No realm"), "{err}");
}

#[tokio::test]
async fn refused_permissions_and_bindings_are_errors_with_the_servers_code() {
    let turn = FakeTurn::start(Mode::RefusePermissions);
    let client = client_for(&turn).await;
    client.allocate().await.unwrap();
    let err = client.create_permission(peer()).await.unwrap_err();
    assert_eq!(
        format!("{err}"),
        "TURN CreatePermission failed: 403 Forbidden IP"
    );
    let err = client.channel_bind(peer(), 0x4000).await.unwrap_err();
    assert_eq!(
        format!("{err}"),
        "TURN ChannelBind failed: 403 Forbidden IP"
    );
}

/// An allocation granted without asking for credentials can't be told
/// from one forged on the path: it isn't used.
#[tokio::test]
async fn a_server_without_authentication_is_not_used() {
    let turn = FakeTurn::start(Mode::NoAuth);
    let client = client_for(&turn).await;
    let err = format!("{:#}", client.allocate().await.unwrap_err());
    assert!(err.contains("without authentication"), "{err}");
    assert_eq!(client.relay_addr(), None);
    assert_eq!(turn.requests().len(), 1);
}

#[tokio::test]
async fn allocation_errors_say_what_the_server_said() {
    let cases = [
        (Mode::Forbidden, "TURN allocate rejected: 403 Forbidden"),
        (Mode::NoRealm, "No realm from TURN server"),
        (Mode::StaleNonce, "TURN allocate failed: 438 Stale Nonce"),
        (
            Mode::NoRelay,
            "Allocate response missing XOR-RELAYED-ADDRESS",
        ),
        (Mode::WrongType, "Unknown TURN response type: 0x0101"),
        (
            Mode::SuccessForAllocate,
            "Unexpected TURN response to initial allocate",
        ),
    ];
    for (mode, want) in cases {
        let turn = FakeTurn::start(mode);
        let client = client_for(&turn).await;
        let err = format!("{:#}", client.allocate().await.unwrap_err());
        assert!(err.contains(want), "{err} lacks {want}");
        assert_eq!(client.relay_addr(), None);
    }
}

#[tokio::test(start_paused = true)]
async fn a_silent_server_times_out() {
    // A bound socket that never answers.
    let silent = StdUdpSocket::bind("127.0.0.1:0").unwrap();
    let server = TurnServer {
        host: "127.0.0.1".into(),
        port: silent.local_addr().unwrap().port(),
        transport: TurnTransport::Udp,
    };
    let client = TurnClient::new(&server, USER, pass()).await.unwrap();
    let err = format!("{:#}", client.allocate().await.unwrap_err());
    assert!(
        err.contains("no response") && err.contains("timeout"),
        "{err}"
    );
}

#[test]
fn xor_addresses_round_trip_for_ipv6_and_reject_short_or_unknown_values() {
    let txn = [0x5Au8; 12];
    let v6: SocketAddr = "[2001:db8::42]:3479".parse().unwrap();
    let enc = encode_xor_address(v6, &txn);
    assert_eq!(enc.len(), 20);
    assert_eq!(enc[1], 0x02);
    assert_eq!(decode_xor_address(&enc, &txn), Some(v6));
    // The IPv6 address is XORed with the transaction: another one reads
    // another address.
    assert_ne!(decode_xor_address(&enc, &[0u8; 12]), Some(v6));
    assert_eq!(decode_xor_address(&enc[..3], &txn), None);
    assert_eq!(decode_xor_address(&enc[..10], &txn), None);
    let mut unknown = enc.clone();
    unknown[1] = 0x03;
    assert_eq!(decode_xor_address(&unknown, &txn), None);
    let v4 = encode_xor_address("10.0.0.1:1".parse().unwrap(), &txn);
    assert_eq!(decode_xor_address(&v4[..6], &txn), None);
}

#[test]
fn responses_parse_by_type_and_attributes_stop_at_the_declared_length() {
    let txn = [3u8; 12];
    // An error of another method (0x0118: CreatePermission error) with a
    // code but no reason.
    let err = message(0x0118, &txn, &[(ATTR_ERROR_CODE, error_code(508, ""))]);
    match parse_turn_response(&err, 0x0118).unwrap() {
        TurnResponse::Error {
            code,
            reason,
            realm,
            nonce,
            alternate,
        } => {
            assert_eq!(code, 508);
            assert_eq!(reason, "");
            assert_eq!((realm, nonce, alternate), (None, None, None));
        }
        _ => panic!("not an error"),
    }
    // A short ERROR-CODE value is ignored (code 0).
    let short = message(
        ALLOCATE_ERROR_RESPONSE,
        &txn,
        &[(ATTR_ERROR_CODE, vec![0, 0])],
    );
    assert!(matches!(
        parse_turn_response(&short, ALLOCATE_ERROR_RESPONSE).unwrap(),
        TurnResponse::Error { code: 0, .. }
    ));
    // An allocation whose LIFETIME is short keeps the default 600 s.
    let ok = message(
        ALLOCATE_RESPONSE,
        &txn,
        &[
            (
                ATTR_XOR_RELAYED_ADDRESS,
                encode_xor_address(relayed(), &txn),
            ),
            (ATTR_LIFETIME, vec![0, 1]),
        ],
    );
    match parse_turn_response(&ok, ALLOCATE_RESPONSE).unwrap() {
        TurnResponse::AllocateSuccess {
            relay_addr,
            mapped_addr,
            lifetime,
        } => {
            assert_eq!(relay_addr, relayed());
            assert_eq!(mapped_addr, None);
            assert_eq!(lifetime, 600);
        }
        _ => panic!("not an allocation"),
    }
    assert!(matches!(
        parse_turn_response(
            &message(CHANNEL_BIND_RESPONSE, &txn, &[]),
            CHANNEL_BIND_RESPONSE
        )
        .unwrap(),
        TurnResponse::Success
    ));
    // An attribute running past the message's length is not read.
    let mut cut = message(
        DATA_INDICATION,
        &txn,
        &[
            (ATTR_XOR_PEER_ADDRESS, encode_xor_address(peer(), &txn)),
            (ATTR_DATA, b"abcdefgh".to_vec()),
        ],
    );
    let len = u16::from_be_bytes([cut[2], cut[3]]) - 4;
    cut[2..4].copy_from_slice(&len.to_be_bytes());
    assert_eq!(data_indication(&cut), None);
    cut[2..4].copy_from_slice(&(len + 4).to_be_bytes());
    let (from, range) = data_indication(&cut).unwrap();
    assert_eq!((from, &cut[range]), (peer(), &b"abcdefgh"[..]));
    // A Refresh's answer carries the lifetime granted (0 without one).
    match parse_turn_response(
        &message(
            REFRESH_RESPONSE,
            &txn,
            &[(ATTR_LIFETIME, 300u32.to_be_bytes().to_vec())],
        ),
        REFRESH_RESPONSE,
    )
    .unwrap()
    {
        TurnResponse::Refreshed { lifetime } => assert_eq!(lifetime, 300),
        _ => panic!("not a refresh"),
    }
    assert!(matches!(
        parse_turn_response(&message(REFRESH_RESPONSE, &txn, &[]), REFRESH_RESPONSE).unwrap(),
        TurnResponse::Refreshed { lifetime: 0 }
    ));
    // Send indications are TURN data too; a wrong cookie isn't.
    let mut send = message(SEND_INDICATION, &txn, &[]);
    assert!(is_turn_data_message(&send));
    send[7] ^= 1;
    assert!(!is_turn_data_message(&send));
    assert!(!is_channel_data(&[0x40, 0]));
}

#[test]
fn the_crc_is_the_standard_crc32() {
    // The CRC-32 check value (ITU-T V.42 / ISO 3309).
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

#[tokio::test]
async fn a_stale_nonce_is_replaced_once_with_the_one_the_relay_gives() {
    let turn = FakeTurn::start(Mode::StaleOnce);
    let client = client_for(&turn).await;
    assert_eq!(client.allocate().await.unwrap(), relayed());
    assert_eq!(lock(&client.auth).nonce.as_deref(), Some("nonce-2"));
    let reqs = turn.requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(attr(&reqs[2], ATTR_NONCE).unwrap(), b"nonce-2");
    assert_eq!(turn.seen.lock().unwrap().unsigned_signed_requests, 0);
}

use super::loopback::{self, LoopbackTurn};

/// A peer on its own socket, reading what the relay passes on. (Async:
/// a blocking read would stop the test's runtime, and with it the TCP
/// client's writer task.)
async fn peer_socket() -> UdpSocket {
    UdpSocket::bind("127.0.0.1:0").await.unwrap()
}

async fn read_from(s: &UdpSocket, what: &str, relay: &LoopbackTurn) -> (Vec<u8>, SocketAddr) {
    let mut buf = [0u8; 2048];
    let got = tokio::time::timeout(Duration::from_secs(5), s.recv_from(&mut buf)).await;
    let Ok(Ok((n, from))) = got else {
        panic!("{what}: not passed on: {:?}", relay.counts());
    };
    (buf[..n].to_vec(), from)
}

/// Data goes both ways through the relay over UDP, TCP and TLS (Teams'
/// three relay transports): in Send and Data indications, then on a
/// channel; refused to and from a peer without a permission.
#[tokio::test]
async fn data_is_relayed_both_ways_over_udp_tcp_and_tls() {
    let relay = LoopbackTurn::start();
    for server in [relay.udp(), relay.tcp(), relay.tls()] {
        let client = allocate_at(&server, loopback::USER, loopback::pass())
            .await
            .unwrap();
        assert_eq!(client.transport(), server.transport);
        let relayed = client.relay_addr().unwrap();
        let peer = peer_socket().await;
        let peer_addr = peer.local_addr().unwrap();

        // Without a permission the peer's datagram stays at the relay.
        peer.send_to(b"early", relayed).await.unwrap();
        assert_eq!(
            client.recv_data(Duration::from_millis(200)).await.unwrap(),
            None
        );

        client.create_permission(peer_addr).await.unwrap();
        client.send_to(b"to-peer", peer_addr).await.unwrap();
        let what = format!("{:?}", server.transport);
        let (got, from) = read_from(&peer, &format!("{what} send indication"), &relay).await;
        assert_eq!((got.as_slice(), from), (&b"to-peer"[..], relayed));
        peer.send_to(b"to-client", relayed).await.unwrap();
        let got = client.recv_data(Duration::from_secs(5)).await.unwrap();
        assert_eq!(got, Some((peer_addr, b"to-client".to_vec())));

        // On a channel (odd lengths: TCP pads ChannelData to four bytes).
        let n = client.bind(peer_addr).await.unwrap();
        assert_eq!(n, 0x4000);
        assert_eq!(client.bind(peer_addr).await.unwrap(), n);
        client.try_send_to(b"chan", peer_addr).unwrap();
        client.send_to(b"chan-odd!", peer_addr).await.unwrap();
        assert_eq!(
            read_from(&peer, &format!("{what} chan"), &relay).await.0,
            b"chan"
        );
        assert_eq!(
            read_from(&peer, &format!("{what} chan-odd"), &relay)
                .await
                .0,
            b"chan-odd!"
        );
        peer.send_to(b"back-odd!", relayed).await.unwrap();
        let got = client.recv_data(Duration::from_secs(5)).await.unwrap();
        assert_eq!(got, Some((peer_addr, b"back-odd!".to_vec())));
    }
    let counts = relay.counts();
    assert_eq!(counts.allocations, 3);
    assert_eq!(counts.bad_signatures, 0);
    assert_eq!(counts.to_peers, 9);
    assert_eq!(counts.to_client, 6);
}

/// Teams' default relay answers a UDP Allocate with 300 Try Alternate:
/// the allocation is made at the relay it names, with the realm and
/// nonce it gave.
#[tokio::test]
async fn an_allocation_follows_try_alternate() {
    let target = LoopbackTurn::start();
    let front = LoopbackTurn::with(loopback::Options {
        redirect: Some(target.addr),
        ..Default::default()
    });
    let client = allocate_at(&front.udp(), loopback::USER, loopback::pass())
        .await
        .unwrap();
    assert_eq!(client.server_addr(), target.addr);
    assert!(client.relay_addr().is_some());
    assert_eq!(
        (front.counts().allocations, target.counts().allocations),
        (0, 1)
    );
    // Signed at once with the realm and nonce the redirect gave.
    assert_eq!(target.counts().bad_signatures, 0);
    drop(client);

    // Over TCP and TLS too: the alternate is reached on the same
    // transport (TLS checked against the relay's name, as first asked).
    for transport in [TurnTransport::Tcp, TurnTransport::Tls] {
        let to = match transport {
            TurnTransport::Tls => target.tls_addr,
            _ => target.tcp_addr,
        };
        let front = LoopbackTurn::with(loopback::Options {
            redirect: Some(to),
            ..Default::default()
        });
        let s = match transport {
            TurnTransport::Tls => front.tls(),
            _ => front.tcp(),
        };
        let client = allocate_at(&s, loopback::USER, loopback::pass())
            .await
            .unwrap();
        assert_eq!(client.server_addr(), to);
        assert_eq!(client.transport(), s.transport);
        assert!(client.relay_addr().is_some());
        assert_eq!(front.counts().allocations, 0);
    }
    assert_eq!(target.counts().allocations, 3);

    // Two redirections are followed; a third isn't.
    let chain = |to: SocketAddr| {
        LoopbackTurn::with(loopback::Options {
            redirect: Some(to),
            ..Default::default()
        })
    };
    let (f3, f3b) = (chain(target.addr), chain(target.addr));
    let f2 = chain(f3.addr);
    let f1 = chain(f2.addr);
    let two = chain(f3b.addr);
    assert!(
        allocate_at(&two.udp(), loopback::USER, loopback::pass())
            .await
            .is_ok()
    );
    let err = allocate_at(&f1.udp(), loopback::USER, loopback::pass())
        .await
        .err()
        .unwrap();
    assert!(
        format!("{err:#}").contains("too many redirections"),
        "{err:#}"
    );
}

/// The allocation, its permissions and channels are refreshed while the
/// client lives, and released when it goes.
#[tokio::test]
async fn allocations_are_kept_alive_then_released() {
    let relay = LoopbackTurn::with(loopback::Options {
        lifetime: Some(2),
        ..Default::default()
    });
    let client = Arc::new(
        allocate_at(&relay.udp(), loopback::USER, loopback::pass())
            .await
            .unwrap(),
    );
    let peer = peer_socket().await;
    client
        .create_permission(peer.local_addr().unwrap())
        .await
        .unwrap();
    client.bind(peer.local_addr().unwrap()).await.unwrap();
    let keep = AbortOnDrop::spawn(client.clone().keep_alive(Duration::from_millis(300)));
    // Half way through two seconds: a refresh asking for two more.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while relay.counts().refreshes.is_empty() || relay.counts().permissions < 3 {
        assert!(std::time::Instant::now() < deadline, "{:?}", relay.counts());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(relay.counts().refreshes[0], 2);
    assert!(relay.counts().bindings >= 2);
    keep.abort();
    let _ = keep.await;
    assert_eq!(relay.allocations(), 1);
    drop(Arc::try_unwrap(client).ok().unwrap());
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while relay.allocations() > 0 {
        assert!(std::time::Instant::now() < deadline, "not released");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(relay.counts().refreshes.last(), Some(&0));
}

/// An allocated TURN client over an in-memory duplex stream (runs on the
/// test's Tokio runtime, so a paused clock steps straight through its
/// refresh schedule with no OS-thread races). Each Refresh request sends
/// `(when, lifetime_asked)` on the returned receiver; the first
/// `refuse_refreshes` positive ones are refused with 500.
async fn paused_turn_client(
    lifetime: u32,
    refuse_refreshes: usize,
) -> (
    Arc<TurnClient>,
    mpsc::UnboundedReceiver<(tokio::time::Instant, u32)>,
    AbortOnDrop<()>,
) {
    let (client_io, mut server_io) = tokio::io::duplex(65536);
    let (tx, rx) = mpsc::unbounded_channel();
    let server = AbortOnDrop::spawn(async move {
        let key = compute_long_term_key(USER, REALM, pass());
        let mut seen_refreshes = 0usize;
        let mut head = [0u8; 4];
        while server_io.read_exact(&mut head).await.is_ok() {
            let len = usize::from(u16::from_be_bytes([head[2], head[3]]));
            let mut msg = vec![0u8; STUN_HEADER_SIZE + len];
            msg[..4].copy_from_slice(&head);
            if server_io.read_exact(&mut msg[4..]).await.is_err() {
                break;
            }
            let ty = u16::from_be_bytes([msg[0], msg[1]]);
            let mut txn = [0u8; 12];
            txn.copy_from_slice(&msg[8..20]);
            let reply = if attr(&msg, ATTR_USERNAME).is_none() {
                message(
                    ty | 0x0110,
                    &txn,
                    &[
                        (ATTR_ERROR_CODE, error_code(401, "Unauthorized")),
                        (ATTR_REALM, REALM.as_bytes().to_vec()),
                        (ATTR_NONCE, NONCE.as_bytes().to_vec()),
                    ],
                )
            } else {
                assert!(signed_correctly(&msg), "unsigned TURN request {ty:#06x}");
                match ty {
                    ALLOCATE_REQUEST => add_message_integrity_and_fingerprint(
                        message(
                            ALLOCATE_RESPONSE,
                            &txn,
                            &[
                                (
                                    ATTR_XOR_RELAYED_ADDRESS,
                                    encode_xor_address(relayed(), &txn),
                                ),
                                (ATTR_XOR_MAPPED_ADDRESS, encode_xor_address(peer(), &txn)),
                                (ATTR_LIFETIME, lifetime.to_be_bytes().to_vec()),
                            ],
                        ),
                        &key,
                    ),
                    REFRESH_REQUEST => {
                        let asked = attr(&msg, ATTR_LIFETIME)
                            .and_then(|v| {
                                v.get(..4)
                                    .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
                            })
                            .unwrap_or(600);
                        seen_refreshes += 1;
                        let _ = tx.send((tokio::time::Instant::now(), asked));
                        if asked > 0 && seen_refreshes <= refuse_refreshes {
                            message(
                                ty | 0x0110,
                                &txn,
                                &[(ATTR_ERROR_CODE, error_code(500, "Server Error"))],
                            )
                        } else {
                            add_message_integrity_and_fingerprint(
                                message(
                                    REFRESH_RESPONSE,
                                    &txn,
                                    &[(ATTR_LIFETIME, asked.to_be_bytes().to_vec())],
                                ),
                                &key,
                            )
                        }
                    }
                    _ => continue,
                }
            };
            if server_io.write_all(&reply).await.is_err() {
                break;
            }
        }
    });
    let client = Arc::new(TurnClient::over_stream(client_io, USER, pass()));
    client.allocate().await.unwrap();
    (client, rx, server)
}

/// A refresh the relay refuses renewed nothing: it is tried again within
/// the allocation's remaining lifetime, not a whole lifetime later.
#[tokio::test(start_paused = true)]
async fn a_refused_refresh_is_tried_again_before_the_allocation_ends() {
    let (client, mut refreshes, _server) = paused_turn_client(4, 1).await;
    let granted = tokio::time::Instant::now();
    let _keep = AbortOnDrop::spawn(client.clone().keep_alive(Duration::from_secs(60)));
    // Refused at 2 s, asked again a second later (half the 2 s left), then
    // back to the normal 2 s schedule once granted.
    let (t1, l1) = refreshes.recv().await.unwrap();
    assert_eq!(l1, 4);
    assert_eq!(t1.duration_since(granted), Duration::from_secs(2));
    let (t2, l2) = refreshes.recv().await.unwrap();
    assert_eq!(l2, 4);
    let retry_at = t2.duration_since(granted);
    assert!(
        retry_at < Duration::from_secs(4),
        "retry happened after allocation ended: {retry_at:?}"
    );
    assert_eq!(retry_at, Duration::from_secs(3));
    let (t3, l3) = refreshes.recv().await.unwrap();
    assert_eq!(l3, 4);
    assert_eq!(t3.duration_since(granted), Duration::from_secs(5));
    assert_eq!(client.lifetime(), 4);
}

/// The allocation is refreshed on time from when it was granted, though
/// the call starts keeping it alive later (after ringing).
#[tokio::test(start_paused = true)]
async fn refreshes_count_from_the_grant_not_from_the_call() {
    let (client, mut refreshes, _server) = paused_turn_client(4, 0).await;
    let granted = tokio::time::Instant::now();
    // The call rings for 1.5 s before its media starts.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let _keep = AbortOnDrop::spawn(client.clone().keep_alive(Duration::from_secs(60)));
    // Refreshed half way through the four seconds granted (2 s after the
    // grant), not 2 s after the keep-alive started.
    let (t1, l1) = refreshes.recv().await.unwrap();
    assert_eq!(l1, 4);
    let at = t1.duration_since(granted);
    assert_eq!(at, Duration::from_secs(2), "{at:?}");
}

/// A peer naming many addresses gets permissions for the first
/// MAX_PERMISSIONS distinct ones only, each asked once.
#[tokio::test]
async fn permissions_are_capped_and_asked_once_per_address() {
    let relay = LoopbackTurn::start();
    let client = allocate_at(&relay.udp(), loopback::USER, loopback::pass())
        .await
        .unwrap();
    let many: Vec<SocketAddr> = (0..200u16)
        .flat_map(|n| {
            let ip = std::net::Ipv4Addr::new(127, 0, (n / 250) as u8, (n % 250 + 1) as u8);
            // Each address twice, on two ports.
            [SocketAddr::from((ip, 4000)), SocketAddr::from((ip, 4001))]
        })
        .collect();
    assert_eq!(client.create_permissions(&many).await, MAX_PERMISSIONS);
    assert_eq!(relay.counts().permissions, MAX_PERMISSIONS);
    assert!(client.permits("127.0.0.1".parse().unwrap()));
    assert!(!client.permits("127.0.0.200".parse().unwrap()));
}

#[tokio::test]
async fn a_refusing_or_unreachable_relay_gives_no_allocation() {
    let refusing = LoopbackTurn::with(loopback::Options {
        refuse: true,
        ..Default::default()
    });
    let err = allocate_at(&refusing.udp(), loopback::USER, loopback::pass())
        .await
        .err()
        .unwrap();
    assert!(format!("{err:#}").contains("486"), "{err:#}");
    // TCP with nothing listening: the connection fails.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let server = TurnServer {
        host: "127.0.0.1".into(),
        port,
        transport: TurnTransport::Tcp,
    };
    let err = allocate_at(&server, loopback::USER, loopback::pass())
        .await
        .err()
        .unwrap();
    assert!(format!("{err:#}").contains("TURN connection"), "{err:#}");
}
