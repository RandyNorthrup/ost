// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! As the ICE-controlled side (OST answered), DTLS and media follow the
//! pair the peer nominates (RFC 8445 8.1.1): a stand-in caller on two local
//! paths answers our checks on the first, nominates the second, and runs
//! its DTLS only where the test says.

use super::session_tests::local;
use super::*;
use std::sync::atomic::AtomicUsize;

/// When and how the stand-in nominates its second path.
#[derive(Clone, Copy, PartialEq)]
enum Nominate {
    /// Never.
    No,
    /// Once our first check reached its first path.
    Early,
    /// Once our first ClientHello reached its first path.
    AfterHello,
    /// Early, but signed with a password that isn't ours.
    Forged,
}

/// What a call with the stand-in came to: our session's start, the
/// stand-in's DTLS handshake, and the DTLS datagrams each path got.
struct Outcome {
    session: Result<WebRtcAudioSession>,
    dtls: Result<()>,
    hellos: [usize; 2],
    ports: [u16; 2],
    /// The stand-in's second path, its nominating check and our address:
    /// for a nomination after the call is up.
    late: (Arc<UdpSocket>, Vec<u8>, SocketAddr),
}

fn host(port: u16) -> ice::IceCandidate {
    ice::IceCandidate {
        foundation: port.to_string(),
        component: 1,
        transport: ice::Transport::Udp,
        priority: HOST_PRIORITY,
        address: "127.0.0.1".into(),
        port,
        candidate_type: ice::CandidateType::Host,
        raddr: None,
        rport: None,
    }
}

/// The stand-in's nominating check goes once.
async fn nominate_once(done: &AtomicBool, from: &UdpSocket, check: &[u8], to: SocketAddr) {
    if !done.swap(true, Ordering::SeqCst) {
        let _ = from.send_to(check, to).await;
    }
}

/// OST answers a call from the stand-in, whose DTLS runs only on path
/// `dtls_on` (0 or 1).
async fn call(nominate: Nominate, dtls_on: usize) -> Outcome {
    let caller = local(61, false).await;
    let ost = local(62, false).await;
    let paths = [
        Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap()),
        Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap()),
    ];
    let ports = [0, 1].map(|i| paths[i].local_addr().unwrap().port());
    let mut offer = WebRtcOffer::parse(&caller.offer_sdp()).unwrap();
    offer.candidates = vec![host(ports[0]), host(ports[1])];
    let answer = WebRtcOffer::parse(&ost.answer_sdp(&offer)).unwrap();
    let ost_addr = ost.socket.local_addr().unwrap();

    // The stand-in's DTLS server on its chosen path.
    let (dtls_tx, dtls_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let server = {
        let socket = Arc::new(MediaSocket::from(paths[dtls_on].clone()));
        let (identity, expected) = (caller.identity, answer.fingerprint.clone());
        tokio::task::spawn_blocking(move || {
            dtls_handshake(
                socket,
                PathFollow::fixed(ost_addr.into()),
                dtls_rx,
                &identity,
                &expected,
                false,
            )
            .map(|_| ())
        })
    };

    // Its nominating check: controlling, USE-CANDIDATE, from path 1.
    let check = {
        let username = format!("{}:{}", answer.ice_ufrag, offer.ice_ufrag);
        let key = if nominate == Nominate::Forged {
            "not-our-password-at-all".to_string()
        } else {
            answer.ice_pwd.clone()
        };
        ice::build_ice_binding_request(
            &ice::generate_transaction_id(),
            &username,
            key.as_bytes(),
            HOST_PRIORITY,
            true,
            7,
        )
    };
    let hellos = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
    let nominated = Arc::new(AtomicBool::new(false));
    let readers: Vec<_> = (0..2)
        .map(|i| {
            let (paths, hellos, nominated, check) = (
                paths.clone(),
                hellos.clone(),
                nominated.clone(),
                check.clone(),
            );
            let (dtls_tx, pwd) = (dtls_tx.clone(), offer.ice_pwd.clone());
            tokio::spawn(async move {
                let mut buf = vec![0u8; 2048];
                while let Ok((n, from)) = paths[i].recv_from(&mut buf).await {
                    let data = &buf[..n];
                    match data.first().copied().unwrap_or(255) {
                        0..=3 if ice::is_stun_request(data) => {
                            // Only the first path answers our checks.
                            if i == 0 {
                                ice::answer_check(&paths[0], data, from, &pwd).await;
                                if matches!(nominate, Nominate::Early | Nominate::Forged) {
                                    nominate_once(&nominated, &paths[1], &check, ost_addr).await;
                                }
                            }
                        }
                        20..=63 => {
                            hellos[i].fetch_add(1, Ordering::SeqCst);
                            if i == dtls_on {
                                let _ = dtls_tx.send(data.to_vec());
                            }
                            if i == 0 && nominate == Nominate::AfterHello {
                                nominate_once(&nominated, &paths[1], &check, ost_addr).await;
                            }
                        }
                        _ => {}
                    }
                }
            })
        })
        .collect();
    drop(dtls_tx);

    let session = WebRtcAudioSession::start(ost, offer).await;
    let dtls = server.await.unwrap();
    for r in readers {
        r.abort();
    }
    Outcome {
        session,
        dtls,
        hellos: [0, 1].map(|i| hellos[i].load(Ordering::SeqCst)),
        ports,
        late: (paths[1].clone(), check, ost_addr),
    }
}

#[tokio::test]
async fn a_call_follows_the_second_path_when_the_peer_nominates_it() {
    let o = call(Nominate::Early, 1).await;
    assert!(o.session.is_ok(), "{:?}", o.session.err());
    assert!(o.dtls.is_ok(), "{:?}", o.dtls.err());
    assert!(o.hellos[1] > 0, "{:?}", o.hellos);
}

#[tokio::test]
async fn a_nomination_after_our_first_client_hello_moves_the_retransmits() {
    let o = call(Nominate::AfterHello, 1).await;
    assert!(o.session.is_ok(), "{:?}", o.session.err());
    assert!(o.dtls.is_ok(), "{:?}", o.dtls.err());
    // The first hello went to the path that answered first, the
    // retransmits to the nominated one.
    assert!(o.hellos[0] > 0 && o.hellos[1] > 0, "{:?}", o.hellos);
}

#[tokio::test]
async fn without_a_nomination_the_first_path_that_answered_stays() {
    let o = call(Nominate::No, 0).await;
    assert!(o.session.is_ok(), "{:?}", o.session.err());
    assert!(o.dtls.is_ok(), "{:?}", o.dtls.err());
    assert_eq!(o.hellos[1], 0, "{:?}", o.hellos);
}

#[tokio::test]
async fn a_nomination_not_signed_with_our_password_moves_nothing() {
    let o = call(Nominate::Forged, 0).await;
    assert!(o.session.is_ok(), "{:?}", o.session.err());
    assert!(o.dtls.is_ok(), "{:?}", o.dtls.err());
    assert_eq!(o.hellos[1], 0, "{:?}", o.hellos);
}

#[tokio::test]
async fn the_nomination_is_logged_by_the_kind_of_path_without_its_address() {
    crate::test_support::keep_log_lines();
    let sink = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let writer = {
        let sink = sink.clone();
        move || Sink(sink.clone())
    };
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("info"))
        .with_ansi(false)
        .without_time()
        .with_writer(writer)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let o = call(Nominate::Early, 1).await;
    assert!(o.session.is_ok(), "{:?}", o.session.err());
    let text = String::from_utf8_lossy(&sink.lock().unwrap()).into_owned();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("the peer nominated a path"))
        .collect();
    assert!(!lines.is_empty(), "{text}");
    for l in lines {
        assert!(
            l.contains("kind=\"host\"") || l.contains("kind=host"),
            "{l}"
        );
        assert!(!l.contains("127.0.0.1"), "{l}");
        for p in o.ports {
            assert!(!l.contains(&p.to_string()), "{l}");
        }
    }
}

struct Sink(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_nomination_after_the_handshake_moves_nothing() {
    let o = call(Nominate::No, 0).await;
    let session = o.session.expect("the call connects on the first path");
    let first = Route::direct(SocketAddr::from(([127, 0, 0, 1], o.ports[0])));
    assert_eq!(*session.route.lock().await, Some(first));
    // The stand-in nominates its second path once the call is up: we answer
    // its check, and the path stays where DTLS and every sender went.
    let (from, check, to) = o.late;
    from.send_to(&check, to).await.unwrap();
    let mut buf = [0u8; 1500];
    let answered = tokio::time::timeout(Duration::from_secs(2), from.recv_from(&mut buf)).await;
    assert!(answered.is_ok(), "our answer to the late check");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(*session.route.lock().await, Some(first));
}

async fn offer_with(cands: Vec<ice::IceCandidate>) -> WebRtcOffer {
    let mut o = WebRtcOffer::parse(&local(63, false).await.offer_sdp()).unwrap();
    o.candidates = cands;
    o
}

#[tokio::test]
async fn of_several_nominations_the_best_ranked_path_is_followed() {
    let mut relay = host(4000);
    relay.candidate_type = ice::CandidateType::Relay;
    relay.priority = 16_777_215;
    let low = Route::direct(relay.socket_addr().unwrap());
    let high = Route::direct(host(5000).socket_addr().unwrap());
    let path = PathFollow::new(true, &offer_with(vec![relay, host(5000)]).await, None);
    assert_eq!(path.nominate(low), Some(low));
    // The same path again: nothing new.
    assert_eq!(path.nominate(low), None);
    assert_eq!(path.nominate(high), Some(high));
    // A lower ranked one after it doesn't take its place.
    assert_eq!(path.nominate(low), None);
    assert_eq!(path.nominated(), Some(high));
    assert_eq!(path.kind(&low), "their relay");
    assert_eq!(path.kind(&high), "host");
    let prflx = Route::direct("127.0.0.1:6000".parse().unwrap());
    assert_eq!(path.kind(&prflx), "peer-reflexive");
    assert_eq!(path.kind(&Route::relayed(high.addr)), "our relay");
}

#[tokio::test]
async fn switched_off_or_controlling_a_nomination_moves_nothing() {
    let path = PathFollow::new(false, &offer_with(vec![host(5000)]).await, None);
    let r = Route::direct(host(5000).socket_addr().unwrap());
    assert_eq!(path.nominate(r), None);
    assert_eq!(path.nominated(), None);
}
