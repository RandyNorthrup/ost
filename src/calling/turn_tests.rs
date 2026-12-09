// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The TURN client against a fake TURN server on a local UDP socket, and
//! FlightProxy's relay token answers through the local HTTPS server.

use super::*;
use crate::test_support::{MockServer, Reply};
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

    fn requests(&self) -> Vec<Vec<u8>> {
        self.seen.lock().unwrap().requests.clone()
    }
}

async fn client_for(turn: &FakeTurn) -> TurnClient {
    TurnClient::new(&turn.server(), USER, pass()).await.unwrap()
}

#[tokio::test]
async fn allocates_after_the_401_then_relays_through_permissions_and_channels() {
    let turn = FakeTurn::start(Mode::Normal);
    let mut client = client_for(&turn).await;
    assert_eq!(client.relay_addr(), None);
    assert!(client.local_addr().unwrap().is_ipv4());

    let relay = client.allocate().await.unwrap();
    assert_eq!(relay, relayed());
    assert_eq!(client.relay_addr(), Some(relayed()));
    assert_eq!(client.lifetime, 1200);
    assert_eq!(client.realm.as_deref(), Some(REALM));
    assert_eq!(client.nonce.as_deref(), Some(NONCE));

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
    // back as a Data indication, then as ChannelData.
    client.send_indication(peer(), b"rtp!").await.unwrap();
    let wait = Duration::from_secs(5);
    let got = client.recv_data(wait).await.unwrap();
    assert_eq!(got, Some((peer(), b"rtp!".to_vec())));
    let got = client.recv_data(wait).await.unwrap();
    assert_eq!(got, Some((turn.addr, b"rtp!".to_vec())));
    // Neither a Data indication without DATA nor a Binding request is data.
    assert_eq!(client.recv_data(wait).await.unwrap(), None);
    assert_eq!(client.recv_data(wait).await.unwrap(), None);
    // Nothing more: the wait ends empty.
    assert_eq!(
        client.recv_data(Duration::from_millis(50)).await.unwrap(),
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
    let mut client = client_for(&turn).await;
    for bad in [0x3FFF, 0x7FFF, 0] {
        let err = client.channel_bind(peer(), bad).await.unwrap_err();
        assert!(format!("{err}").contains("0x4000"), "{err}");
    }
    assert!(turn.requests().is_empty());
}

#[tokio::test]
async fn permissions_need_an_allocation_first() {
    let turn = FakeTurn::start(Mode::Normal);
    let mut client = client_for(&turn).await;
    let err = client.create_permission(peer()).await.unwrap_err();
    assert!(format!("{err}").contains("No realm"), "{err}");
    let err = client.channel_bind(peer(), 0x4000).await.unwrap_err();
    assert!(format!("{err}").contains("No realm"), "{err}");
}

#[tokio::test]
async fn refused_permissions_and_bindings_are_errors_with_the_servers_code() {
    let turn = FakeTurn::start(Mode::RefusePermissions);
    let mut client = client_for(&turn).await;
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
    let mut client = client_for(&turn).await;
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
        let mut client = client_for(&turn).await;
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
    let mut client = TurnClient::new(&server, USER, pass()).await.unwrap();
    let err = format!("{:#}", client.allocate().await.unwrap_err());
    assert!(
        err.contains("no response") && err.contains("timeout"),
        "{err}"
    );
}

#[tokio::test]
async fn relay_candidates_come_from_the_first_udp_server() {
    let turn = FakeTurn::start(Mode::Normal);
    let mut config = RelayConfig {
        servers: vec![
            TurnServer {
                host: "relay.example.test".into(),
                port: 443,
                transport: TurnTransport::Tcp,
            },
            turn.server(),
        ],
        username: USER.into(),
        credential: pass().into(),
        ttl: 3600,
    };
    let (cand, client) = gather_relay_candidate(&config).await.unwrap();
    assert_eq!(cand.candidate_type, CandidateType::Relay);
    assert_eq!(cand.address, "203.0.113.5");
    assert_eq!(cand.port, 50000);
    assert_eq!(cand.priority, compute_relay_priority(1, 1));
    assert_eq!(cand.priority, (1 << 8) | 255);
    assert_eq!(cand.rport, Some(client.local_addr().unwrap().port()));
    assert_eq!(cand.raddr.as_deref(), Some("0.0.0.0"));

    // No UDP server: no candidate.
    config.servers.remove(1);
    assert!(gather_relay_candidate(&config).await.is_none());

    // A server that refuses: no candidate.
    let refusing = FakeTurn::start(Mode::Forbidden);
    config.servers = vec![refusing.server()];
    assert!(gather_relay_candidate(&config).await.is_none());

    // A server that can't be resolved: no candidate.
    config.servers = vec![TurnServer {
        host: "no-such-host.invalid".into(),
        port: 3478,
        transport: TurnTransport::Udp,
    }];
    assert!(gather_relay_candidate(&config).await.is_none());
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
        } => {
            assert_eq!(code, 508);
            assert_eq!(reason, "");
            assert_eq!((realm, nonce), (None, None));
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
    assert_eq!(parse_data_indication(&cut, &txn).unwrap(), None);
    cut[2..4].copy_from_slice(&(len + 4).to_be_bytes());
    assert_eq!(
        parse_data_indication(&cut, &txn).unwrap(),
        Some((peer(), b"abcdefgh".to_vec()))
    );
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

#[test]
fn turn_urls_take_the_transport_query_and_bad_ports_fall_back() {
    let s = parse_turn_url("turns:relay.example.test:5349?transport=tcp").unwrap();
    assert_eq!(s.transport, TurnTransport::Tcp);
    let s = parse_turn_url("turn:relay.example.test:x?transport=tls").unwrap();
    assert_eq!((s.port, s.transport), (3478, TurnTransport::Tls));
    let s = parse_turn_url("turns:relay.example.test").unwrap();
    assert_eq!((s.host.as_str(), s.port), ("relay.example.test", 3478));
}

const RELAY_URL: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/relay/token";

#[tokio::test]
async fn relay_credentials_in_the_standard_shape() {
    let server = MockServer::start();
    server.json(
        "POST",
        RELAY_URL,
        200,
        serde_json::json!({
            "username": "u1",
            "credential": "c1",
            "ttl": 86400,
            "urls": ["turn:a.relay.test:3478?transport=udp", "turns:b.relay.test:443", 7]
        }),
    );
    let http = crate::auth::token_hosts::http_client();
    let cfg = acquire_relay_credentials(&http, "skype-tok").await.unwrap();
    assert_eq!(
        (cfg.username.as_str(), cfg.credential.as_str()),
        ("u1", "c1")
    );
    assert_eq!(cfg.ttl, 86400);
    assert_eq!(cfg.servers.len(), 2);
    assert_eq!(cfg.servers[0].host, "a.relay.test");
    assert_eq!(cfg.servers[1].transport, TurnTransport::Tls);
    let sent = server.requests_to(RELAY_URL);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("x-skypetoken"), Some("skype-tok"));
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    assert_eq!(sent[0].text(), "{}");
}

#[tokio::test]
async fn relay_credentials_retry_with_a_bearer_token_and_read_the_teams_shape() {
    let server = MockServer::start();
    server.on("POST", RELAY_URL, |req| {
        if req.header("x-skypetoken").is_some() {
            return Reply::status(401);
        }
        assert_eq!(req.header("authorization"), Some("Bearer skype-tok"));
        Reply::json(
            200,
            serde_json::json!({"TurnServerCredentials": [{"username": "u3", "password": "p3"}]}),
        )
    });
    let http = crate::auth::token_hosts::http_client();
    let cfg = acquire_relay_credentials(&http, "skype-tok").await.unwrap();
    assert_eq!(
        (cfg.username.as_str(), cfg.credential.as_str()),
        ("u3", "p3")
    );
    assert_eq!(cfg.ttl, 3600);
    // No URLs: FlightProxy's own TURN server.
    assert_eq!(cfg.servers.len(), 1);
    assert_eq!(
        format!("{}:{}", cfg.servers[0].host, cfg.servers[0].port),
        FLIGHTPROXY_TURN_SERVER
    );
    assert_eq!(server.requests_to(RELAY_URL).len(), 2);
}

#[tokio::test]
async fn relay_credentials_defaults_and_failures() {
    let server = MockServer::start();
    let http = crate::auth::token_hosts::http_client();
    // A password in place of a credential, no TTL, no URLs.
    server.json(
        "POST",
        RELAY_URL,
        200,
        serde_json::json!({"username": "u2", "password": "p2"}),
    );
    let cfg = acquire_relay_credentials(&http, "t").await.unwrap();
    assert_eq!(cfg.credential, "p2");
    assert_eq!(cfg.ttl, 3600);
    assert_eq!(cfg.servers[0].transport, TurnTransport::Udp);
    // The Teams shape with its own URLs, a credential and a TTL.
    server.json(
        "POST",
        RELAY_URL,
        200,
        serde_json::json!({"TurnServerCredentials": [
            {"username": "u4", "credential": "c4", "ttl": 60, "urls": ["turn:c.relay.test:3479"]}
        ]}),
    );
    let cfg = acquire_relay_credentials(&http, "t").await.unwrap();
    assert_eq!((cfg.credential.as_str(), cfg.ttl), ("c4", 60));
    assert_eq!(
        (cfg.servers[0].host.as_str(), cfg.servers[0].port),
        ("c.relay.test", 3479)
    );
    // An answer in no known shape.
    server.json("POST", RELAY_URL, 200, serde_json::json!({"relay": {}}));
    let err = acquire_relay_credentials(&http, "t").await.unwrap_err();
    assert!(
        format!("{err}").contains("Unrecognized relay token response"),
        "{err}"
    );
    // Not JSON.
    server.on("POST", RELAY_URL, |_| Reply::text(200, "nope"));
    let err = acquire_relay_credentials(&http, "t").await.unwrap_err();
    assert!(format!("{err}").contains("parse relay token JSON"), "{err}");
    // Both tries refused: the error names both statuses and the body.
    server.on("POST", RELAY_URL, |req| {
        if req.header("x-skypetoken").is_some() {
            Reply::status(403)
        } else {
            Reply::text(401, "token expired")
        }
    });
    let err = format!(
        "{}",
        acquire_relay_credentials(&http, "t").await.unwrap_err()
    );
    assert!(err.contains("401") && err.contains("403"), "{err}");
    assert!(err.contains("token expired"), "{err}");
}
