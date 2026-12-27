// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The answer to a peer's re-offer, against the local HTTPS test server
//! (TASK-0657.06): what `send_reanswer` posts to the re-offer's
//! mediaAnswer link (our SDP in the offer's content type, the modalities a
//! meeting's answer names, who we are, a meeting's controller content),
//! a meeting processor's move answered as a meeting on its own mids, and
//! what `apply_reanswer` leaves when there's nothing new to start, and how
//! a new offer's media session takes over from the call's (two sessions of
//! our own on this machine, as incoming_net_tests' loopback caller).

use super::*;
use crate::calling::call_request::Apply;
use crate::calling::webrtc_audio::session_tests as media;
use crate::test_support::MockServer;
use serde_json::{Value, json};

/// A call controller (an allowed Teams service host).
const CC: &str = "https://cc-uswe-01.cc.skype.com/cc/v1";

fn answer_link() -> String {
    format!("{CC}/legs/l1/mediaAnswer/")
}

const ACK: &str = "https://pub-ent-uswe-01-t.trouter.teams.microsoft.com/v4/f/abc/callAgent/x1/call/mediaAcknowledgement/";

/// A re-offer of a call's media that isn't new: answered from our session
/// (`ours`).
fn reoffer(neg: Value, meeting: bool, ours: &str) -> Reanswer {
    Reanswer {
        offer: "v=0 theirs".into(),
        url: answer_link(),
        neg,
        new_offer: false,
        meeting,
        from_mixer: false,
        reanswer: Some(ours.into()),
        sharing: false,
        camera: false,
        me: Some((json!({ "id": "8:orgid:me" }), ACK.into())),
        controller: Some(json!({ "controllerCallbacks": "c" })),
    }
}

async fn posted_answer(server: &MockServer, r: Reanswer) -> (SentReanswer, Value) {
    let http = crate::auth::token_hosts::http_client();
    let before = server.requests_to(&answer_link()).len();
    let sent = send_reanswer(&http, &Default::default(), "test-skype", r)
        .await
        .unwrap();
    let posted = server.requests_to(&answer_link());
    assert_eq!(posted.len(), before + 1, "one answer posted");
    let body = posted.last().unwrap().json();
    (sent, body["mediaAnswer"].clone())
}

#[tokio::test]
async fn a_re_offer_is_answered_with_our_sdp_in_the_type_it_came_in() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &answer_link(), 200, json!({}));
    let neg = json!({
        "mediaContent": { "blob": "v=0 theirs", "contentType": "application/sdp-ngc-0.5" },
        "callModalities": ["Audio"],
    });
    let ((sdp, moved, offer, offered_type), answer) =
        posted_answer(&server, reoffer(neg, false, "v=0 ours")).await;
    // Our session's answer, nothing new to start.
    assert_eq!(sdp, "v=0 ours");
    assert!(moved.is_none());
    assert_eq!(offer, "v=0 theirs");
    // The call's offers follow the type this one came in.
    assert_eq!(offered_type.as_deref(), Some("application/sdp-ngc-0.5"));
    assert_eq!(
        answer["mediaContent"],
        json!({ "blob": "v=0 ours", "contentType": "application/sdp-ngc-0.5" })
    );
    // The modalities as the offer named them; who we are, and where the
    // acknowledgement goes.
    assert_eq!(answer["callModalities"], json!(["Audio"]));
    assert_eq!(answer["sender"], json!({ "id": "8:orgid:me" }));
    assert_eq!(answer["links"], json!({ "mediaAcknowledgement": ACK }));
    // Not a meeting: no media controller content.
    assert!(answer.get("clientContentForMediaController").is_none());
}

#[tokio::test]
async fn a_meetings_answer_names_what_the_call_carries_when_the_offer_doesnt() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &answer_link(), 200, json!({}));
    // The processor's offers name nothing: the answer says what we send.
    let names_nothing = json!({ "callModalities": [] });
    let mut r = reoffer(names_nothing.clone(), true, "v=0 ours");
    (r.sharing, r.camera) = (true, true);
    let (_, answer) = posted_answer(&server, r).await;
    assert_eq!(
        answer["callModalities"],
        json!(["Audio", "Video", "ScreenSharer"])
    );
    // A meeting's answer carries its media controller content.
    assert_eq!(
        answer["clientContentForMediaController"],
        json!({ "controllerCallbacks": "c" })
    );
    let (_, answer) = posted_answer(&server, reoffer(names_nothing.clone(), true, "v=0")).await;
    assert_eq!(answer["callModalities"], json!(["Audio", "ScreenViewer"]));

    // Not a meeting: an empty list stays empty; none at all is audio.
    let (_, answer) = posted_answer(&server, reoffer(names_nothing, false, "v=0")).await;
    assert_eq!(answer["callModalities"], json!([]));
    let ((_, _, _, offered_type), answer) =
        posted_answer(&server, reoffer(json!({}), false, "v=0")).await;
    assert_eq!(answer["callModalities"], json!(["audio"]));
    // An offer that names no content type: ours is plain SDP, and the
    // call's own offers keep theirs.
    assert_eq!(answer["mediaContent"]["contentType"], "application/sdp");
    assert_eq!(offered_type, None);

    // Without who we are, the answer names no sender or links.
    let mut r = reoffer(json!({}), false, "v=0");
    r.me = None;
    let (_, answer) = posted_answer(&server, r).await;
    assert!(answer.get("sender").is_none() && answer.get("links").is_none());
}

#[tokio::test]
async fn a_processors_move_is_answered_as_a_meeting_on_its_own_mids() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &answer_link(), 200, json!({}));
    let offer = super::super::webrtc_audio::tests::processor_move_offer();
    // Teams' mixer moving a 1:1 call to itself (a hold's music): answered
    // as a meeting processor's offer, though the call isn't a meeting.
    for (meeting, from_mixer) in [(true, false), (false, true)] {
        let r = Reanswer {
            offer: offer.clone(),
            url: answer_link(),
            neg: json!({ "callModalities": [] }),
            new_offer: true,
            meeting,
            from_mixer,
            reanswer: None,
            sharing: false,
            camera: true,
            me: None,
            controller: None,
        };
        let ((sdp, moved, _, _), answer) = posted_answer(&server, r).await;
        let (local, parsed, map) = moved.expect("the media moves");
        let map = map.expect("answered on the processor's mids");
        // A meeting's media: the slots received, the transport-wide
        // extension at the id the offer gave it.
        assert!(local.meeting && local.receive_video);
        assert_eq!(local.twcc_id, 5);
        assert!(local.answered_pts.is_some());
        assert_eq!(parsed.slots.len(), 9);
        assert!(parsed.share_slot.is_some());
        // The answer goes out on the offer's own mids (sharing 3, data 4),
        // and names what we send.
        assert_eq!(map.wire_mid("0"), "1");
        assert!(
            sdp.contains("a=mid:3\r\n") && sdp.contains("a=mid:4\r\n"),
            "{sdp}"
        );
        assert_eq!(answer["mediaContent"]["blob"], sdp.as_str());
        assert_eq!(
            answer["callModalities"],
            json!(["Audio", "Video", "ScreenViewer"])
        );
    }
}

#[tokio::test]
async fn a_refused_re_answer_fails_and_changes_nothing() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &answer_link(), 500, json!({}));
    let http = crate::auth::token_hosts::http_client();
    let e = send_reanswer(
        &http,
        &Default::default(),
        "test-skype",
        reoffer(json!({}), false, "v=0"),
    )
    .await
    .err()
    .expect("refused");
    assert!(format!("{e:#}").contains("Re-answer failed"), "{e:#}");

    // A link off Teams' service hosts gets nothing.
    let mut r = reoffer(json!({}), false, "v=0");
    r.url = "https://evil.example.com/mediaAnswer/".into();
    let e = send_reanswer(&http, &Default::default(), "test-skype", r)
        .await
        .err()
        .unwrap();
    assert!(
        format!("{e:#}").contains("not a Teams service link"),
        "{e:#}"
    );
    assert_eq!(server.requests_to(&answer_link()).len(), 1);

    // Its failure is the step's; a re-answered offer without media to
    // note it on leaves the call not held.
    let mut session = None;
    match apply_reanswer(&mut session, Err(anyhow::anyhow!("Re-answer failed"))) {
        Applied::Done(Err(e)) => assert_eq!(e.to_string(), "Re-answer failed"),
        _ => panic!("the failure is the step's"),
    }
    let sent: SentReanswer = ("v=0".into(), None, "v=0 theirs".into(), Some("t".into()));
    match apply_reanswer(&mut session, Ok(sent)) {
        Applied::Done(Ok(held)) => assert!(!held),
        _ => panic!("nothing new to start"),
    }
}

type Session = webrtc_audio::WebRtcAudioSession;
type Media = Option<Session>;

/// The content type the new offers come in (not the one calls start with).
const NEW_TYPE: &str = "application/sdp-ngc-0.5";

/// A server that takes our re-answers.
fn answering() -> MockServer {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &answer_link(), 200, json!({}));
    server
}

/// A connected 1:1 call: our media (we answered) and the other side's.
async fn in_a_call(n: u32, video: bool) -> (Media, Session) {
    let (la, lb) = (
        media::local(n, video).await,
        media::local(n + 1, video).await,
    );
    let offer = if video {
        la.offer_sdp_with_video()
    } else {
        la.offer_sdp()
    };
    let parsed = webrtc_audio::WebRtcOffer::parse(&offer).unwrap();
    let answer = lb.answer_sdp_with(&parsed, video);
    let (theirs, ours) = media::call(la, lb, &offer, &answer).await;
    (Some(ours), theirs)
}

/// The other side's end of a new offer.
async fn new_peer() -> webrtc_audio::LocalAudio {
    webrtc_audio::LocalAudio::prepare(&Default::default())
        .await
        .unwrap()
}

/// The new offer `offer` answered, up to its new session connecting: that
/// step, and the SDP we answered with (`from_mixer`: Teams' mixer moving the
/// call to itself).
async fn answer_new_offer(
    server: &MockServer,
    session: &mut Media,
    offer: &str,
    from_mixer: bool,
) -> (Op<Media, bool>, String) {
    let event = json!({ "mediaNegotiation": {
        "callModalities": ["Audio"],
        "links": { "mediaAnswer": answer_link() },
        "mediaContent": { "blob": offer, "contentType": NEW_TYPE,
                          "newOffer": true, "fromMixer": from_mixer },
    } });
    let op = answer_renegotiation_op(
        &crate::auth::token_hosts::http_client(),
        &crate::calling::call_account::CallKey::of_store(),
        session,
        None,
        None,
        &event,
    );
    let next = match (op.send().await)(session) {
        Applied::Then(next) => next,
        Applied::Done(r) => panic!("no new session to start: {r:?}"),
    };
    let posted = server.requests_to(&answer_link());
    let sdp = posted.last().unwrap().json()["mediaAnswer"]["mediaContent"]["blob"]
        .as_str()
        .expect("an SDP answer")
        .to_string();
    (next, sdp)
}

/// The new session connects to `peer`, which took our answer `sdp`: what
/// applies it to the call, and the other side's session.
async fn connect(
    next: Op<Media, bool>,
    peer: webrtc_audio::LocalAudio,
    sdp: &str,
) -> (Apply<Media, bool>, Session) {
    let answer = webrtc_audio::WebRtcOffer::parse(sdp).expect("a DTLS-SRTP answer");
    let (apply, theirs) = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::join!(next.send(), Session::start_as_offerer(peer, answer))
    })
    .await
    .expect("the new media connects in time");
    (apply, theirs.expect("the other side's new media connects"))
}

fn done(applied: Applied<Media, bool>) -> Result<bool> {
    match applied {
        Applied::Done(r) => r,
        Applied::Then(_) => panic!("nothing more to send"),
    }
}

/// Whether two sessions' mute flags are one: the same session.
fn same(a: &std::sync::Arc<std::sync::atomic::AtomicBool>, session: &Media) -> bool {
    std::sync::Arc::ptr_eq(a, &session.as_ref().unwrap().mute_flag())
}

/// A new offer's session takes over as the call is when it has connected,
/// not as it was when the offer came: a mute, a hold or "Don't use audio"
/// set meanwhile holds in it, and an unmute meanwhile too. It answers later
/// re-offers, in the content type the new offer came in.
#[tokio::test]
async fn a_new_offers_media_takes_over_as_the_call_is_by_then() {
    let server = answering();
    // (muted, held, without audio) as the offer comes, then once the new
    // media has connected.
    let cases = [
        ((false, false, false), (true, false, false)),
        ((false, false, false), (false, true, false)),
        ((false, false, false), (false, false, true)),
        ((true, true, true), (false, false, false)),
    ];
    let set = |s: &Media, (muted, held, no_audio): (bool, bool, bool)| {
        let s = s.as_ref().unwrap();
        s.set_muted(muted);
        s.set_held(held);
        s.set_no_audio(no_audio);
    };
    for (n, (before, by_then)) in cases.into_iter().enumerate() {
        let (mut session, _first) = in_a_call(20 + 2 * n as u32, false).await;
        let old = session.as_ref().unwrap().mute_flag();
        set(&session, before);
        let peer = new_peer().await;
        let offer = peer.offer_sdp();
        let (next, sdp) = answer_new_offer(&server, &mut session, &offer, false).await;
        let (apply, _theirs) = connect(next, peer, &sdp).await;
        // Until it is applied the call keeps its media.
        assert!(same(&old, &session), "case {n}");
        set(&session, by_then);
        assert!(!done(apply(&mut session)).unwrap(), "case {n}: not held");
        assert!(
            !same(&old, &session),
            "case {n}: the new session is the call's"
        );
        let s = session.as_ref().unwrap();
        assert_eq!(
            (s.is_muted(), s.is_held(), s.is_no_audio()),
            by_then,
            "case {n}"
        );
        assert_eq!(s.offer_content_type(), NEW_TYPE, "case {n}");
        assert!(
            !s.is_e2ee() && !s.is_meeting() && !s.camera_on(),
            "case {n}"
        );
        // Its answer is kept: the next re-offer is answered from it.
        let again = s.answer_reoffer(&offer).unwrap();
        let ufrag = |sdp: &str| {
            let l = sdp.lines().find(|l| l.starts_with("a=ice-ufrag:"));
            l.expect("ICE credentials").to_string()
        };
        assert_eq!(ufrag(&again), ufrag(&sdp), "case {n}");
    }
}

/// While the new session connects, before it is the call's, a muted call
/// stays silent in it: the other side never hears the microphone.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_muted_calls_new_media_is_silent_before_it_takes_over() {
    let server = answering();
    let (mut session, _first) = in_a_call(30, false).await;
    session.as_ref().unwrap().set_muted(true);
    let peer = new_peer().await;
    let offer = peer.offer_sdp();
    let (next, sdp) = answer_new_offer(&server, &mut session, &offer, false).await;
    // (Which end takes which devices depends on who connects first; the
    // same tone goes into both microphones, and only one end may hear it.)
    let ends = [media::give_devices(), media::give_devices()];
    let (apply, _theirs) = connect(next, peer, &sdp).await;
    let mut loud = [0, 0];
    for n in 0..500 {
        for (end, heard) in ends.iter().zip(&mut loud) {
            end.mic.send(media::tone(n)).unwrap();
            *heard += end
                .speaker
                .try_iter()
                .filter(|f| media::rms(f) > 1000.0)
                .count();
        }
        if loud.iter().any(|&l| l >= 25) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    loud.sort_unstable();
    assert!(loud[1] >= 25, "we hear the other side: {loud:?}");
    assert_eq!(loud[0], 0, "the other side heard a muted call: {loud:?}");
    done(apply(&mut session)).unwrap();
    assert!(session.as_ref().unwrap().is_muted());
}

/// The new offer itself may hold us (its audio sendonly) and the answer
/// agree on end-to-end encryption: the step says we're held, and the new
/// session knows both. A call whose media ended meanwhile gets the new one.
#[tokio::test]
async fn a_new_offer_that_holds_us_or_is_encrypted_is_known_to_its_media() {
    let server = answering();
    let (mut session, _first) = in_a_call(32, false).await;
    let peer = new_peer().await;
    let offer = peer.offer_sdp().replace("a=sendrecv", "a=sendonly");
    let mut r = reoffer(json!({}), false, "");
    (r.offer, r.new_offer, r.reanswer) = (offer, true, None);
    let http = crate::auth::token_hosts::http_client();
    let mut sent = send_reanswer(&http, &Default::default(), "test-skype", r)
        .await
        .unwrap();
    // (Encrypted as with the End-to-end encrypted calls setting on, which
    // is the whole process's: only this answer says so.)
    let sdp = sent.0.clone();
    sent.0 = format!("{sdp}{}\r\n", webrtc_audio::E2EE_ATTRIBUTE);
    let Applied::Then(next) = apply_reanswer(&mut session, Ok(sent)) else {
        panic!("a new session to start");
    };
    let (apply, _theirs) = connect(next, peer, &sdp).await;
    assert!(done(apply(&mut session)).unwrap(), "held by the other side");
    let s = session.as_ref().unwrap();
    assert!(s.is_held_by_peer());
    assert!(!s.is_held(), "their hold isn't ours");
    assert!(s.is_e2ee());

    let peer = new_peer().await;
    let (next, sdp) = answer_new_offer(&server, &mut session, &peer.offer_sdp(), false).await;
    let (apply, _theirs) = connect(next, peer, &sdp).await;
    session = None;
    assert!(!done(apply(&mut session)).unwrap());
    let s = session.as_ref().expect("the new media is the call's");
    assert!(!s.is_muted() && !s.is_held() && !s.is_no_audio());
    assert!(!s.is_held_by_peer() && !s.is_e2ee());
}

/// A re-offer that isn't new leaves the call the media it has: its content
/// type is noted for our own offers, and the step says whether the other
/// side holds us.
#[tokio::test]
async fn a_re_offer_that_isnt_new_leaves_the_call_its_media() {
    let (mut session, _theirs) = in_a_call(36, false).await;
    let old = session.as_ref().unwrap().mute_flag();
    assert_ne!(session.as_ref().unwrap().offer_content_type(), NEW_TYPE);
    for held in [false, true] {
        session.as_ref().unwrap().set_held_by_peer(held);
        let sent: SentReanswer = (
            "v=0".into(),
            None,
            "v=0 theirs".into(),
            Some(NEW_TYPE.into()),
        );
        assert_eq!(done(apply_reanswer(&mut session, Ok(sent))).unwrap(), held);
        assert!(same(&old, &session));
        assert_eq!(session.as_ref().unwrap().offer_content_type(), NEW_TYPE);
    }
}

/// The call's media ended while our answer to a new offer was on its way:
/// the new session starts and is the call's, neither muted nor held.
#[tokio::test]
async fn a_new_offers_media_is_the_calls_when_its_own_ended_meanwhile() {
    let _server = answering();
    let peer = new_peer().await;
    let mut r = reoffer(json!({}), false, "");
    (r.offer, r.new_offer, r.reanswer) = (peer.offer_sdp(), true, None);
    let http = crate::auth::token_hosts::http_client();
    let sent = send_reanswer(&http, &Default::default(), "test-skype", r)
        .await
        .unwrap();
    let sdp = sent.0.clone();
    let mut session = None;
    let Applied::Then(next) = apply_reanswer(&mut session, Ok(sent)) else {
        panic!("a new session to start");
    };
    let (apply, _theirs) = connect(next, peer, &sdp).await;
    assert!(!done(apply(&mut session)).unwrap());
    let s = session.as_ref().expect("the call's media");
    assert!(!s.is_muted() && !s.is_held() && !s.is_no_audio());
}

/// Media that isn't the offer's (another DTLS certificate than the one it
/// names) doesn't take over: the step fails and the call keeps the media it
/// had, as it was.
#[tokio::test]
async fn new_media_that_isnt_the_offers_leaves_the_call_its_old_one() {
    let server = answering();
    let (mut session, _first) = in_a_call(34, false).await;
    let old = session.as_ref().unwrap().mute_flag();
    session.as_ref().unwrap().set_muted(true);
    let peer = new_peer().await;
    let other = webrtc_audio::DtlsIdentity::generate().unwrap().fingerprint;
    let offer = peer.offer_sdp().replace(&peer.identity.fingerprint, &other);
    let (next, sdp) = answer_new_offer(&server, &mut session, &offer, false).await;
    let answer = webrtc_audio::WebRtcOffer::parse(&sdp).unwrap();
    let theirs = tokio::spawn(Session::start_as_offerer(peer, answer));
    let apply = tokio::time::timeout(std::time::Duration::from_secs(30), next.send())
        .await
        .expect("over in time");
    let e = done(apply(&mut session)).unwrap_err();
    assert!(
        format!("{e:#}").contains("does not match the SDP fingerprint"),
        "{e:#}"
    );
    assert!(same(&old, &session), "the old session is still the call's");
    let s = session.as_ref().unwrap();
    assert!(s.is_muted());
    assert_ne!(s.offer_content_type(), NEW_TYPE);
    theirs.abort();
}

/// Our camera goes on from the new session, on the same device; turned off
/// while that connected, it stays off; and a new offer without video moves
/// the call all the same, without the camera.
#[cfg(feature = "video")]
#[tokio::test]
async fn our_camera_goes_on_from_the_new_offers_media() {
    use crate::calling::camera::AVATAR_DEVICE;
    let server = answering();
    // (video in the new offer, camera turned off meanwhile, on after)
    let cases = [
        (true, false, true),
        (true, true, false),
        (false, false, false),
    ];
    for (n, (video, turned_off, on)) in cases.into_iter().enumerate() {
        let (mut session, _first) = in_a_call(40 + 2 * n as u32, true).await;
        let old = session.as_ref().unwrap().mute_flag();
        // (The avatar camera: pictures made here, no device.)
        let camera = Some(AVATAR_DEVICE.to_string());
        let s = session.as_mut().unwrap();
        s.set_camera(true, camera.clone()).unwrap();
        let mut peer = new_peer().await;
        peer.receive_video = video;
        let offer = if video {
            peer.offer_sdp_with_video()
        } else {
            peer.offer_sdp()
        };
        let (next, sdp) = answer_new_offer(&server, &mut session, &offer, false).await;
        let (apply, _theirs) = connect(next, peer, &sdp).await;
        if turned_off {
            session.as_mut().unwrap().set_camera(false, None).unwrap();
        }
        done(apply(&mut session)).unwrap();
        assert!(!same(&old, &session), "case {n}: moved");
        let s = session.as_ref().unwrap();
        assert_eq!(s.camera_on(), on, "case {n}");
        if on {
            assert_eq!(s.camera_device(), camera, "case {n}");
        }
    }
}

/// A meeting processor's move: the new session is a meeting's, and names
/// our lines by the processor's own mids from then on.
#[tokio::test]
async fn a_processors_move_leaves_a_meetings_media_on_its_mids() {
    let server = answering();
    let (mut session, _first) = in_a_call(50, false).await;
    let mut peer = new_peer().await;
    (peer.meeting, peer.receive_video) = (true, true);
    // Our own meeting offer, numbered and named as a processor's is.
    let offer: String = peer
        .offer_sdp_meeting()
        .lines()
        .map(|l| match l.strip_prefix("a=mid:") {
            Some(mid) => format!("a=mid:p{mid}\r\na=x-source-streamid:7\r\n"),
            None if l.starts_with("a=group:BUNDLE") => l.replace(' ', " p") + "\r\n",
            None => format!("{l}\r\n"),
        })
        .collect();
    let (next, sdp) = answer_new_offer(&server, &mut session, &offer, true).await;
    assert!(sdp.contains("a=mid:p0\r\n"), "{sdp}");
    let (apply, _theirs) = connect(next, peer, &sdp.replace("a=mid:p", "a=mid:")).await;
    done(apply(&mut session)).unwrap();
    let s = session.as_ref().unwrap();
    assert!(s.is_meeting());
    assert_eq!(
        (s.wire_mid("0"), s.wire_mid("12")),
        ("p0".into(), "p12".into())
    );
}
