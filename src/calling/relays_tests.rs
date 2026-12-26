// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' relay configuration, the TRAP token request and its answers
//! (through the local HTTPS server), and gathering against the loopback
//! relay (super::turn::loopback): the candidates, their order and numbers,
//! UDP preferred over TCP, and every way relays can fail without failing
//! the call.

use super::*;
use crate::calling::turn::loopback::{self, LoopbackTurn};
use crate::test_support::{MockServer, Reply};

/// A TRAP answer as Teams reads it, for the loopback relay's account.
fn trap_answer() -> serde_json::Value {
    serde_json::json!({
        "expires": 604800,
        "tokens": [
            {"realm": "\"other\"", "username": "nobody", "password": "x"},
            {"realm": "\"rtcmedia\"", "username": loopback::USER, "password": loopback::pass()}
        ]
    })
}

/// This thread's relays: `servers` with Teams' token URL.
fn route(servers: Vec<TurnServer>) {
    test_route::set(Some(Relays {
        servers,
        token_url: TOKEN_URL.into(),
    }));
}

#[test]
fn teams_relays_are_udp_tcp_then_tls_on_its_default_relay() {
    let r = Relays::teams();
    assert_eq!(r.token_url, "https://teams.microsoft.com/trap/tokens");
    let urls: Vec<String> = r
        .servers
        .iter()
        .map(|s| format!("{:?} {}:{}", s.transport, s.host, s.port))
        .collect();
    assert_eq!(
        urls,
        [
            "Udp default.relay.teams.microsoft.com:3478",
            "Tcp default.relay.teams.microsoft.com:443",
            "Tls default.relay.teams.microsoft.com:443",
        ]
    );
    assert_eq!(r.stun().unwrap().port, 3478);
    // No third-party STUN server anywhere.
    assert!(r.servers.iter().all(|s| !s.host.contains("google")));
    // Tests have no relays unless they set some.
    test_route::set(None);
    assert!(Relays::current().servers.is_empty());
}

#[test]
fn tokens_are_fetched_again_as_teams_schedules_it() {
    // A week: max(week − 9720 min, 4 % of a week) = 4 %, about 6.7 hours.
    assert_eq!(refresh_after(604_800), Duration::from_secs(24_192));
    // A day: 4 % (57.6 min), as a day minus 6.75 days is nothing.
    assert_eq!(refresh_after(86_400), Duration::from_secs(3_456));
    // Thirty days: thirty days minus 6.75.
    assert_eq!(refresh_after(2_592_000), Duration::from_secs(2_008_800));
    assert_eq!(refresh_after(0), Duration::ZERO);
}

#[test]
fn trap_answers_give_the_rtcmedia_token() {
    let c = parse_credentials(&trap_answer(), REALM).unwrap();
    assert_eq!(
        (c.username.as_str(), c.password.as_str(), c.realm.as_str()),
        (loopback::USER, loopback::pass(), "rtcmedia")
    );
    assert_eq!(c.expires, 604_800);
    // The password never shows in a log.
    assert!(!format!("{c:?}").contains(loopback::pass()));
    // One token, flat; the realm unquoted.
    let flat =
        serde_json::json!({"realm": "rtcmedia", "username": "u", "password": "p", "expires": 60});
    assert_eq!(
        parse_credentials(&flat, "\"rtcmedia\"").unwrap().expires,
        60
    );
    // No token for the realm, or none at all.
    for bad in [
        serde_json::json!({"tokens": [{"realm": "other", "username": "u", "password": "p"}]}),
        serde_json::json!({"tokens": [{"realm": "rtcmedia", "username": "u"}]}),
        serde_json::json!({"relay": {}}),
    ] {
        let err = parse_credentials(&bad, REALM).unwrap_err();
        assert!(format!("{err}").contains("failed to get tokens"), "{err}");
    }
}

/// Teams' request: GET, `api-version: 2`, a W3C traceparent,
/// `X-MS-Migration: True`, and the IC3 token as Bearer for a work account.
#[tokio::test]
async fn the_trap_request_is_teams_own() {
    let server = MockServer::start();
    server.json("GET", TOKEN_URL, 200, trap_answer());
    let http = crate::auth::token_hosts::http_client();
    let auth = TrapAuth {
        token: "ic3-tok".into(),
        skype: false,
        other: None,
    };
    let c = fetch_credentials(&http, TOKEN_URL, &auth).await.unwrap();
    assert_eq!(c.username, loopback::USER);
    let sent = server.requests_to(TOKEN_URL);
    assert_eq!(sent.len(), 1);
    let r = &sent[0];
    assert_eq!(r.method, "GET");
    assert!(r.body.is_empty());
    assert_eq!(r.header("api-version"), Some("2"));
    assert_eq!(r.header("x-ms-migration"), Some("True"));
    assert_eq!(r.header("authorization"), Some("Bearer ic3-tok"));
    assert_eq!(r.header("x-skypetoken"), None);
    let tp = r.header("traceparent").unwrap();
    let parts: Vec<&str> = tp.split('-').collect();
    assert_eq!(
        parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
        [2, 32, 16, 2]
    );
    assert_eq!((parts[0], parts[3]), ("00", "01"));

    // A personal account's Skype token goes as X-Skypetoken.
    let personal = TrapAuth {
        token: "skype-tok".into(),
        skype: true,
        other: None,
    };
    fetch_credentials(&http, TOKEN_URL, &personal)
        .await
        .unwrap();
    let r = server.requests_to(TOKEN_URL).pop().unwrap();
    assert_eq!(r.header("x-skypetoken"), Some("skype-tok"));
    assert_eq!(r.header("authorization"), None);
}

/// A 401 naming the Skype token is tried once more with it; other
/// refusals are errors naming the status.
#[tokio::test]
async fn a_401_asking_for_the_skype_token_gets_it_once() {
    let server = MockServer::start();
    server.on("GET", TOKEN_URL, |req| {
        if req.header("x-skypetoken") == Some("skype-tok") {
            Reply::json(200, trap_answer())
        } else {
            Reply::status(401).header("WWW-Authenticate", "Skype realm=\"trap\"")
        }
    });
    let http = crate::auth::token_hosts::http_client();
    let auth = TrapAuth {
        token: "ic3-tok".into(),
        skype: false,
        other: Some(("skype-tok".into(), true)),
    };
    assert!(fetch_credentials(&http, TOKEN_URL, &auth).await.is_ok());
    assert_eq!(server.requests_to(TOKEN_URL).len(), 2);

    // No other token, or another refusal: an error, after one try.
    let alone = TrapAuth {
        token: "ic3-tok".into(),
        skype: false,
        other: None,
    };
    let err = fetch_credentials(&http, TOKEN_URL, &alone)
        .await
        .unwrap_err();
    assert!(format!("{err}").contains("401"), "{err}");
    assert_eq!(server.requests_to(TOKEN_URL).len(), 3);
    server.on("GET", TOKEN_URL, |_| Reply::text(200, "nope"));
    let err = fetch_credentials(&http, TOKEN_URL, &alone)
        .await
        .unwrap_err();
    assert!(format!("{err}").contains("not JSON"), "{err}");
}

/// A call's relays go with its own account's tokens (TASK-1172): A's call
/// with B signed in fetches nothing (none of B's tokens taken), and the
/// token kept for B's call isn't handed to A's.
#[tokio::test]
async fn a_calls_relays_go_with_its_own_accounts_token() {
    let server = MockServer::start();
    server.sign_in();
    let relays = Relays {
        servers: Vec::new(),
        token_url: TOKEN_URL.into(),
    };
    test_route::set(None);
    server.json("GET", TOKEN_URL, 200, trap_answer());
    let a_call = CallKey::of_store();
    let mut b = crate::test_support::signed_in_config();
    let tenant = b.tenant_id();
    b.set_identity(crate::identity::AccountIdentity::work(
        "0000000b-0000-0000-0000-00000000000b",
        tenant,
        None,
        None,
    ));
    b.set_skype_token("b-skype".into(), Some(3600));
    b.set_ic3_token("b-ic3".into(), Some(3600));
    crate::config::test_config::set(Some(b));
    assert_eq!(credentials(&relays, &a_call).await, None);
    assert!(server.requests_to(TOKEN_URL).is_empty());
    let b_call = CallKey::of_store();
    assert!(credentials(&relays, &b_call).await.is_some());
    let sent = server.requests_to(TOKEN_URL);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("authorization"), Some("Bearer b-ic3"));
    assert_eq!(credentials(&relays, &a_call).await, None);
    assert_eq!(server.requests_to(TOKEN_URL).len(), 1);
    test_route::set(None);
}

/// The signed-in account's token is fetched once and kept while fresh;
/// a failed fetch leaves no relays (and isn't kept).
#[tokio::test]
async fn the_token_is_kept_while_fresh() {
    let server = MockServer::start();
    server.sign_in();
    let relays = Relays {
        servers: Vec::new(),
        token_url: TOKEN_URL.into(),
    };
    test_route::set(None);
    server.sequence(
        "GET",
        TOKEN_URL,
        vec![Reply::status(500), Reply::json(200, trap_answer())],
    );
    assert_eq!(credentials(&relays, &CallKey::of_store()).await, None);
    let c = credentials(&relays, &CallKey::of_store()).await.unwrap();
    assert_eq!(c.username, loopback::USER);
    assert_eq!(credentials(&relays, &CallKey::of_store()).await, Some(c));
    let sent = server.requests_to(TOKEN_URL);
    assert_eq!(sent.len(), 2);
    // A work account: the IC3 token.
    assert_eq!(sent[1].header("authorization"), Some("Bearer test-ic3"));
}

/// A call's candidates from the relays: host, server-reflexive (the relay
/// as STUN server; its base the host candidate) and relay (Teams'
/// foundation and priority; related to our address as the relay saw it),
/// in that order, in the SDP too.
#[tokio::test]
async fn a_call_gathers_host_reflexive_and_relay_in_order() {
    let server = MockServer::start();
    server.sign_in();
    server.json("GET", TOKEN_URL, 200, trap_answer());
    let relay = LoopbackTurn::start();
    route(vec![relay.udp(), relay.tcp()]);
    let local = crate::calling::webrtc_audio::LocalAudio::prepare(&CallKey::of_store())
        .await
        .unwrap();
    let kinds: Vec<CandidateType> = local
        .candidates
        .iter()
        .map(|c| c.candidate_type.clone())
        .collect();
    assert_eq!(
        kinds,
        [
            CandidateType::Host,
            CandidateType::ServerReflexive,
            CandidateType::Relay
        ]
    );
    let (host, srflx, rel) = (
        &local.candidates[0],
        &local.candidates[1],
        &local.candidates[2],
    );
    // The reflexive candidate's base is the host one (raddr and rport).
    assert_eq!(srflx.raddr.as_deref(), Some(host.address.as_str()));
    assert_eq!(srflx.rport, Some(host.port));
    assert_eq!(srflx.address, "127.0.0.1");
    assert_eq!(srflx.port, host.port);
    // The relay candidate: UDP preferred, Teams desktop's numbers.
    let client = local.relay.as_ref().unwrap();
    assert_eq!(client.transport(), TurnTransport::Udp);
    assert_eq!(rel.foundation, "3");
    assert_eq!(rel.priority, 184_548_351);
    assert_eq!(Some(rel.socket_addr().unwrap()), client.relay_addr());
    let mapped = client.mapped_addr().unwrap();
    assert_eq!(rel.raddr.as_deref(), Some(mapped.ip().to_string().as_str()));
    assert_eq!(rel.rport, Some(mapped.port()));
    let offer = local.offer_sdp();
    let lines: Vec<&str> = offer
        .lines()
        .filter(|l| l.starts_with("a=candidate:"))
        .collect();
    assert_eq!(lines.len(), 3, "{offer}");
    assert!(lines[0].contains(" typ host"), "{offer}");
    assert!(lines[1].contains(" typ srflx raddr "), "{offer}");
    assert!(
        lines[2].starts_with("a=candidate:3 1 UDP 184548351 127.0.0.1 ")
            && lines[2].contains(" typ relay raddr "),
        "{offer}"
    );
    // c= and m= name the server-reflexive candidate.
    assert!(
        offer.contains(&format!("m=audio {} ", srflx.port)),
        "{offer}"
    );
    // One allocation was kept; the TCP one (if made) was released.
    drop(local);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while relay.allocations() > 0 {
        assert!(std::time::Instant::now() < deadline, "not released");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(relay.counts().bindings_answered >= 1);
    test_route::set(None);
}

/// Without UDP to the relay, the TCP allocation is the relay candidate
/// (with its own priority).
#[tokio::test]
async fn tcp_relays_when_udp_is_refused() {
    let refusing = LoopbackTurn::with(loopback::Options {
        refuse: true,
        ..Default::default()
    });
    let relay = LoopbackTurn::start();
    let creds = parse_credentials(&trap_answer(), REALM).unwrap();
    let (c, client) = allocate(&[refusing.udp(), relay.tcp()], &creds)
        .await
        .unwrap();
    assert_eq!(client.transport(), TurnTransport::Tcp);
    assert_eq!(c.priority, relay_priority(TurnTransport::Tcp));
    // TCP answers too, but UDP is taken when both do.
    let (_, client) = allocate(&[relay.udp(), relay.tcp()], &creds).await.unwrap();
    assert_eq!(client.transport(), TurnTransport::Udp);
    // Nobody allocates: nothing.
    assert!(allocate(&[refusing.udp()], &creds).await.is_none());
    assert!(relay_priority(TurnTransport::Tls) < relay_priority(TurnTransport::Tcp));
}

/// Relays failing never fail the call: no token (the TRAP fetch refused),
/// a relay refusing allocations, or no relay answering at all leave host
/// and, when the relay still answers STUN, server-reflexive candidates.
#[tokio::test]
async fn gathering_degrades_to_host_and_reflexive() {
    let server = MockServer::start();
    server.sign_in();
    let relay = LoopbackTurn::start();
    route(vec![relay.udp()]);
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let host = IceCandidate {
        foundation: "1".into(),
        component: 1,
        transport: Transport::Udp,
        priority: 2_130_706_431,
        address: "127.0.0.1".into(),
        port: socket.local_addr().unwrap().port(),
        candidate_type: CandidateType::Host,
        raddr: None,
        rport: None,
    };
    // The token refused.
    server.on("GET", TOKEN_URL, |_| Reply::status(403));
    let got = gather(&socket, &host, IcePolicy::All, &CallKey::of_store()).await;
    assert!(got.relay.is_none());
    assert_eq!(got.srflx.unwrap().port, host.port);

    // A relay that refuses allocations.
    server.json("GET", TOKEN_URL, 200, trap_answer());
    let refusing = LoopbackTurn::with(loopback::Options {
        refuse: true,
        ..Default::default()
    });
    route(vec![refusing.udp()]);
    let got = gather(&socket, &host, IcePolicy::All, &CallKey::of_store()).await;
    assert!(got.relay.is_none() && got.srflx.is_some());

    // A relay that answers nothing: neither, once STUN's wait is over.
    let silent = LoopbackTurn::with(loopback::Options {
        silent: true,
        ..Default::default()
    });
    route(vec![silent.udp()]);
    let started = std::time::Instant::now();
    let got = gather(&socket, &host, IcePolicy::All, &CallKey::of_store()).await;
    assert!(got.relay.is_none() && got.srflx.is_none());
    assert!(
        started.elapsed() < GATHERING_TIMEOUT,
        "{:?}",
        started.elapsed()
    );

    // No relays at all: nothing asked of anyone.
    test_route::set(None);
    let got = gather(&socket, &host, IcePolicy::All, &CallKey::of_store()).await;
    assert!(got.relay.is_none() && got.srflx.is_none());
    assert!(reflexive(&socket, &host).await.is_none());
}

/// Under Teams' relay policy a call offers its relay candidate alone and
/// asks no STUN server (Teams' `useStun` is off); under `all`, host,
/// server-reflexive and relay in that order.
#[tokio::test]
async fn the_relay_policy_gathers_and_offers_the_relay_candidate_only() {
    let server = MockServer::start();
    server.sign_in();
    server.json("GET", TOKEN_URL, 200, trap_answer());
    let relay = LoopbackTurn::start();
    route(vec![relay.udp()]);
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let host = IceCandidate {
        foundation: "1".into(),
        component: 1,
        transport: Transport::Udp,
        priority: 2_130_706_431,
        address: "127.0.0.1".into(),
        port: socket.local_addr().unwrap().port(),
        candidate_type: CandidateType::Host,
        raddr: None,
        rport: None,
    };
    let got = gather(&socket, &host, IcePolicy::Relay, &CallKey::of_store()).await;
    assert!(got.srflx.is_none());
    let (rel, _client) = got.relay.unwrap();
    assert_eq!(relay.counts().bindings_answered, 0);
    let kinds = |v: Vec<IceCandidate>| -> Vec<CandidateType> {
        v.into_iter().map(|c| c.candidate_type).collect()
    };
    let srflx = IceCandidate {
        candidate_type: CandidateType::ServerReflexive,
        ..host.clone()
    };
    assert_eq!(
        kinds(offered(
            host.clone(),
            Some(srflx.clone()),
            Some(rel.clone()),
            IcePolicy::Relay
        )),
        [CandidateType::Relay]
    );
    assert_eq!(
        kinds(offered(
            host.clone(),
            Some(srflx),
            Some(rel),
            IcePolicy::All
        )),
        [
            CandidateType::Host,
            CandidateType::ServerReflexive,
            CandidateType::Relay
        ]
    );
    assert!(offered(host, None, None, IcePolicy::Relay).is_empty());

    // A call prepared under the relay policy offers only that candidate,
    // and fails at once when no relay could be had.
    test_route::set_policy(Some(IcePolicy::Relay));
    let local = crate::calling::webrtc_audio::LocalAudio::prepare(&CallKey::of_store())
        .await
        .unwrap();
    assert!(local.relay_only);
    assert_eq!(kinds(local.candidates.clone()), [CandidateType::Relay]);
    let offer = local.offer_sdp();
    let lines: Vec<&str> = offer
        .lines()
        .filter(|l| l.starts_with("a=candidate:"))
        .collect();
    assert_eq!(lines.len(), 1, "{offer}");
    assert!(lines[0].contains(" typ relay "), "{offer}");
    // c= and m= name the relay candidate.
    assert!(
        offer.contains(&format!("m=audio {} ", local.candidates[0].port)),
        "{offer}"
    );
    route(Vec::new());
    let err = crate::calling::webrtc_audio::LocalAudio::prepare(&CallKey::of_store())
        .await
        .err()
        .unwrap();
    assert!(format!("{err:#}").contains("no relay candidate"), "{err:#}");
    test_route::set_policy(None);
    assert_eq!(ice_policy(), IcePolicy::All);
    test_route::set(None);
}

/// A test-harness build can limit the relay transports (to prove TURN
/// over TCP or TLS 443 with UDP still open).
#[test]
fn relay_transports_can_be_limited() {
    assert_eq!(
        parse_transports("tcp, TLS,bogus"),
        Some(vec![TurnTransport::Tcp, TurnTransport::Tls])
    );
    assert_eq!(parse_transports("bogus"), None);
    assert_eq!(parse_transports(""), None);
    let only_tls = Relays::teams().limited_to(parse_transports("tls"));
    assert_eq!(only_tls.servers.len(), 1);
    assert_eq!(only_tls.servers[0].transport, TurnTransport::Tls);
    assert_eq!(only_tls.servers[0].port, 443);
    // No STUN server without UDP.
    assert!(only_tls.stun().is_none());
    assert_eq!(Relays::teams().limited_to(None), Relays::teams());
}

/// With UDP and TCP refused, TLS 443 is the relay (its own priority).
#[tokio::test]
async fn tls_relays_when_udp_and_tcp_are_refused() {
    let refusing = LoopbackTurn::with(loopback::Options {
        refuse: true,
        ..Default::default()
    });
    let relay = LoopbackTurn::start();
    let creds = parse_credentials(&trap_answer(), REALM).unwrap();
    let (c, client) = allocate(&[refusing.udp(), refusing.tcp(), relay.tls()], &creds)
        .await
        .unwrap();
    assert_eq!(client.transport(), TurnTransport::Tls);
    assert_eq!(c.priority, relay_priority(TurnTransport::Tls));
    assert_eq!(c.candidate_type, CandidateType::Relay);
}
