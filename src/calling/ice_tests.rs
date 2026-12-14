// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! ICE agents checking each other over local UDP sockets, a fake STUN
//! server for the reflexive candidate, and the parsers' edge cases.

use super::*;
use tokio::time;

fn creds(ufrag: &str, pwd: &str) -> IceCredentials {
    IceCredentials {
        ufrag: ufrag.into(),
        pwd: pwd.into(),
    }
}

fn host(addr: SocketAddr, priority: u32) -> IceCandidate {
    IceCandidate {
        foundation: "1".into(),
        component: 1,
        transport: Transport::Udp,
        priority,
        address: addr.ip().to_string(),
        port: addr.port(),
        candidate_type: CandidateType::Host,
        raddr: None,
        rport: None,
    }
}

/// A password made up at run time (tests keep no fixed keys).
fn secret() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

async fn socket() -> Arc<UdpSocket> {
    Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap())
}

#[tokio::test]
async fn two_agents_find_each_other_and_learn_their_mapped_addresses() {
    let (sa, sb) = (socket().await, socket().await);
    let (aa, ab) = (sa.local_addr().unwrap(), sb.local_addr().unwrap());
    let a = IceAgent::new(creds("ua", "pwd-a"), creds("ub", "pwd-b"), true);
    let b = IceAgent::new(creds("ub", "pwd-b"), creds("ua", "pwd-a"), false);
    // A's list also has a TCP candidate, an RTCP one and a name: none is
    // checked. B's has a silent candidate of lower priority after the
    // real one.
    let mut tcp = host(ab, 9);
    tcp.transport = Transport::TcpActive;
    let mut rtcp = host(ab, 8);
    rtcp.component = 2;
    let silent = host("127.0.0.1:9".parse().unwrap(), 1);
    let for_a = [tcp, rtcp, host(ab, 5)];
    let for_b = [silent, host(aa, 7)];
    let (ra, rb) = tokio::join!(
        a.check_connectivity(sa.clone(), &for_a),
        b.check_connectivity(sb.clone(), &for_b),
    );
    let (ra, rb) = (ra.unwrap(), rb.unwrap());
    assert_eq!((ra.remote_addr, ra.mapped_addr), (ab, aa));
    assert_eq!((rb.remote_addr, rb.mapped_addr), (aa, ab));
}

#[tokio::test]
async fn nothing_to_check_is_an_error() {
    let s = socket().await;
    let a = IceAgent::new(creds("ua", "pa"), creds("ub", "pb"), true);
    let err = a.check_connectivity(s.clone(), &[]).await.unwrap_err();
    assert_eq!(format!("{err}"), "No UDP candidates to check");
    // Candidates naming hosts are skipped: no check, no error to report.
    let mut named = host("127.0.0.1:1".parse().unwrap(), 1);
    named.address = "peer.example.test".into();
    let err = a.check_connectivity(s, &[named]).await.unwrap_err();
    assert_eq!(
        format!("{err}"),
        "All ICE connectivity checks failed. Last error: unknown"
    );
}

// Real time: paused time would jump past the checks' timeouts while the
// answers are still on their way over the loopback sockets.
#[tokio::test]
async fn a_peer_that_answers_wrongly_fails_after_three_tries() {
    let s = socket().await;
    let fake = socket().await;
    let to = fake.local_addr().unwrap();
    let (pa, pb, wrong) = (secret(), secret(), secret());
    let a = IceAgent::new(creds("ua", &pa), creds("ub", &pb), true);
    // The fake peer answers every check unsigned, signed with the wrong
    // password, and for another transaction; it also sends a check of its
    // own signed with A's password, which A answers meanwhile.
    let peer = tokio::spawn({
        let fake = fake.clone();
        let (pa, pb) = (pa.clone(), pb.clone());
        async move {
            let mut buf = [0u8; 1500];
            let mut checks = Vec::new();
            let mut answered = 0;
            loop {
                // Checks come every 500 ms; a quiet second ends the peer.
                let Ok(Ok((n, from))) =
                    time::timeout(Duration::from_secs(2), fake.recv_from(&mut buf)).await
                else {
                    break;
                };
                let data = &buf[..n];
                if is_stun_response(data) {
                    answered += 1;
                    continue;
                }
                let txn = get_transaction_id(data).unwrap();
                checks.push(data.to_vec());
                for reply in [
                    build_binding_response(&txn, from, None),
                    build_binding_response(&txn, from, Some(wrong.as_bytes())),
                    build_binding_response(&[0; 12], from, Some(pb.as_bytes())),
                ] {
                    fake.send_to(&reply, from).await.unwrap();
                }
                let own = build_ice_binding_request(&[8; 12], "ua:ub", pa.as_bytes(), 1, false, 2);
                fake.send_to(&own, from).await.unwrap();
            }
            (checks, answered)
        }
    });
    let err = a.check_connectivity(s, &[host(to, 1)]).await.unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("after 3 attempts"), "{msg}");
    drop(fake);
    let (checks, answered) = peer.await.unwrap();
    assert_eq!(checks.len(), 3);
    assert_eq!(answered, 3);
    for c in &checks {
        // USERNAME is "<their ufrag>:<ours>", signed with their password,
        // and the controlling side nominates.
        assert_eq!(username(c).as_deref(), Some("ub:ua"));
        assert!(verify_message_integrity(c, pb.as_bytes()));
        assert!(check_is_from(c, "ua"));
        assert!(!check_is_from(c, "other"));
        assert!(check_is_from(c, ""));
    }
}

#[tokio::test]
async fn stun_requests_are_answered_only_when_signed() {
    let (s, peer) = (socket().await, socket().await);
    let from = peer.local_addr().unwrap();
    let (pa, pb) = (secret(), secret());
    let agent = IceAgent::new(creds("ua", &pa), creds("ub", &pb), false);
    let signed = build_ice_binding_request(&[6; 12], "ua:ub", pa.as_bytes(), 1, true, 1);
    assert_eq!(
        agent.handle_stun_request(&s, &signed, from).await,
        Some(from)
    );
    let unsigned = build_stun_binding_request(&[7; 12]);
    assert_eq!(agent.handle_stun_request(&s, &unsigned, from).await, None);
    let response = build_binding_response(&[7; 12], from, None);
    assert_eq!(agent.handle_stun_request(&s, &response, from).await, None);
    // One answer reached the peer, for the signed check.
    let mut buf = [0u8; 512];
    let (n, _) = time::timeout(Duration::from_secs(5), peer.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(get_transaction_id(&buf[..n]), Some([6; 12]));
    assert_eq!(parse_binding_response(&buf[..n]), Some(from));
    assert!(
        time::timeout(Duration::from_millis(100), peer.recv_from(&mut buf))
            .await
            .is_err()
    );
}

/// A fake STUN server: answers each Binding request with `reply(txn, from)`.
async fn stun_server(
    reply: fn(&[u8; 12], SocketAddr) -> Vec<Vec<u8>>,
) -> (SocketAddr, tokio::task::JoinHandle<usize>) {
    let s = socket().await;
    let addr = s.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let mut buf = [0u8; 512];
        let mut seen = 0;
        // Requests come at most 2 s apart; a quiet 3 s ends the server.
        while let Ok(Ok((n, from))) =
            time::timeout(Duration::from_secs(3), s.recv_from(&mut buf)).await
        {
            seen += 1;
            let txn = get_transaction_id(&buf[..n]).unwrap();
            for r in reply(&txn, from) {
                s.send_to(&r, from).await.unwrap();
            }
        }
        seen
    });
    (addr, task)
}

#[tokio::test]
async fn the_reflexive_candidate_is_what_the_stun_server_saw() {
    let (server, _task) = stun_server(|txn, _| {
        // Another transaction's answer first, then ours naming a public
        // address.
        vec![
            build_binding_response(&[0; 12], "192.0.2.1:1".parse().unwrap(), None),
            build_binding_response(txn, "198.51.100.20:61000".parse().unwrap(), None),
        ]
    })
    .await;
    let s = socket().await;
    let ip = server.ip().to_string();
    let c = gather_srflx_candidate(&s, (ip.as_str(), server.port()), Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(c.candidate_type, CandidateType::ServerReflexive);
    assert_eq!((c.address.as_str(), c.port), ("198.51.100.20", 61000));
    assert_eq!(
        c.priority,
        compute_priority(CandidateType::ServerReflexive, 1, 1)
    );
    assert_eq!(c.raddr.as_deref(), Some("127.0.0.1"));
    assert_eq!(c.rport, Some(s.local_addr().unwrap().port()));
    assert_eq!(
        c.to_sdp_line(),
        format!(
            "candidate:2 1 UDP {} 198.51.100.20 61000 typ srflx raddr 127.0.0.1 rport {}",
            c.priority,
            s.local_addr().unwrap().port()
        )
    );
}

#[tokio::test]
async fn a_silent_or_unknown_stun_server_gives_no_candidate() {
    let (server, task) = stun_server(|_, _| Vec::new()).await;
    let s = socket().await;
    let ip = server.ip().to_string();
    // Sent at 0, 250 and 750 ms within 1.2 s (the retransmission
    // intervals double).
    assert!(
        gather_srflx_candidate(
            &s,
            (ip.as_str(), server.port()),
            Duration::from_millis(1200)
        )
        .await
        .is_none()
    );
    drop(s);
    assert_eq!(task.await.unwrap(), 3);
    let s = socket().await;
    assert!(
        gather_srflx_candidate(&s, ("not a host", 3478), Duration::from_secs(1))
            .await
            .is_none()
    );
}

#[test]
fn mapped_addresses_without_xor_and_ipv6_xor_addresses_parse() {
    let txn = [9u8; 12];
    // MAPPED-ADDRESS (plain) for IPv4.
    let mut msg = vec![0x01, 0x01, 0, 12];
    msg.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    msg.extend_from_slice(&txn);
    msg.extend_from_slice(&[0x00, 0x01, 0, 8, 0, 0x01, 0x1F, 0x90, 10, 1, 2, 3]);
    assert_eq!(
        parse_binding_response(&msg),
        Some("10.1.2.3:8080".parse().unwrap())
    );
    // An IPv6 MAPPED-ADDRESS isn't read.
    assert_eq!(decode_mapped_address(&[0, 2, 0, 1]), None);
    assert_eq!(decode_mapped_address(&[0, 1]), None);
    // XOR-MAPPED-ADDRESS round-trips for IPv6.
    let v6: SocketAddr = "[2001:db8::7]:5000".parse().unwrap();
    let resp = build_binding_response(&txn, v6, None);
    assert_eq!(parse_binding_response(&resp), Some(v6));
    assert_eq!(decode_xor_mapped_address(&[0, 2, 0, 0], &txn), None);
    assert_eq!(
        decode_xor_mapped_address(&[0, 9, 0, 0, 0, 0, 0, 0], &txn),
        None
    );
    // Not a response, the wrong cookie, too short, no address.
    assert_eq!(
        parse_binding_response(&build_stun_binding_request(&txn)),
        None
    );
    let mut bad = resp.clone();
    bad[4] = 0;
    assert_eq!(parse_binding_response(&bad), None);
    assert_eq!(parse_binding_response(&resp[..10]), None);
    let mut empty = resp[..20].to_vec();
    empty[2..4].copy_from_slice(&0u16.to_be_bytes());
    assert_eq!(parse_binding_response(&empty), None);
    // An attribute running past the end stops the parse.
    let mut cut = resp.clone();
    cut[22..24].copy_from_slice(&200u16.to_be_bytes());
    assert_eq!(parse_binding_response(&cut), None);
}

#[test]
fn integrity_checks_need_a_whole_message_and_attribute() {
    let k = secret();
    assert!(!verify_message_integrity(&[0; 10], k.as_bytes()));
    // A message without MESSAGE-INTEGRITY.
    assert!(!verify_message_integrity(
        &build_stun_binding_request(&[1; 12]),
        k.as_bytes()
    ));
    // MESSAGE-INTEGRITY cut short.
    let signed = build_ice_binding_request(&[1; 12], "a:b", k.as_bytes(), 1, false, 1);
    let at = signed.len() - 8 - 24;
    assert!(!verify_message_integrity(&signed[..at + 10], k.as_bytes()));
    assert!(verify_message_integrity(&signed, k.as_bytes()));
    // Short or non-STUN data has no USERNAME and no transaction.
    assert_eq!(username(&[0x80; 30]), None);
    assert_eq!(username(&build_stun_binding_request(&[1; 12])), None);
    assert_eq!(get_transaction_id(&[0; 4]), None);
    assert!(!is_stun_request(&[0; 4]));
    assert!(!is_stun_response(&[0; 4]));
    assert!(!is_stun_message(&[0; 4]));
    assert!(!is_signed_check(
        &build_binding_response(&[1; 12], "127.0.0.1:1".parse().unwrap(), Some(k.as_bytes())),
        &k
    ));
}

#[test]
fn pending_checks_forget_the_oldest_and_take_each_answer_once() {
    let (p, q) = (secret(), secret());
    let pending = PendingChecks::default();
    let first = [1u8; 12];
    pending.sent(first);
    for i in 0..MAX_PENDING_CHECKS {
        let mut t = [0u8; 12];
        t[..8].copy_from_slice(&(i as u64 + 10).to_be_bytes());
        pending.sent(t);
    }
    let addr: SocketAddr = "127.0.0.1:5".parse().unwrap();
    // The first check was pushed out by the newer ones.
    assert!(!pending.answered(
        &build_binding_response(&first, addr, Some(p.as_bytes())),
        &p
    ));
    let mut last = [0u8; 12];
    last[..8].copy_from_slice(&(MAX_PENDING_CHECKS as u64 + 9).to_be_bytes());
    let answer = build_binding_response(&last, addr, Some(p.as_bytes()));
    // Not a response at all.
    assert!(!pending.answered(&build_stun_binding_request(&last), &p));
    // Signed with another password: not taken.
    assert!(!pending.answered(&answer, &q));
    assert!(pending.answered(&answer, &p));
    assert!(!pending.answered(&answer, &p));
}

#[test]
fn candidate_lines_and_their_errors() {
    for (line, want) in [
        ("x", "not a candidate line"),
        ("candidate:1 1 UDP 5 1.2.3.4", "too short"),
        ("candidate:1 x UDP 5 1.2.3.4 9 typ host", "bad component"),
        (
            "candidate:1 1 SCTP 5 1.2.3.4 9 typ host",
            "unsupported transport",
        ),
        ("candidate:1 1 UDP x 1.2.3.4 9 typ host", "bad priority"),
        ("candidate:1 1 UDP 5 1.2.3.4 x typ host", "bad port"),
        ("candidate:1 1 UDP 5 1.2.3.4 9 type host", "expected 'typ'"),
        (
            "candidate:1 1 UDP 5 1.2.3.4 9 typ",
            "missing candidate type",
        ),
        (
            "candidate:1 1 UDP 5 1.2.3.4 9 typ prflx",
            "unknown candidate type",
        ),
        (
            "candidate:1 1 UDP 5 1.2.3.4 9 typ srflx raddr 10.0.0.1 rport x",
            "bad rport",
        ),
    ] {
        let err = format!("{:#}", parse_candidate(line).unwrap_err());
        assert!(err.contains(want), "{line}: {err}");
    }
    let c = parse_candidate(
        "a=candidate:4 1 tcp-pass 7 1.2.3.4 9 typ host tcptype passive generation 0 raddr",
    )
    .unwrap();
    assert_eq!(c.transport, Transport::TcpPassive);
    assert_eq!(c.raddr, None);
    assert_eq!(
        c.to_sdp_line(),
        "candidate:4 1 TCP-PASS 7 1.2.3.4 9 typ host"
    );
    let mut relay = c.clone();
    relay.transport = Transport::TcpActive;
    relay.candidate_type = CandidateType::Relay;
    assert!(
        relay
            .to_sdp_line()
            .contains("TCP-ACT 7 1.2.3.4 9 typ relay")
    );
    // A host name has no socket address; IPv6 in brackets has one.
    let mut named = c.clone();
    named.address = "relay.example.test".into();
    assert_eq!(named.socket_addr(), None);
    named.address = "[::1]".into();
    assert_eq!(named.socket_addr(), Some("[::1]:9".parse().unwrap()));
    // Video candidates come from the video section only.
    let sdp = "v=0\r\nm=audio 1 RTP/SAVP 0\r\na=candidate:1 1 UDP 9 10.0.0.1 1000 typ host\r\n\
               m=video 2 RTP/SAVP 122\r\na=candidate:2 1 UDP 9 10.0.0.2 2000 typ host\r\n\
               a=candidate:bad\r\n";
    let video = parse_candidates_from_sdp_section(sdp, "video");
    assert_eq!(video.len(), 1);
    assert_eq!(video[0].port, 2000);
    assert_eq!(parse_candidates_from_sdp(sdp)[0].port, 1000);
    // Only IPv4 UDP RTP candidates are picked without a check.
    let mut v6 = host("[::1]:5".parse().unwrap(), 100);
    v6.address = "::1".into();
    assert_eq!(select_remote_candidate(&[v6]), None);
}

#[test]
fn host_candidates_for_a_bound_address_are_that_address() {
    let c = gather_host_candidates("192.0.2.9:4000".parse().unwrap());
    assert_eq!(c.len(), 1);
    assert_eq!((c[0].address.as_str(), c[0].port), ("192.0.2.9", 4000));
    assert_eq!(c[0].priority, compute_priority(CandidateType::Host, 1, 1));
    assert_eq!(compute_priority(CandidateType::Relay, 1, 2), (1 << 8) | 254);
}
