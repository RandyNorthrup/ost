// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Incoming calls against the local HTTPS test server: what each call
//! controller request sends, and what the answers leave in the call.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

/// A call controller (an allowed Teams service host).
const CC: &str = "https://cc-uswe-01.cc.skype.com/cc/v1";
/// Our Trouter socket's callback base.
const SURL: &str = "https://pub-ent-uswe-01-t.trouter.teams.microsoft.com/v4/f/abc/";
const TARGET: &str = "8:orgid:4287e791-1b98-4963-8b94-281c50472683";

fn cc(path: &str) -> String {
    format!("{CC}/{path}")
}

fn me() -> LocalParticipant {
    LocalParticipant {
        id: "8:orgid:me".into(),
        display_name: "Test User".into(),
        endpoint_id: "ep-1".into(),
        participant_id: "pid-1".into(),
        trouter_surl: SURL.into(),
        call_tag: None,
        callback_epid: None,
        given: Default::default(),
    }
}

fn cb(path: &str) -> String {
    signaling::trouter_callback(SURL, "ep-1", path)
}

/// Call auth over the test server's client (start the server first).
fn auth() -> CallAuth {
    CallAuth {
        http: crate::auth::token_hosts::http_client(),
        skype_token: crate::auth::StoredToken::new("test-skype".into(), Some(3600)),
    }
}

fn notification(v: serde_json::Value) -> CallNotification {
    serde_json::from_value(v).unwrap()
}

/// A legacy invitation from Ada with the given media.
fn legacy(media: Option<&str>) -> serde_json::Value {
    let mut v = json!({
        "callInvitation": {
            "callModalities": ["Audio"],
            "links": {
                "acceptance": cc("accept"),
                "end": cc("end"),
                "mediaAnswer": cc("answer"),
            },
        },
        "participants": { "from": { "id": "8:orgid:abc", "displayName": "Ada", "tenantId": "t-ada" } },
        "debugContent": { "callId": "call-9" },
    });
    if let Some(blob) = media {
        v["callInvitation"]["mediaContent"] =
            json!({ "blob": blob, "contentType": "application/sdp" });
    }
    v
}

/// An answered call with no media.
fn active(n: CallNotification, me: Option<LocalParticipant>) -> ActiveCall {
    ActiveCall {
        _open: crate::calling::open_calls::OpenCall::begin(),
        notification: n,
        call_leg: None,
        keep_alive: None,
        links: Default::default(),
        audio: None,
        sdes_mic: Default::default(),
        webrtc: None,
        video: None,
        started: Instant::now(),
        me,
        hold_link: None,
        resume_link: None,
        transfer_link: None,
        renegotiation_link: None,
        remote_legs: Default::default(),
        joined_content: Default::default(),
        media_descriptions: None,
        tags: Default::default(),
        recorder: Default::default(),
        invited: Vec::new(),
        recording_consent: Default::default(),
        state_seq: 0,
        hand: None,
        ops: Default::default(),
        endpoint_state: None,
        server_muted: Default::default(),
        unmute_link: None,
        updates: Default::default(),
        capability: None,
        key: crate::calling::call_account::CallKey::for_tests("test-skype"),
    }
    .with_conversation()
}

/// A meeting we were invited into: the attach's join answer with its
/// conversation links, organizer and recorder.
fn meeting_call() -> ActiveCall {
    let mut n = notification(legacy(None));
    n.conversation = Some(json!({
        "links": {
            "updateEndpointMetadata": cc("meta"),
            "addParticipant": cc("add"),
            "addParticipantAndModality": cc("addmod"),
            "removeParticipant": cc("remove"),
            "evil": "https://evil.example/x",
        },
        "meetingInfo": { "organizerId": "org-1", "tenantId": "ten-1" },
        "meetingDetails": { "threadId": "19:meeting_x@thread.v2" },
        "roster": { "participants": {
            "28:bdd75849-e0a6-4cce-8fc1-d7c0d4da43e5": { "endpoints": { "e": {
                "endpointMetadata": {
                    "commandUrl": cc("recorder"),
                    "processingModes": { "closedCaptions": { "state": "Active", "userId": "u" } }
                }
            } } }
        } },
    }));
    n.meeting_details =
        Some(json!({ "title": "Weekly", "iCalUid": "ical-1", "threadId": "19:other@thread.v2" }));
    active(n, Some(me()))
}

fn sdes_offer() -> String {
    use base64::Engine;
    let key = base64::engine::general_purpose::STANDARD.encode([7u8; 30]);
    format!(
        "v=0\r\no=- 1 1 IN IP4 10.0.0.1\r\ns=-\r\nc=IN IP4 10.0.0.1\r\nt=0 0\r\nm=audio 5000 RTP/SAVP 0\r\na=ice-ufrag:abcd\r\na=ice-pwd:0123456789012345678901\r\na=crypto:1 AES_CM_128_HMAC_SHA1_80 inline:{key}\r\na=rtpmap:0 PCMU/8000\r\n"
    )
}

#[tokio::test]
async fn a_legacy_call_is_answered_accepted_and_hung_up_in_order() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("answer"), 200, json!({}));
    server.json("POST", &cc("accept"), 200, json!({}));
    server.json("POST", &cc("end"), 200, json!({}));
    let call = IncomingCall::parse(&legacy(Some(&sdes_offer())).to_string()).unwrap();
    let active = auth().answer(call, false, true).await.unwrap();
    // A non-forked (v1) invitation is answered as Teams answers every call
    // (calling-pluginless qV): its media answer and acceptance carry our
    // callbacks under the call's tag, so its events come back tagged
    // (TASK-0661).
    let tag = super::call_tag_of("call-9").unwrap();
    assert_eq!(active.call_tag(), Some(tag.as_str()));
    for path in ["answer", "accept"] {
        let body = server.requests_to(&cc(path))[0].json().to_string();
        assert!(
            body.contains(&format!("/x{tag}/callAgent/ep-1/")),
            "{path}: {body}"
        );
    }

    // A legacy (SDES) answer offers its sockets' host candidates only: no
    // relay token is fetched for it (WebRTC calls gather Teams' relays,
    // super::relays).
    assert!(
        server
            .requests_to(crate::calling::relays::TOKEN_URL)
            .is_empty()
    );

    let answer = &server.requests_to(&cc("answer"))[0];
    assert_eq!(answer.header("x-skypetoken"), Some("test-skype"));
    let body = answer.json();
    assert_eq!(
        body["mediaAnswer"]["mediaContent"]["contentType"],
        "application/sdp"
    );
    assert_eq!(body["mediaAnswer"]["sender"]["endpointId"], "ep-1");
    let sdp = body["mediaAnswer"]["mediaContent"]["blob"]
        .as_str()
        .unwrap();
    assert!(sdp.contains("a=crypto:"), "{sdp}");
    // The audio line names the port of a socket bound for it (port 0
    // would refuse the stream), and its host candidate the same port.
    let port: u16 = sdp
        .lines()
        .find_map(|l| l.strip_prefix("m=audio "))
        .and_then(|l| l.split(' ').next())
        .and_then(|p| p.parse().ok())
        .expect("an audio line");
    assert_ne!(port, 0, "{sdp}");
    assert!(
        sdp.lines()
            .any(|l| l.starts_with("a=candidate:") && l.contains(&format!(" {port} typ host"))),
        "{sdp}"
    );
    let accept = server.requests_to(&cc("accept"))[0].json();
    let acceptance = &accept["callAcceptance"];
    assert_eq!(acceptance["acceptedCallModalities"], json!(["Audio"]));
    assert_eq!(
        acceptance["acceptedBy"]["id"],
        format!("8:orgid:{}", crate::test_support::ME_OID)
    );
    assert_eq!(acceptance["acceptedBy"]["endpointId"], "ep-1");
    // (Teams' acceptance says nothing of the microphone: qV has no
    // endpointMetadata.)
    assert!(accept.get("endpointMetadata").is_none(), "{accept}");
    // The media answer goes before the acceptance.
    let order: Vec<String> = server
        .requests()
        .into_iter()
        .filter(|r| r.url.starts_with(CC))
        .map(|r| r.path())
        .collect();
    assert_eq!(order, ["/cc/v1/answer", "/cc/v1/accept"]);

    // No candidate to reach: no audio, and nothing that needs media works.
    assert!(!active.has_audio());
    assert_eq!(active.peer_id().as_deref(), Some("8:orgid:abc"));
    assert_eq!(active.call_id().as_deref(), Some("call-9"));
    assert!(!active.is_muted());
    active.set_muted(true);
    active.set_held(true);
    assert!(!active.is_held() && !active.is_held_by_peer() && !active.is_e2ee());
    assert!(active.e2ee_numbers().is_empty());
    assert!(!active.can_dtmf() && !active.can_share() && !active.can_reoffer());
    assert!(!active.describes_media() && !active.reoffer_pending());
    assert!(!active.is_sharing() && !active.share_ended() && !active.can_send_video());
    assert!(active.media_descriptions_request().is_none());
    assert!(active.show_videos(&[(1, 2)]).is_empty());
    active.show_share(Some(1));
    active.control_video(1, "x");
    active.supersede_media();
    active.cancel_reoffer();
    assert_eq!(active.data_source_id(), None);
    assert!(!active.screen_control(super::super::meeting_media::ControlCommand::Request));
    assert_eq!(
        active.network_strength(),
        super::super::network_quality::Strength::Good
    );
    assert!(active.audio_stats().await.is_none());
    assert!(active.video_stats().await.is_none());
    assert!(active.send_dtmf('1').is_err());
    assert!(active.started().elapsed() < std::time::Duration::from_secs(60));
    assert!(!active.in_meeting_conversation());

    auth().hang_up(active).await.unwrap();
    let end = server.requests_to(&cc("end"));
    assert_eq!(end.len(), 1);
    assert_eq!(end[0].header("x-skypetoken"), Some("test-skype"));
}

#[tokio::test]
async fn an_active_call_without_media_refuses_media_changes() {
    let server = MockServer::start();
    server.sign_in();
    let mut call = active(notification(legacy(None)), None);
    let a = auth();
    let e = call
        .offer_media(&a, webrtc_audio::Reoffer::Camera(true))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("needs a Teams call"), "{e}");
    assert!(call.take_reoffer_answer("v=0").is_err());
    assert!(call.set_camera(true, None).is_err());
    call.stop_share();
    // A re-offer event needs its negotiation, SDP, answer link and media.
    for (event, why) in [
        (json!({ "body": {} }), "Not a renegotiation"),
        (json!({ "body": { "mediaNegotiation": {} } }), "without SDP"),
        (
            json!({ "mediaNegotiation": { "mediaContent": { "blob": "v=0" } } }),
            "without a mediaAnswer link",
        ),
        (
            json!({ "body": { "mediaNegotiation": { "mediaContent": { "blob": "v=0" }, "links": { "mediaAnswer": cc("ma") } } } }),
            "No WebRTC media",
        ),
    ] {
        let e = call.answer_renegotiation(&a, &event).await.unwrap_err();
        assert!(e.to_string().contains(why), "{e}");
    }
    let mut with_me = active(notification(legacy(None)), Some(me()));
    let e = with_me
        .offer_media(&a, webrtc_audio::Reoffer::Camera(true))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("can't renegotiate"), "{e}");
    with_me.renegotiation_link = Some(cc("reneg"));
    let e = with_me
        .offer_media(&a, webrtc_audio::Reoffer::Camera(true))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("No media to change"), "{e}");
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn answering_without_media_accepts_as_teams_does() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("accept"), 200, json!({}));
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let active = answer(
        &crate::auth::token_hosts::http_client(),
        "test-skype",
        call,
        true,
        false,
    )
    .await
    .unwrap();
    assert!(!active.has_audio());
    let accept = server.requests_to(&cc("accept"));
    assert_eq!(
        accept[0].json()["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio", "Video"])
    );
    // Answered muted: Teams' acceptance is the same (calling-pluginless qV
    // sends no microphone state; the v1 form's endpointMetadata is gone).
    assert!(
        accept[0].json().get("endpointMetadata").is_none(),
        "{}",
        accept[0].json()
    );
    assert!(server.requests_to(&cc("answer")).is_empty());

    // A refused acceptance fails the answer.
    server.json("POST", &cc("accept"), 500, json!({}));
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let e = auth().answer(call, false, true).await.err().unwrap();
    assert!(format!("{e:#}").contains("Call acceptance failed"), "{e:#}");
    assert!(!crate::calling::signaling::answer_refused_as_taken(&e));
    // Taken by another device first (412): the answer says so.
    server.json("POST", &cc("accept"), 412, json!({}));
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let e = auth().answer(call, false, true).await.err().unwrap();
    assert!(
        crate::calling::signaling::answer_refused_as_taken(&e),
        "{e:#}"
    );
}

/// A call answered with a Skype token renewed for the answer keeps that
/// token as its own: with another account signed in afterwards, its
/// requests (the keep-alive and the hang-up go with the same key) carry
/// the renewed token, not the invitation's lapsed one (Codex on #1052).
#[tokio::test]
async fn a_call_answered_with_a_renewed_token_keeps_it_as_its_own() {
    use crate::auth::oauth::net_tests::{ONE_AT_A_TIME, WORK_TOKEN, token_endpoint};
    let _one = ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    let _ep = Endpoint::set();
    server.json(
        "POST",
        "https://teams.microsoft.com/api/authsvc/v1.0/authz",
        200,
        json!({"tokens": {"skypeToken": "renewed-skype", "expiresIn": 86399}}),
    );
    token_endpoint(&server, WORK_TOKEN);
    server.json("POST", &cc("accept"), 200, json!({}));
    server.json("POST", &cc("end"), 200, json!({}));
    let mut lapsed = crate::test_support::signed_in_config();
    lapsed.set_skype_token("lapsed-skype".into(), Some(0));
    server.sign_in_with(lapsed);
    // Rung while the stored token had lapsed: its own is that one.
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let a = CallAuth::load(call.key()).await.unwrap();
    assert_eq!(a.skype_token.token, "renewed-skype");
    let active = a.answer(call, false, true).await.unwrap();
    // Another account signs in.
    let mut other = crate::test_support::signed_in_config();
    let tenant = other.tenant_id();
    other.set_identity(crate::identity::AccountIdentity::work(
        "0000000b-0000-0000-0000-00000000000b",
        tenant,
        None,
        None,
    ));
    other.set_skype_token("other-skype".into(), Some(3600));
    crate::config::test_config::set(Some(other));
    assert!(!active.key().is_the_store());
    assert_eq!(
        active.key().skype_token().await.as_deref(),
        Some("renewed-skype")
    );
    let a = CallAuth::load(active.key()).await.unwrap();
    a.hang_up(active).await.unwrap();
    let end = server.requests_to(&cc("end"));
    assert_eq!(end.len(), 1);
    assert_eq!(end[0].header("x-skypetoken"), Some("renewed-skype"));
}

/// A call answered before the push channel has connected (OST just
/// started, or its socket reconnecting) waits for it and is answered once
/// it's there, with its callbacks; with none in time the answer fails,
/// nothing sent, and only then (TASK-0803).
#[tokio::test]
async fn an_answer_waits_for_the_push_channel() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("accept"), 200, json!({}));
    let wait = std::time::Duration::from_millis(50);
    // (None on this thread, whatever another test published meanwhile.)
    crate::trouter::test_endpoint::set(None);
    crate::trouter::test_endpoint::set_wait(Some(wait));
    let started = std::time::Instant::now();
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let e = auth().answer(call, false, true).await.err().unwrap();
    crate::trouter::test_endpoint::set_wait(None);
    assert_eq!(e.to_string(), "Push channel didn't connect in time");
    assert!(started.elapsed() >= wait);
    assert!(server.requests().is_empty());
    // The push channel connects while the answer waits.
    let connects = tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        Endpoint::set()
    });
    let started = std::time::Instant::now();
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let active = auth().answer(call, false, true).await.unwrap();
    let _ep = connects.await.unwrap();
    assert!(started.elapsed() >= std::time::Duration::from_millis(100));
    assert!(!active.has_audio());
    let accept = server.requests_to(&cc("accept"));
    assert_eq!(accept.len(), 1);
    let body = accept[0].json().to_string();
    let tag = super::call_tag_of("call-9").unwrap();
    let ours = format!("{}/x{tag}/callAgent/ep-1/", SURL.trim_end_matches('/'));
    assert!(body.contains(&ours), "{body}");
}

/// Leave while an answer waits for the push channel withdraws it: it
/// fails as a cancelled call, then, with nothing sent (TASK-0803). A
/// Leave that never comes changes nothing. The answer counts as a call to
/// be ended from its start until it is withdrawn or its call hung up
/// (TASK-1153).
#[tokio::test]
async fn leaving_an_answer_waiting_for_the_push_channel_withdraws_it() {
    let _here = crate::calling::open_calls::count_here();
    let open = crate::calling::open_calls::count();
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("accept"), 200, json!({}));
    let (leave, left) = tokio::sync::oneshot::channel::<()>();
    let answering = open.clone();
    let while_answered = tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        let calls = *answering.borrow();
        let _ = leave.send(());
        calls
    });
    let started = std::time::Instant::now();
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let e = auth()
        .answer_unless_left(call, false, true, left)
        .await
        .err()
        .unwrap();
    assert_eq!(e.to_string(), "Call cancelled");
    assert!(started.elapsed() >= std::time::Duration::from_millis(100));
    assert!(started.elapsed() < crate::trouter::ENDPOINT_WAIT);
    assert!(server.requests().is_empty());
    assert_eq!(while_answered.await.unwrap(), 1, "counted while answering");
    assert_eq!(*open.borrow(), 0, "withdrawn");
    let _ep = Endpoint::set();
    let (_leave, left) = tokio::sync::oneshot::channel::<()>();
    let call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    let active = auth()
        .answer_unless_left(call, false, true, left)
        .await
        .unwrap();
    assert_eq!(server.requests_to(&cc("accept")).len(), 1);
    assert_eq!(*open.borrow(), 1, "answered");
    drop(active);
    assert_eq!(*open.borrow(), 0);
}

#[tokio::test]
async fn an_unparsable_offer_is_logged_and_the_call_still_accepted() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("accept"), 200, json!({}));
    // No ICE credentials: not an offer we can answer.
    let call =
        IncomingCall::parse(&legacy(Some("v=0\r\nm=audio 1 RTP/AVP 0\r\n")).to_string()).unwrap();
    let active = auth().answer(call, false, true).await.unwrap();
    assert!(!active.has_audio());
    assert!(server.requests_to(&cc("answer")).is_empty());
    assert_eq!(server.requests_to(&cc("accept")).len(), 1);
    // A refused media answer fails the answer: the call isn't accepted
    // (it would connect with no media).
    server.json("POST", &cc("answer"), 500, json!({}));
    let call = IncomingCall::parse(&legacy(Some(&sdes_offer())).to_string()).unwrap();
    let e = auth()
        .answer(call, false, true)
        .await
        .err()
        .expect("the answer fails");
    assert!(format!("{e:#}").contains("Media answer failed"), "{e:#}");
    assert_eq!(server.requests_to(&cc("answer")).len(), 1);
    assert_eq!(server.requests_to(&cc("accept")).len(), 1);
}

#[tokio::test]
async fn a_call_whose_media_failed_is_hung_up_and_the_answer_fails() {
    let server = MockServer::start();
    server.sign_in();
    server.json("DELETE", &cc("leg"), 200, json!({}));
    let mut call = active(notification(legacy(None)), Some(me()));
    call.call_leg = Some(cc("leg"));
    let http = crate::auth::token_hosts::http_client();
    let e = end_if_media_failed(
        call,
        Some(anyhow::anyhow!(
            "DTLS: the certificate doesn't match the fingerprint"
        )),
        &http,
        "test-skype",
    )
    .await
    .err()
    .expect("the answer fails");
    let text = format!("{e:#}");
    assert!(
        text.contains("media couldn't connect") && text.contains("fingerprint"),
        "{text}"
    );
    // The leg is ended for the other side, not left connected.
    let leg = server.requests_to(&cc("leg"));
    assert_eq!(leg.len(), 1);
    assert_eq!(leg[0].method, "DELETE");
    // Media that connected: the call as it is.
    let call = active(notification(legacy(None)), Some(me()));
    assert!(
        end_if_media_failed(call, None, &http, "test-skype")
            .await
            .is_ok()
    );
    assert_eq!(server.requests_to(&cc("leg")).len(), 1);
}

#[tokio::test]
async fn an_invitation_with_nothing_to_answer_is_refused() {
    let server = MockServer::start();
    let call = IncomingCall {
        invite_key: InviteKey::fresh(),
        notification: None,
        forked: None,
        attached: None,
        news: Default::default(),
        group_thread: None,
        context: Default::default(),
        key: Default::default(),
    };
    let e = auth()
        .answer(call.clone(), false, true)
        .await
        .err()
        .unwrap();
    assert!(e.to_string().contains("Not a call invitation"), "{e}");
    // Declining it sends nothing.
    auth().decline(&call).await.unwrap();
    assert!(server.requests().is_empty());
}

fn forked() -> serde_json::Value {
    json!({
        "callNotification": {
            "from": { "id": "8:orgid:abc", "displayName": "Grace", "tenantId": "t-grace" },
            "to": { "participantId": "p-1" },
            "links": { "attach": cc("attach"), "reject": cc("reject") },
            "conversationType": "p2p",
        },
        "conversationInvitation": { "conversationController": cc("conv") },
        "debugContent": { "callId": "call-2", "ecsEtag": "etag-1" },
    })
}

#[tokio::test]
async fn a_forked_call_is_attached_with_our_callbacks_and_the_join() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({
            "callInvitation": {
                "callModalities": ["Audio"],
                "links": { "acceptance": cc("accept2"), "mediaAnswer": cc("ma2") },
                "invitationData": { "meetingInfo": { "organizerId": "o", "tenantId": "t" } },
            },
            "participants": { "from": { "id": "8:orgid:abc", "displayName": "Grace" } },
            "additionalActionResponses": [
                { "output": { "noLinks": true } },
                { "output": {
                    "links": { "updateEndpointMetadata": cc("meta") },
                    "meetingDetails": { "threadId": "19:m@thread.v2", "title": "Weekly" },
                    "roster": { "participants": { "8:orgid:abc": { "displayName": "Grace" } } },
                } },
            ],
        }),
    );
    let v = forked();
    let n = attach(&auth().http, "test-skype", &v, &me()).await.unwrap();
    let sent = server.requests_to(&cc("attach"));
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
    let body = sent[0].json();
    assert_eq!(body["attach"]["requireMediaContent"], true);
    assert_eq!(body["attach"]["links"]["end"], cb("call/end/"));
    assert_eq!(body["endpointCapabilities"], ENDPOINT_CAPABILITIES);
    assert_eq!(body["debugContent"]["ecsEtag"], "etag-1");
    let join = &body["additionalActions"][0];
    assert_eq!(join["name"], "join");
    assert_eq!(join["url"], cc("conv"));
    assert_eq!(join["waitForResponse"], true);
    assert_eq!(join["input"]["participants"]["from"]["id"], "8:orgid:me");
    assert_eq!(
        join["input"]["participants"]["from"]["participantId"],
        "pid-1"
    );
    assert_eq!(
        join["input"]["conversationRequest"]["links"]["conversationEnd"],
        cb("conversation/conversationEnd/")
    );
    assert_eq!(
        join["input"]["conversationRequest"]["roster"]["rosterUpdate"],
        cb("conversation/rosterUpdate/")
    );
    // A work account names no application.
    assert!(body["attach"].get("applicationType").is_none());

    // The forked notification's reject link ends a call never set up.
    let links = n.call_invitation.as_ref().unwrap().links.as_ref().unwrap();
    assert_eq!(links.end.as_deref(), Some(cc("reject").as_str()));
    assert_eq!(links.acceptance.as_deref(), Some(cc("accept2").as_str()));
    assert_eq!(n.meeting_details.as_ref().unwrap()["title"], "Weekly");
    assert!(n.initial_roster.as_ref().unwrap()["8:orgid:abc"].is_object());
    assert_eq!(
        n.conversation.as_ref().unwrap()["links"]["updateEndpointMetadata"],
        cc("meta")
    );
    assert_eq!(
        n.debug_content.as_ref().unwrap().call_id.as_deref(),
        Some("call-2")
    );

    // The ringing call now knows what the attach said.
    let mut call = IncomingCall::parse(&v.to_string()).unwrap();
    assert!(call.invitation_data().is_none());
    assert!(call.meeting_details().is_none());
    assert!(call.initial_roster_event().is_none());
    call.attached = Some(n);
    assert_eq!(
        call.invitation_data().unwrap()["meetingInfo"]["organizerId"],
        "o"
    );
    assert_eq!(
        call.meeting_details().unwrap()["threadId"],
        "19:m@thread.v2"
    );
    let roster = call.initial_roster_event().unwrap();
    assert_eq!(roster["callAgentPath"], "conversation/rosterUpdate/");
    assert_eq!(roster["body"]["type"], "Delta");
    assert!(roster["body"]["participants"]["8:orgid:abc"].is_object());
    assert_eq!(call.caller_tenant().as_deref(), Some("t-grace"));
    assert!(!call.is_conference());
    assert!(!call.has_video());
    assert_eq!(call.thread_id(), None);
    // Answering reuses it: no second attach (it fails without our Trouter
    // socket first, before any request).
    assert_eq!(server.requests_to(&cc("attach")).len(), 1);
}

/// Called into a running meeting (its own chat's thread, or a channel
/// meeting's @thread.tacv2): as Teams' callee does, the invitation is
/// attached, joining its conversation controller, and answered as a call
/// is, never as a group chat's call.
#[tokio::test]
async fn an_invitation_into_a_meeting_is_attached_joining_its_conversation() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({
            "callInvitation": { "links": { "acceptance": cc("accept2"), "mediaAnswer": cc("ma2") } },
            "participants": { "from": { "id": "8:orgid:abc", "displayName": "Grace" } },
        }),
    );
    for thread in ["19:meeting_Zm9vYmFy@thread.v2", "19:abc123@thread.tacv2"] {
        let mut v = forked();
        v["callNotification"]["conversationType"] = json!("groupCall");
        v["conversationInvitation"]["isMultiParty"] = json!(true);
        v["groupChat"] = json!({ "threadId": thread, "messageId": null });
        let call = IncomingCall::parse(&v.to_string()).unwrap();
        assert_eq!(call.group_thread(), None, "{thread}");
        assert_eq!(call.meeting_thread().as_deref(), Some(thread));
        attach(&auth().http, "test-skype", &v, &me()).await.unwrap();
        let body = server.requests_to(&cc("attach")).last().unwrap().json();
        let join = &body["additionalActions"][0];
        assert_eq!(join["name"], "join");
        assert_eq!(join["url"], cc("conv"));
    }
    assert_eq!(server.requests_to(&cc("attach")).len(), 2);
}

/// The invitation into a meeting whose attach answers what `server` was told
/// last, its media an offer we could answer.
fn into_meeting() -> serde_json::Value {
    let mut v = forked();
    v["callNotification"]["conversationType"] = json!("groupCall");
    v["conversationInvitation"]["isMultiParty"] = json!(true);
    v["groupChat"] =
        json!({ "threadId": "19:meeting_Zm9vYmFy@thread.v2", "messageId": "1795503865770" });
    v
}

/// The attach's reply for [`into_meeting`], `said` of us by the meeting.
fn attached_into_meeting(said: serde_json::Value) -> serde_json::Value {
    let mut output = json!({
        "links": { "publishState": cc("publish") },
        "meetingDetails": { "meetingChatProperties": {
            "subject": "Weekly",
            "organizerId": "2716d134-5614-4856-a48d-2002edd9a570",
            "tenantId": "c9366c3e-ae7c-4c0d-97cc-33c4ad1c5e66",
        } },
    });
    for (k, v) in said.as_object().unwrap() {
        output[k] = v.clone();
    }
    json!({
        "callInvitation": {
            "links": { "acceptance": cc("accept-m"), "mediaAnswer": cc("answer-m") },
            "mediaContent": legacy(Some(&sdes_offer()))["callInvitation"]["mediaContent"],
        },
        "additionalActionResponses": [{ "output": output }],
    })
}

/// Codex's security review on #1131: a meeting that asks before it lets
/// anyone in (its pre-meeting consent, a CAPTCHA) and calls us in isn't
/// answered, with or without video, attached at the answer or while it rang:
/// no media answer, no acceptance, its invitation declined once, and the
/// meeting's own Join page named, where the question is asked. Agreed there,
/// one join carries it. One that asks nothing is answered as before.
#[tokio::test]
async fn a_meeting_that_asks_before_joining_isnt_answered_but_joined() {
    use super::super::join_checks::{AskedFirst, JoinAnswers, apply_join_answers};
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    for (method, path) in [
        ("DELETE", "reject"),
        ("POST", "answer-m"),
        ("POST", "accept-m"),
    ] {
        server.json(method, &cc(path), 200, json!({}));
    }
    let sent = |path: &str| server.requests_to(&cc(path)).len();
    let title = json!({ "consentTitle": "House rules", "consentContent": "Be kind." });
    let consent = json!({ "selfParticipant": { "enforceConsentToJoin": true, "preMeetingConsentInfo": title } });
    let captcha = json!({ "selfParticipant": { "enableCaptcha": true } });
    let both =
        json!({ "selfParticipant": { "enforceConsentToJoin": true, "enableCaptcha": true } });
    // (The roster in the answer names it too, in our own entry.)
    let listed = |who: &str| {
        let mut people = json!({});
        people[who] = json!({ "enableCaptcha": true });
        json!({ "roster": { "participants": people } })
    };
    let ours = listed(&format!("8:orgid:{}", crate::test_support::ME_OID));
    let mut declined = 0;
    for (said, reason) in [
        (&consent, "consentRequired"),
        (&captcha, "captchaRequired"),
        (&both, "consentRequired"),
        (&ours, "captchaRequired"),
    ] {
        server.json(
            "POST",
            &cc("attach"),
            200,
            attached_into_meeting(said.clone()),
        );
        for (rang, video) in [(false, true), (false, false), (true, true)] {
            let mut call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
            if rang {
                auth().probe_video(&mut call).await;
                assert!(call.attached.is_some());
            }
            let e = auth()
                .answer(call, video, true)
                .await
                .err()
                .unwrap_or_else(|| panic!("answered without the question: {said}"));
            declined += 1;
            let asked = AskedFirst::of(&e).expect("why it wasn't answered");
            assert_eq!(asked.reason(), reason);
            assert_eq!(asked.title, "Weekly");
            let page = super::super::outgoing::MeetingLink::parse_join(&asked.join_url)
                .expect("the meeting's link");
            assert_eq!(page.thread_id, "19:meeting_Zm9vYmFy@thread.v2");
            assert_eq!(page.message_id, "0");
            assert_eq!(
                page.organizer_id.as_deref(),
                Some("2716d134-5614-4856-a48d-2002edd9a570")
            );
            assert_eq!(
                page.tenant_id.as_deref(),
                Some("c9366c3e-ae7c-4c0d-97cc-33c4ad1c5e66")
            );
            // Nothing of ours went out but the decline.
            assert_eq!((sent("answer-m"), sent("accept-m")), (0, 0), "{said}");
            assert_eq!(sent("reject"), declined, "{said}");
            let body = server.requests_to(&cc("reject"))[0].json();
            assert_eq!(body["callEnd"]["code"], 603);
        }
    }
    assert_eq!(sent("publish"), 0, "nothing said as agreed");
    // Agreed on the Join page: one join of the meeting says so.
    let mut join = json!({ "conversationRequest": {} });
    let agreed = JoinAnswers {
        consent: true,
        ..Default::default()
    };
    apply_join_answers(&mut join, &agreed, 1);
    assert_eq!(join["publishedStates"][0]["stateType"], "consentToJoin");

    // Asked by an update while it rang, the attach saying nothing of it.
    server.json("POST", &cc("attach"), 200, attached_into_meeting(json!({})));
    let mut call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    auth().probe_video(&mut call).await;
    let update = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": consent });
    assert!(!call.news().note(&json!({ "body": {} }), "8:orgid:me"));
    assert!(call.news().note(&update, "8:orgid:me"));
    let e = auth().answer(call, false, true).await.err().unwrap();
    assert_eq!(AskedFirst::of(&e).unwrap().reason(), "consentRequired");
    assert_eq!((sent("answer-m"), sent("accept-m")), (0, 0));
    // The invitation can't be declined: still not answered.
    server.json("DELETE", &cc("reject"), 500, json!({}));
    server.json(
        "POST",
        &cc("attach"),
        200,
        attached_into_meeting(consent.clone()),
    );
    let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    let e = auth().answer(call, false, true).await.err().unwrap();
    assert!(AskedFirst::of(&e).is_some(), "{e:#}");
    assert_eq!((sent("answer-m"), sent("accept-m")), (0, 0));

    // Nothing asked (an explicit no included, or asked of somebody else):
    // answered, once.
    let declined = sent("reject");
    let no =
        json!({ "selfParticipant": { "enforceConsentToJoin": false, "enableCaptcha": false } });
    let others = listed("8:orgid:abc");
    for (n, said) in [json!({}), no, others].into_iter().enumerate() {
        server.json("POST", &cc("attach"), 200, attached_into_meeting(said));
        let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
        auth().answer(call, false, true).await.unwrap();
        assert_eq!(sent("accept-m"), n + 1);
        assert_eq!(sent("reject"), declined);
    }
}

/// Codex's security review on #1131: a protected meeting (Prevent screen
/// capture, a watermark on its video or shared screens) that calls us in
/// isn't answered, with or without video, attached at the answer or while it
/// rang: declined once, nothing of ours sent, and its Join page named with
/// Teams' alert for it. Its consent is asked there too. One that has the
/// protections off is answered.
#[tokio::test]
async fn a_protected_meeting_isnt_answered_but_shown_its_alert() {
    use super::super::join_checks::AskedFirst;
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    for (method, path) in [
        ("DELETE", "reject"),
        ("POST", "answer-m"),
        ("POST", "accept-m"),
    ] {
        server.json(method, &cc(path), 200, json!({}));
    }
    let sent = |path: &str| server.requests_to(&cc(path)).len();
    let details = |capability: serde_json::Value| json!({ "meetingCapability": capability });
    let marks = |video: bool, screens: bool| json!({ "waterMarkCapability": { "enabledForVideo": video, "enabledForVbss": screens } });
    let prevented = json!({ "preventScreenCapture": true });
    let (watermark, capture) = ("watermarkUnsupported", "preventScreenCaptureAudioOnly");
    let mut declined = 0;
    for (capability, alert) in [
        (marks(true, false), watermark),
        (marks(false, true), watermark),
        (prevented.clone(), capture),
    ] {
        let said = json!({ "meetingDetails": details(capability) });
        server.json(
            "POST",
            &cc("attach"),
            200,
            attached_into_meeting(said.clone()),
        );
        for (rang, video) in [(false, true), (false, false), (true, true)] {
            let mut call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
            if rang {
                auth().probe_video(&mut call).await;
                assert!(call.attached.is_some());
            }
            let e = auth()
                .answer(call, video, true)
                .await
                .err()
                .unwrap_or_else(|| panic!("answered without the alert: {said}"));
            declined += 1;
            let asked = AskedFirst::of(&e).expect("why it wasn't answered");
            assert_eq!((asked.alert, asked.reason()), (Some(alert), ""), "{said}");
            assert!(!asked.join_url.is_empty(), "{said}");
            assert_eq!((sent("answer-m"), sent("accept-m")), (0, 0), "{said}");
            assert_eq!(sent("reject"), declined, "{said}");
        }
    }
    // Its consent too: asked, with the alert.
    let said = json!({
        "meetingDetails": details(prevented),
        "selfParticipant": { "enforceConsentToJoin": true },
    });
    server.json("POST", &cc("attach"), 200, attached_into_meeting(said));
    let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    let e = auth().answer(call, false, true).await.err().unwrap();
    let asked = AskedFirst::of(&e).unwrap();
    assert_eq!(
        (asked.alert, asked.reason()),
        (Some(capture), "consentRequired")
    );
    // Turned on by an update while it rang.
    server.json("POST", &cc("attach"), 200, attached_into_meeting(json!({})));
    let mut call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    auth().probe_video(&mut call).await;
    let update = json!({
        "callAgentPath": "conversation/conversationUpdate/",
        "body": { "sequenceNumber": 2, "meetingDetails": details(marks(true, true)) },
    });
    assert!(call.news().note(&update, "8:orgid:me"));
    let e = auth().answer(call, false, true).await.err().unwrap();
    assert_eq!(AskedFirst::of(&e).unwrap().alert, Some(watermark));
    assert_eq!((sent("answer-m"), sent("accept-m")), (0, 0));

    let declined = sent("reject");
    let mut off = marks(false, false);
    off["preventScreenCapture"] = json!(false);
    let said = json!({ "meetingDetails": details(off) });
    server.json("POST", &cc("attach"), 200, attached_into_meeting(said));
    let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    let active = auth().answer(call.clone(), true, true).await.unwrap();
    assert!(active.asks_first(&call).is_none());
    assert_eq!((sent("accept-m"), sent("reject")), (1, declined));
}

/// The meeting's question can come while our answer is already on its way
/// (Codex on #1131): asked as its relays are fetched, no answer goes out;
/// asked as the answer goes out, no media opens and nothing is accepted.
/// Either way the invitation is declined and its Join page asks. Asked
/// later still, the answered call says so where it would be stored. One that
/// becomes a protected meeting then is stopped the same way.
#[tokio::test]
async fn a_question_that_comes_while_the_answer_is_out_stops_it() {
    use super::super::{join_checks::AskedFirst, relays, turn};
    use crate::test_support::Reply;
    struct OwnRelays;
    impl Drop for OwnRelays {
        fn drop(&mut self) {
            relays::test_route::set(None);
        }
    }
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    let web = webrtc_audio::LocalAudio::prepare(&Default::default())
        .await
        .unwrap()
        .offer_sdp();
    // (A relay whose token is asked for: the time an answer takes.)
    let _relays = OwnRelays;
    relays::test_route::set(Some(relays::Relays {
        servers: vec![turn::TurnServer {
            host: "127.0.0.1".into(),
            port: 9,
            transport: turn::TurnTransport::Tcp,
        }],
        token_url: relays::TOKEN_URL.into(),
    }));
    server.json("DELETE", &cc("reject"), 200, json!({}));
    let asks = json!({
        "callAgentPath": "conversation/conversationUpdate/",
        "body": { "sequenceNumber": 2, "selfParticipant": { "enforceConsentToJoin": true } },
    });
    let protects = json!({
        "callAgentPath": "conversation/conversationUpdate/",
        "body": { "sequenceNumber": 2, "meetingDetails": {
            "meetingCapability": { "preventScreenCapture": true } } },
    });
    let meeting = super::super::webrtc_audio::tests::processor_move_offer()
        .replace("52.113.222.85", "127.0.0.1")
        .replace(" 3478 ", " 9 ")
        .replace(" 3480 ", " 9 ");
    let offers = [("web", web), ("meeting", meeting), ("keys", sdes_offer())];
    let mut declined = 0;
    let news = [
        (&asks, "consentRequired", None),
        (&protects, "", Some("preventScreenCaptureAudioOnly")),
    ];
    for ((kind, offer), (says, reason, alert)) in offers
        .iter()
        .flat_map(|offer| news.iter().map(move |says| (offer, says)))
    {
        // (An offer without DTLS fetches no relays, and only that one is
        // answered in full without a caller.)
        let steps = match *kind {
            "keys" => ["answer", "accept"],
            _ => ["relays", "answer"],
        };
        for step in steps {
            let what = format!("{kind}, \"{reason}\" asked at {step}");
            let (answer, accept) = (
                format!("{kind}{reason}-{step}-a"),
                format!("{kind}{reason}-{step}-b"),
            );
            let mut attached = attached_into_meeting(json!({}));
            attached["callInvitation"] = json!({
                "links": { "acceptance": cc(&accept), "mediaAnswer": cc(&answer) },
                "mediaContent": legacy(Some(offer))["callInvitation"]["mediaContent"],
            });
            server.json("POST", &cc("attach"), 200, attached);
            let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
            let at = |path: &str, method: &str, step_here: bool, status: u16| {
                let (news, asks) = (call.news().clone(), (*says).clone());
                server.on(method, path, move |_| {
                    if step_here {
                        assert!(news.note(&asks, "8:orgid:me"));
                    }
                    Reply::json(status, json!({}))
                });
            };
            at(relays::TOKEN_URL, "GET", step == "relays", 500);
            at(&cc(&answer), "POST", step == "answer", 200);
            at(&cc(&accept), "POST", step == "accept", 200);
            let sent = |path: &str| server.requests_to(&cc(path)).len();
            let answered = auth().answer(call.clone(), true, true).await;
            if step == "accept" {
                let active = answered.unwrap_or_else(|e| panic!("{what}: {e:#}"));
                let asked = active.asks_first(&call).expect(&what);
                assert_eq!((asked.reason(), asked.alert), (*reason, *alert), "{what}");
                assert!(!asked.join_url.is_empty(), "{what}");
                assert_eq!((sent(&answer), sent(&accept)), (1, 1), "{what}");
                assert_eq!(sent("reject"), declined, "{what}: left, not declined");
                continue;
            }
            declined += 1;
            let e = answered.err().unwrap_or_else(|| panic!("{what}: answered"));
            let asked = AskedFirst::of(&e).unwrap_or_else(|| panic!("{what}: {e:#}"));
            assert_eq!((asked.reason(), asked.alert), (*reason, *alert), "{what}");
            assert_eq!(asked.title, "Weekly", "{what}");
            let answers = usize::from(step == "answer");
            assert_eq!((sent(&answer), sent(&accept)), (answers, 0), "{what}");
            assert_eq!(sent("reject"), declined, "{what}");
        }
    }
    assert_eq!(declined, 10);
    // One that asks nothing is taken on.
    server.json("POST", &cc("attach"), 200, attached_into_meeting(json!({})));
    server.json("POST", &cc("answer-m"), 200, json!({}));
    server.json("POST", &cc("accept-m"), 200, json!({}));
    let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
    let active = auth().answer(call.clone(), false, true).await.unwrap();
    assert!(active.asks_first(&call).is_none());
}

/// The capability of a meeting that calls us in (Codex on #1131: a meeting
/// that hides attendee names showed them): the attach's, then the updates
/// kept while it rang and was answered, then those the call gets itself;
/// never another call's, nor a 1:1 call's.
#[tokio::test]
async fn an_answered_meeting_has_its_capability() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("answer-m"), 200, json!({}));
    server.json("POST", &cc("accept-m"), 200, json!({}));
    let details = |capability: serde_json::Value| json!({ "meetingCapability": capability });
    let update = |tag: Option<&str>, n: u64, capability: serde_json::Value| {
        json!({
            "callTag": tag,
            "callAgentPath": "conversation/conversationUpdate/",
            "body": { "sequenceNumber": n, "meetingDetails": details(capability) },
        })
    };
    let hides = json!({ "maskIdentitiesForRole": "Attendee", "copilotMode": "Enabled" });
    let answered = async |said: serde_json::Value, kept: Option<serde_json::Value>| {
        server.json("POST", &cc("attach"), 200, attached_into_meeting(said));
        let call = IncomingCall::parse(&into_meeting().to_string()).unwrap();
        if let Some(kept) = kept {
            assert!(!call.news().note(&kept, "8:orgid:me"));
        }
        let mut active = auth().answer(call, false, true).await.unwrap();
        active.adopt_news();
        active
    };
    let own = |c: &ActiveCall| c.call_tag().map(str::to_string);

    // The attach's answer says so; what goes over a join's links isn't
    // offered.
    let said = json!({ "sequenceNumber": 5, "meetingDetails": details(hides.clone()) });
    let mut active = answered(said.clone(), None).await;
    let cap = active.capability().expect("the attach's capability");
    assert!(cap.mask_identities && !cap.copilot && !cap.copilot_only);
    assert_eq!(
        active.meeting_post(),
        Some(("19:meeting_Zm9vYmFy@thread.v2", "0"))
    );
    // Its own updates change it, one that names no masking keeps it.
    let tag = own(&active);
    assert!(tag.is_some());
    let lock = json!({ "lockMeeting": true });
    let mut told = |tag: Option<&str>, capability: &serde_json::Value| {
        active
            .apply_capability(&update(tag, 6, capability.clone()))
            .then(|| active.capability().unwrap())
    };
    assert_eq!(told(Some("a1b2c3d4e5f6"), &lock), None, "another call's");
    let cap = told(tag.as_deref(), &lock).expect("the meeting was locked");
    assert!(cap.locked && cap.mask_identities);
    assert_eq!(told(tag.as_deref(), &lock), None, "told again");
    let shows = json!({ "lockMeeting": true, "maskIdentitiesForRole": null });
    assert!(!told(tag.as_deref(), &shows).unwrap().mask_identities);

    // Said by an update before the call was stored; one older than the
    // attach's answer changes nothing.
    let active = answered(json!({}), Some(update(None, 6, hides.clone()))).await;
    assert!(active.capability().unwrap().mask_identities);
    let active = answered(said, Some(update(None, 4, shows))).await;
    assert!(active.capability().unwrap().mask_identities, "an older one");
    // Never named: none.
    let active = answered(json!({}), None).await;
    assert_eq!(active.capability(), None);

    // A 1:1 call has none, whatever its attach carries.
    let mut attached = attached_into_meeting(json!({ "meetingDetails": details(hides.clone()) }));
    attached["callInvitation"]["links"] =
        json!({ "acceptance": cc("accept-m"), "mediaAnswer": cc("answer-m") });
    server.json("POST", &cc("attach"), 200, attached);
    let call = IncomingCall::parse(&forked().to_string()).unwrap();
    let mut active = auth().answer(call, false, true).await.unwrap();
    active.adopt_news();
    let tag = own(&active);
    assert!(!active.apply_capability(&update(tag.as_deref(), 6, hides)));
    assert_eq!((active.capability(), active.meeting_post()), (None, None));
}

/// The Join page's link when the attach's answer names no organizer: the
/// meeting by its thread, and a channel's by its post too; none for a call
/// that is no meeting's.
#[test]
fn the_join_page_of_a_meeting_is_found_by_its_thread() {
    use super::super::outgoing::MeetingLink;
    let nothing = notification(json!({ "callInvitation": {} }));
    let page = |thread: &str, post: Option<&str>, multi: bool| {
        let mut v = into_meeting();
        v["conversationInvitation"]["isMultiParty"] = json!(multi);
        v["callNotification"]["conversationType"] = json!("p2p");
        v["groupChat"] = json!({ "threadId": thread, "messageId": post });
        let call = IncomingCall::parse(&v.to_string()).unwrap();
        call.asked_first(&nothing, Default::default()).join_url
    };
    for (thread, post, names) in [
        ("19:meeting_Zm9v@thread.v2", None, "0"),
        ("19:meeting_Zm9v@thread.v2", Some("1795503865770"), "0"),
        ("19:abc123@thread.tacv2", Some("x1"), "0"),
        (
            "19:abc123@thread.tacv2",
            Some("1795503865770"),
            "1795503865770",
        ),
    ] {
        let link = MeetingLink::parse_join(&page(thread, post, true)).expect(thread);
        assert_eq!(
            (link.thread_id.as_str(), link.message_id.as_str()),
            (thread, names)
        );
        assert_eq!((link.organizer_id, link.tenant_id), (None, None));
    }
    assert_eq!(page("19:meeting_Zm9v@thread.v2", None, false), "");
}

/// Called into a running meeting whose recording asks for our agreement:
/// the meeting's consent comes with the attach's join answer, and the call
/// is answered behind the same gate as any answered meeting (TASK-1200):
/// muted, without video, our agreement needed before mic, camera or share
/// go on (Codex on #1131).
#[tokio::test]
async fn an_invitation_into_a_meeting_whose_recording_asks_consent_is_answered_gated() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({
            "callInvitation": { "links": { "acceptance": cc("accept-m") } },
            "meetingDetails": consent_details(true),
        }),
    );
    server.json("POST", &cc("accept-m"), 200, json!({}));
    let mut v = forked();
    v["callNotification"]["conversationType"] = json!("groupCall");
    v["conversationInvitation"]["isMultiParty"] = json!(true);
    v["groupChat"] = json!({ "threadId": "19:meeting_x@thread.v2", "messageId": null });
    let call = IncomingCall::parse(&v.to_string()).unwrap();
    assert_eq!(call.group_thread(), None, "answered as a group chat's call");
    // Asked with video and the mic on.
    let active = auth().answer(call, true, true).await.unwrap();
    assert_eq!(server.requests_to(&cc("attach")).len(), 1);
    assert!(
        active.recording_consent_required(),
        "the meeting's recording consent wasn't taken from the attach"
    );
    assert!(
        active
            .sdes_mic
            .muted
            .load(std::sync::atomic::Ordering::SeqCst),
        "answered with the mic open while the recording asks consent"
    );
    assert_eq!(
        server.requests_to(&cc("accept-m"))[0].json()["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio"]),
        "answered with video while the recording asks consent"
    );
}

#[tokio::test]
async fn a_personal_accounts_attach_names_its_application() {
    let server = MockServer::start();
    let mut cfg = crate::test_support::signed_in_config();
    cfg.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    server.sign_in_with(cfg);
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({ "callInvitation": { "links": { "acceptance": cc("personal-accept") } } }),
    );
    server.json(
        "POST",
        &cc("personal-accept"),
        200,
        json!({ "callAcceptanceAcknowledgement": {} }),
    );
    let n = attach(&auth().http, "test-skype", &forked(), &me())
        .await
        .unwrap();
    let body = server.requests_to(&cc("attach"))[0].json();
    assert_eq!(body["attach"]["applicationType"], "TFL");
    assert!(n.meeting_details.is_none() && n.initial_roster.is_none());
    accept_v2(&auth().http, "test-skype", &n, &me(), false)
        .await
        .unwrap();
    assert_eq!(
        server.requests_to(&cc("personal-accept"))[0].json()["callAcceptance"]["applicationType"],
        "TFL"
    );
    // Another device's accept won: refused as taken (its 412).
    server.json("POST", &cc("personal-accept"), 412, json!({}));
    let e = accept_v2(&auth().http, "test-skype", &n, &me(), false)
        .await
        .err()
        .unwrap();
    assert!(
        crate::calling::signaling::answer_refused_as_taken(&e),
        "{e:#}"
    );
}

#[tokio::test]
async fn attaching_fails_without_its_links_or_an_invitation() {
    let server = MockServer::start();
    server.sign_in();
    let http = crate::auth::token_hosts::http_client();
    let mut no_attach = forked();
    no_attach["callNotification"]["links"]
        .as_object_mut()
        .unwrap()
        .remove("attach");
    let e = attach(&http, "t", &no_attach, &me()).await.unwrap_err();
    assert!(e.to_string().contains("No attach link"), "{e}");
    let mut no_conv = forked();
    no_conv["conversationInvitation"] = json!({});
    let e = attach(&http, "t", &no_conv, &me()).await.unwrap_err();
    assert!(e.to_string().contains("No conversation controller"), "{e}");
    // A refusal carries only the status.
    server.json("POST", &cc("attach"), 403, json!({ "secret": "x" }));
    let e = attach(&http, "t", &forked(), &me()).await.unwrap_err();
    assert_eq!(e.to_string(), "Call attach failed: HTTP 403 Forbidden");
    server.json("POST", &cc("attach"), 200, json!({ "participants": {} }));
    let e = attach(&http, "t", &forked(), &me()).await.unwrap_err();
    assert!(e.to_string().contains("no callInvitation"), "{e}");
    // An attach link elsewhere never gets the token.
    let mut evil = forked();
    evil["callNotification"]["links"]["attach"] = "https://evil.example/attach".into();
    let e = attach(&http, "t", &evil, &me()).await.unwrap_err();
    assert!(e.to_string().contains("not a Teams service link"), "{e}");
    assert_eq!(server.requests_to("https://evil.example").len(), 0);
}

#[tokio::test]
async fn accepting_a_forked_call_reads_its_legs_links_and_keeps_it_alive() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("accept"),
        200,
        json!({ "callAcceptanceAcknowledgement": {
            "links": {
                "callLeg": cc("leg"),
                "hold": cc("hold"),
                "transfer": cc("transfer"),
                "mediaRenegotiation": cc("reneg"),
                "updateMediaDescriptions": "https://evil.example/md",
            },
            "callKeepAliveInterval": 30,
        } }),
    );
    let n = notification(legacy(None));
    let http = crate::auth::token_hosts::http_client();
    let (leg, keep_alive) = accept_with_keep_alive(
        &http,
        "test-skype",
        &Default::default(),
        &n,
        Some(&me()),
        true,
        true,
    )
    .await
    .unwrap();
    assert_eq!(leg.url.as_deref(), Some(cc("leg").as_str()));
    assert_eq!(leg.hold.as_deref(), Some(cc("hold").as_str()));
    assert_eq!(leg.transfer.as_deref(), Some(cc("transfer").as_str()));
    assert_eq!(leg.renegotiation.as_deref(), Some(cc("reneg").as_str()));
    // Only a Teams service gets our media descriptions.
    assert_eq!(leg.media_descriptions, None);
    assert_eq!(leg.keep_alive_secs, Some(30));
    // The leg is kept alive (every 30 s; stopped here).
    let keep_alive = keep_alive.expect("a keep-alive for the leg");
    keep_alive.end();

    let body = server.requests_to(&cc("accept"))[0].json();
    let a = &body["callAcceptance"];
    assert_eq!(a["acceptedBy"]["id"], "8:orgid:me");
    assert_eq!(a["acceptedBy"]["endpointId"], "ep-1");
    assert_eq!(a["acceptedCallModalities"], json!(["Audio", "Video"]));
    assert_eq!(a["endpointCapabilities"], ENDPOINT_CAPABILITIES);
    assert_eq!(
        a["links"]["mediaRenegotiation"],
        cb("call/mediaRenegotiation/")
    );
    assert_eq!(a["links"]["transfer"], cb("call/transfer/"));
    assert_eq!(
        a["links"]["updateMediaDescriptions"],
        cb("call/updateMediaDescriptions/")
    );
    assert!(a.get("applicationType").is_none());

    // A plain reply (no acknowledgement wrapper) and no leg: no keep-alive.
    server.json(
        "POST",
        &cc("accept"),
        200,
        json!({ "links": { "updateMediaDescriptions": cc("md") } }),
    );
    let (leg, keep_alive) = accept_with_keep_alive(
        &http,
        "t",
        &Default::default(),
        &n,
        Some(&me()),
        false,
        true,
    )
    .await
    .unwrap();
    assert!(keep_alive.is_none() && leg.url.is_none());
    assert_eq!(leg.media_descriptions.as_deref(), Some(cc("md").as_str()));
    assert_eq!(
        server.requests_to(&cc("accept"))[1].json()["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio"])
    );

    // No acceptance link.
    let none = notification(json!({ "callInvitation": { "links": {} } }));
    let e = accept_with_keep_alive(
        &http,
        "t",
        &Default::default(),
        &none,
        Some(&me()),
        false,
        true,
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("No acceptance link"), "{e:#}");
}

#[tokio::test]
async fn media_answers_name_us_and_a_meetings_its_controller_callbacks() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("answer"), 200, json!({}));
    let http = crate::auth::token_hosts::http_client();
    let n = notification(legacy(None));
    send_media_answer_v2(&http, "test-skype", &n, &me(), "v=0 ours", true)
        .await
        .unwrap();
    send_meeting_media_answer(&http, "test-skype", &n, &me(), "v=0 meeting", false)
        .await
        .unwrap();
    let sent = server.requests_to(&cc("answer"));
    let plain = sent[0].json();
    assert_eq!(
        plain["mediaAnswer"]["callModalities"],
        json!(["Audio", "Video"])
    );
    assert_eq!(plain["mediaAnswer"]["sender"]["id"], "8:orgid:me");
    assert_eq!(
        plain["mediaAnswer"]["links"]["mediaAcknowledgement"],
        cb("call/mediaAcknowledgement/")
    );
    assert_eq!(plain["mediaAnswer"]["mediaContent"]["blob"], "v=0 ours");
    assert_eq!(plain["debugContent"]["endpointId"], "ep-1");
    assert!(
        plain["mediaAnswer"]
            .get("clientContentForMediaController")
            .is_none()
    );
    let meeting = sent[1].json();
    assert_eq!(meeting["mediaAnswer"]["callModalities"], json!(["Audio"]));
    assert_eq!(
        meeting["mediaAnswer"]["clientContentForMediaController"],
        json!({
            "controlVideoStreaming": cb("call/controlVideoStreaming/"),
            "csrcInfo": cb("call/csrcInfo/"),
        })
    );
    let none = notification(json!({ "callInvitation": { "links": {} } }));
    for e in [
        send_media_answer_v2(&http, "t", &none, &me(), "v=0", false)
            .await
            .unwrap_err(),
        send_meeting_media_answer(&http, "t", &none, &me(), "v=0", false)
            .await
            .unwrap_err(),
    ] {
        assert!(e.to_string().contains("No mediaAnswer link"), "{e}");
    }
}

#[tokio::test]
async fn hold_moves_the_other_side_to_music_and_resume_brings_them_back() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("hold"),
        200,
        json!({ "holdResponse": { "links": { "resume": cc("resume") } } }),
    );
    server.json("POST", &cc("resume"), 200, json!({}));
    let mut call = active(notification(legacy(None)), Some(me()));
    let a = auth();
    // Not on hold, and no hold link.
    let e = call.hold(&a, false).await.unwrap_err();
    assert!(e.to_string().contains("isn't on hold"), "{e}");
    let e = call.hold(&a, true).await.unwrap_err();
    assert!(e.to_string().contains("can't be put on hold"), "{e}");
    call.hold_link = Some(cc("hold"));
    call.hold(&a, true).await.unwrap();
    assert_eq!(call.resume_link.as_deref(), Some(cc("resume").as_str()));
    let hold = &server.requests_to(&cc("hold"))[0];
    assert_eq!(hold.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(
        hold.json(),
        json!({ "hold": { "holdType": "musicOnHold", "links": { "holdCompletion": cb("call/holdCompletion/") } } })
    );
    call.hold(&a, false).await.unwrap();
    assert_eq!(call.resume_link, None);
    assert_eq!(
        server.requests_to(&cc("resume"))[0].json(),
        json!({ "resume": { "links": { "resumeCompletion": cb("call/resumeCompletion/") } } })
    );

    // A failed resume keeps the link to try again.
    call.hold(&a, true).await.unwrap();
    server.json("POST", &cc("resume"), 503, json!({}));
    assert!(call.hold(&a, false).await.is_err());
    assert_eq!(call.resume_link.as_deref(), Some(cc("resume").as_str()));

    // A hold reply without a usable resume link fails the hold.
    server.json("POST", &cc("hold"), 200, json!({ "holdResponse": {} }));
    let e = call.hold(&a, true).await.unwrap_err();
    assert!(e.to_string().contains("without a resume link"), "{e}");
    server.json(
        "POST",
        &cc("hold"),
        200,
        json!({ "holdResponse": { "links": { "resume": "https://evil.example/r" } } }),
    );
    let e = call.hold(&a, true).await.unwrap_err();
    assert!(e.to_string().contains("isn't a Teams service"), "{e}");

    // A call that isn't a Teams call can't be held.
    let mut plain = active(notification(legacy(None)), None);
    let e = plain.hold(&a, true).await.unwrap_err();
    assert!(e.to_string().contains("needs a Teams call"), "{e}");
}

#[tokio::test]
async fn park_and_transfer_go_to_the_transfer_link_as_teams_sends_them() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("transfer"), 202, json!({}));
    let mut call = active(notification(legacy(None)), Some(me()));
    let a = auth();
    for e in [
        call.park(&a).await.unwrap_err(),
        call.transfer(&a, TARGET, &Default::default())
            .await
            .unwrap_err(),
    ] {
        assert!(e.to_string().contains("can't be"), "{e}");
    }
    call.transfer_link = Some(cc("transfer"));
    call.park(&a).await.unwrap();
    call.transfer(
        &a,
        TARGET,
        &crate::calling::incoming::TransferHow {
            replaces: Some(cc("consult/replace")),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // A phone number isn't a person to transfer to: nothing is sent.
    assert!(
        call.transfer(&a, "4:+14255550100", &Default::default())
            .await
            .is_err()
    );
    let sent = server.requests_to(&cc("transfer"));
    assert_eq!(sent.len(), 2);
    let park = sent[0].json();
    let details = json!({ "id": "8:orgid:me", "endpointId": "ep-1", "participantId": "pid-1", "languageId": "en-US" });
    assert_eq!(park["callTransfer"]["parkType"], "teamPark");
    assert_eq!(park["callTransfer"]["target"]["id"], "8:orgid:me");
    assert_eq!(park["callTransfer"]["transferor"]["details"], details);
    assert_eq!(
        park["callTransfer"]["links"]["transferAcceptance"],
        cb("call/transferAcceptance/")
    );
    let transfer = sent[1].json();
    assert_eq!(transfer["callTransfer"]["target"]["id"], TARGET);
    assert_eq!(transfer["callTransfer"]["transferor"]["details"], details);
    assert_eq!(
        transfer["callTransfer"]["replacementDetails"]["replaces"],
        cc("consult/replace")
    );

    let plain = active(notification(legacy(None)), None);
    assert!(plain.park(&a).await.is_err());
    assert!(
        plain
            .transfer(&a, TARGET, &Default::default())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn people_invited_into_the_call_are_tracked_until_the_call_answers() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("addmod"), 200, json!({}));
    let mut call = meeting_call();
    let a = auth();
    let people = vec!["8:orgid:x".to_string(), "8:orgid:y".to_string()];
    call.invite_people(&a, "19:chat@thread.v2", &people)
        .await
        .unwrap();
    // Inviting someone again doesn't track them twice.
    call.invite_people(&a, "19:chat@thread.v2", &people[..1])
        .await
        .unwrap();
    assert_eq!(call.invited, people);
    let body = server.requests_to(&cc("addmod"))[0].json();
    assert_eq!(body["participants"]["from"]["id"], "8:orgid:me");
    assert_eq!(body["participants"]["from"]["languageId"], "en-us");
    let to: Vec<&str> = body["participants"]["to"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(to, ["8:orgid:x", "8:orgid:y"]);
    assert_eq!(
        body["participantInvitationData"]["invitationData"]["meetingInfo"],
        json!({ "organizerId": "org-1", "tenantId": "ten-1" })
    );
    assert_eq!(body["groupChat"]["threadId"], "19:chat@thread.v2");
    assert_eq!(
        body["links"]["addParticipantFailure"],
        cb("conversation/addParticipantFailure/")
    );

    // The call says one joined: they're no longer pending.
    let joined = json!({ "callAgentPath": "conversation/addParticipantSuccess/", "body": { "participants": ["8:orgid:Y"] } });
    assert_eq!(
        call.invite_outcome(&joined),
        Some(("8:orgid:y".to_string(), Ok(())))
    );
    assert_eq!(call.invite_outcome(&joined), None);
    assert_eq!(call.invited, ["8:orgid:x"]);
    assert_eq!(
        call.invite_outcome(&json!({ "callAgentPath": "call/end/" })),
        None
    );

    // Without a join answer: the invitation's meetingInfo, else none.
    let mut n = notification(legacy(None));
    n.call_invitation.as_mut().unwrap().invitation_data =
        Some(json!({ "meetingInfo": { "organizerId": "o2", "tenantId": "t2" } }));
    n.conversation = Some(json!({ "links": { "addParticipantAndModality": cc("addmod") } }));
    let mut group = active(n, Some(me()));
    group
        .invite_people(&a, "19:g@thread.v2", &people[..1])
        .await
        .unwrap();
    let body = server.requests_to(&cc("addmod"))[2].json();
    assert_eq!(
        body["participantInvitationData"]["invitationData"]["meetingInfo"]["organizerId"],
        "o2"
    );

    // No conversation, or no us in it: nothing to invite with.
    let mut bare = active(notification(legacy(None)), Some(me()));
    let e = bare.invite_people(&a, "19:g", &people).await.unwrap_err();
    assert!(e.to_string().contains("addParticipantAndModality"), "{e}");
    let mut n = notification(legacy(None));
    n.conversation = Some(json!({ "links": { "addParticipantAndModality": cc("addmod") } }));
    let mut anon = active(n, None);
    assert!(anon.invite_people(&a, "19:g", &people).await.is_err());
    // A refused invitation tracks nobody.
    server.json("POST", &cc("addmod"), 403, json!({}));
    let before = group.invited.clone();
    assert!(
        group
            .invite_people(&a, "19:g@thread.v2", &["8:orgid:z".to_string()])
            .await
            .is_err()
    );
    assert_eq!(group.invited, before);
}

#[tokio::test]
async fn cancelling_an_invite_removes_them_on_the_answered_call() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("remove"), 202, json!({}));
    let call = meeting_call();
    call.remove_request(&auth(), "8:orgid:x", "X")
        .await
        .unwrap();
    let sent = server.requests_to(&cc("remove"));
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].json(),
        json!({
            "participants": { "from": me().json(), "to": [{ "id": "8:orgid:x", "displayName": "X" }] },
            "links": {
                "removeParticipantSuccess": cb("conversation/removeParticipantSuccess/"),
                "removeParticipantFailure": cb("conversation/removeParticipantFailure/"),
            },
        })
    );
    // A call without the link (a plain 1:1 call) can't.
    let bare = active(notification(legacy(None)), Some(me()));
    let e = bare
        .remove_request(&auth(), "8:orgid:x", "X")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("can't remove people"), "{e}");
}

#[tokio::test]
async fn a_meetings_captions_preference_goes_to_its_endpoint_metadata() {
    let server = MockServer::start();
    server.sign_in();
    server.json("PUT", &cc("meta"), 200, json!({}));
    let call = meeting_call();
    assert!(call.in_meeting_conversation());
    // Links that aren't Teams' are never used.
    assert_eq!(call.conversation_link("evil"), None);
    call.publish_captions_pref(&auth(), true).await.unwrap();
    let sent = server.requests_to(&cc("meta"));
    assert_eq!(sent[0].method, "PUT");
    assert_eq!(
        sent[0].json(),
        json!({
            "participants": { "from": me().json() },
            "endpointMetadata": { "transcriptionPrefs": { "closedCaptions": true } },
        })
    );
    let bare = active(notification(legacy(None)), Some(me()));
    assert!(!bare.in_meeting_conversation());
    let e = bare
        .publish_captions_pref(&auth(), false)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("No endpoint metadata link"), "{e}");
}

#[tokio::test]
async fn the_meetings_recorder_is_invited_and_commanded_as_teams_does() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "minted-recorder", "expires_in": 3600, "token_type": "Bearer" }),
    );
    server.json("POST", &cc("add"), 200, json!({}));
    server.json(
        "POST",
        &cc("recorder"),
        200,
        json!({ "CorrelationId": "c" }),
    );
    let mut call = meeting_call();
    // The join answer's recorder runs captions.
    assert!(call.has_recorder());
    assert!(call.processing().captions);
    // A roster update turns them off and starts the transcript.
    let update = json!({
        "callAgentPath": "conversation/rosterUpdate/",
        "body": { "participants": { "28:bdd75849-e0a6-4cce-8fc1-d7c0d4da43e5": {
            "version": 3,
            "endpoints": { "e": { "endpointMetadata": { "processingModes": {
                "realTimeTranscript": { "state": "Active", "userId": "8:orgid:me" }
            } } } }
        } } }
    });
    assert!(call.apply_processing(&update));
    assert!(!call.processing().captions);
    assert_eq!(call.processing().transcript.as_deref(), Some("8:orgid:me"));
    // The same version again changes nothing.
    assert!(!call.apply_processing(&update));

    let meeting = call.recorder_meeting();
    assert_eq!(meeting.title, "Weekly");
    assert_eq!(meeting.ical_uid, "ical-1");
    let a = auth();
    call.add_recorder(&a, &meeting).await.unwrap();
    let add = &server.requests_to(&cc("add"))[0];
    assert_eq!(add.header("authorization"), Some("Bearer test-ic3"));
    assert_eq!(add.header("x-microsoft-skype-chain-id"), Some("call-9"));
    let body = add.json();
    assert_eq!(
        body["participants"]["to"][0]["id"],
        super::super::recorder::RECORDER_BOT_MRI
    );
    let bot = &body["participantInvitationData"]["botData"];
    assert_eq!(bot["callId"], "call-9");
    // The join answer's meeting thread.
    assert_eq!(bot["threadId"], "19:meeting_x@thread.v2");
    assert_eq!(bot["iCalUid"], "ical-1");
    // The recorder-service token minted from the sign-in (tokens are
    // cached per process, so only its presence is checked).
    assert!(
        bot["initiatorUserToken"]
            .as_str()
            .is_some_and(|t| !t.is_empty())
    );
    assert_eq!(
        body["links"]["addParticipantSuccess"],
        cb("conversation/addParticipantSuccess/")
    );

    call.recorder_command(&a, super::super::recorder::Command::StartCaptions, &meeting)
        .await
        .unwrap();
    let cmd = &server.requests_to(&cc("recorder"))[0];
    let bearer = cmd.header("authorization").unwrap_or_default();
    assert!(
        bearer.starts_with("Bearer ") && bearer != "Bearer test-ic3",
        "{bearer}"
    );
    assert_eq!(cmd.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(cmd.header("x-microsoft-skype-chain-id"), Some("call-9"));
    let body = cmd.json();
    assert_eq!(body["action"], "start");
    assert_eq!(body["processingModes"], json!(["closedCaptions"]));
    assert_eq!(body["participantMri"], "8:orgid:me");
    assert_eq!(body["participantLegId"], "pid-1");

    // The transcript carries no Skype token.
    call.recorder_command(
        &a,
        super::super::recorder::Command::StopTranscription,
        &meeting,
    )
    .await
    .unwrap();
    assert_eq!(
        server.requests_to(&cc("recorder"))[1].header("x-skypetoken"),
        None
    );
    // The recorder's refusals and an invitation's surface.
    server.json("POST", &cc("recorder"), 500, json!({ "error": "busy" }));
    let e = call
        .recorder_command(
            &a,
            super::super::recorder::Command::StopTranscription,
            &meeting,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("busy"), "{e}");
    server.json("POST", &cc("add"), 409, json!({ "error": "dup" }));
    let e = call.add_recorder(&a, &meeting).await.unwrap_err();
    assert!(e.to_string().contains("dup"), "{e}");

    // Not in the meeting's conversation: nothing goes to the recorder.
    let mut n = notification(legacy(None));
    n.conversation = call.notification.conversation.clone();
    let anon = active(n, None);
    let e = anon
        .recorder_command(&a, super::super::recorder::Command::StartCaptions, &meeting)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("Not in a meeting"), "{e}");
    assert!(anon.add_recorder(&a, &meeting).await.is_err());
    let bare = active(notification(legacy(None)), Some(me()));
    assert!(!bare.has_recorder());
    let e = bare
        .recorder_command(&a, super::super::recorder::Command::StartCaptions, &meeting)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("recorder isn't in the call"), "{e}");
    assert!(bare.add_recorder(&a, &meeting).await.is_err());
    assert_eq!(bare.recorder_meeting().title, "");
}

#[test]
fn the_meeting_thread_comes_from_the_join_else_the_meeting() {
    let mut n = notification(legacy(None));
    assert_eq!(active(n.clone(), None).meeting_thread(), None);
    n.meeting_details = Some(json!({ "threadId": "19:details@thread.v2" }));
    assert_eq!(
        active(n.clone(), None).meeting_thread().as_deref(),
        Some("19:details@thread.v2")
    );
    n.conversation = Some(json!({ "groupChat": { "threadId": "19:chat@thread.v2" } }));
    assert_eq!(
        active(n.clone(), None).meeting_thread().as_deref(),
        Some("19:chat@thread.v2")
    );
    n.conversation = Some(json!({ "deep": [{ "threadId": "19:deep@thread.v2" }] }));
    assert_eq!(
        active(n.clone(), None).meeting_thread().as_deref(),
        Some("19:deep@thread.v2")
    );
    // Not a chat id: the meeting's own.
    n.conversation = Some(json!({ "meetingDetails": { "threadId": "nope" } }));
    assert_eq!(
        active(n, None).meeting_thread().as_deref(),
        Some("19:details@thread.v2")
    );
}

#[test]
fn find_key_searches_objects_and_arrays_depth_first() {
    let v = json!({ "a": [{ "b": 1 }, { "k": "first" }], "z": { "k": "second" } });
    assert_eq!(find_key(&v, "k"), Some(&json!("first")));
    assert_eq!(find_key(&v, "missing"), None);
    assert_eq!(find_key(&json!(5), "k"), None);
}

#[tokio::test]
async fn joined_content_sessions_follow_their_updates_and_end() {
    let server = MockServer::start();
    server.sign_in();
    let mut call = active(notification(legacy(None)), Some(me()));
    let session = super::super::content_sharing::Session {
        correlation_id: "c1".into(),
        state: "s1".into(),
        sequence: 5,
        ..Default::default()
    };
    call.joined_content.insert("c1".into(), session.clone());
    // A session already joined comes back as it is, without a request.
    let again = call
        .join_content(super::super::content_sharing::Session {
            correlation_id: "c1".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(again, session);
    let update = |seq: u64, state: &str| {
        json!({
            "callAgentPath": "conversation/contentSharingUpdate/",
            "body": { "contentSharing": { "contentSharingCorrelationId": "c1", "sessionState": state, "sequenceNumber": seq } }
        })
    };
    assert_eq!(
        call.content_event(&update(6, "s2")),
        Some(("c1".to_string(), Some("s2".to_string())))
    );
    assert_eq!(call.joined_content["c1"].sequence, 6);
    assert_eq!(call.joined_content["c1"].state, "s2");
    // An older update changes nothing.
    assert_eq!(call.content_event(&update(4, "old")), None);
    assert_eq!(call.joined_content["c1"].state, "s2");
    // A session we didn't join is passed on as it is.
    let other = json!({
        "callAgentPath": "conversation/contentSharingUpdate/",
        "body": { "contentSharingCorrelationId": "c2", "sessionState": "x" }
    });
    assert_eq!(
        call.content_event(&other),
        Some(("c2".to_string(), Some("x".to_string())))
    );
    let end = json!({ "callAgentPath": "conversation/contentSharingEnd/", "body": { "contentSharingCorrelationId": "c1" } });
    assert_eq!(call.content_event(&end), Some(("c1".to_string(), None)));
    assert!(call.joined_content.is_empty());
    assert_eq!(
        call.content_event(&json!({ "callAgentPath": "call/end/" })),
        None
    );
    call.joined_content.insert("c3".into(), session.clone());
    call.forget_content("c3");
    assert!(call.joined_content.is_empty());

    // Joining needs us, a join link, and a Teams one.
    let new = |link: Option<&str>| super::super::content_sharing::Session {
        correlation_id: "c9".into(),
        join_link: link.map(str::to_string),
        ..Default::default()
    };
    let e = call.join_content(new(None)).await.unwrap_err();
    assert!(e.to_string().contains("no join link"), "{e}");
    let e = call
        .join_content(new(Some("https://evil.example/join")))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("not a Teams service link"), "{e}");
    let mut anon = active(notification(legacy(None)), None);
    let e = anon.join_content(new(Some(&cc("join")))).await.unwrap_err();
    assert!(e.to_string().contains("Not in a conversation"), "{e}");
    assert!(server.requests().is_empty());
}

#[test]
fn roster_legs_are_kept_for_a_silent_merge() {
    let mut call = active(notification(legacy(None)), None);
    call.note_roster_legs(
        &json!({
            "callAgentPath": "conversation/rosterUpdate/",
            "body": { "participants": { "8:orgid:ABC": { "endpoints": { "e1": {
                "participantId": "leg-1",
                "callLinks": { "replacement": cc("replace") }
            } } } } }
        })
        .to_string(),
    );
    assert_eq!(
        call.remote_leg("8:orgid:abc"),
        Some(json!({ "replaces": cc("replace"), "replacementTargetParticipantId": "leg-1" }))
    );
    assert_eq!(
        call.remote_leg("8:orgid:ABC"),
        call.remote_leg("8:orgid:abc")
    );
    assert_eq!(call.remote_leg("8:orgid:other"), None);
    call.note_roster_legs("not json");
    assert_eq!(call.remote_legs.len(), 1);
}

#[tokio::test]
async fn re_offers_answers_and_acknowledgements_are_posted_to_their_links() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("reneg"), 200, json!({}));
    server.json("POST", &cc("ack"), 200, json!({}));
    server.json("POST", &cc("md"), 200, json!({}));
    server.json("POST", &cc("ta"), 200, json!({}));
    let a = auth();
    request_reoffer(
        &a.http,
        "test-skype",
        &cc("reneg"),
        me().json(),
        cb,
        "v=0 reoffer",
        share_modalities(true, false),
        "application/sdp-ngc-1.0",
    )
    .await
    .unwrap();
    let body = server.requests_to(&cc("reneg"))[0].json();
    assert_eq!(
        body,
        json!({ "mediaNegotiation": {
            "callModalities": ["Audio", "ScreenSharer"],
            "sender": me().json(),
            "links": { "mediaAnswer": cb("call/mediaAnswer/"), "rejection": cb("call/rejection/") },
            "mediaContent": {
                "blob": "v=0 reoffer",
                "contentType": "application/sdp-ngc-1.0",
                "newOffer": false,
                "escalationOccurring": false,
            },
        } })
    );
    let e = request_reoffer(
        &a.http,
        "t",
        "https://evil.example/r",
        json!({}),
        cb,
        "v=0",
        json!([]),
        "application/sdp",
    )
    .await
    .unwrap_err();
    assert!(e.to_string().contains("isn't a Teams service"), "{e}");

    let call = active(notification(legacy(None)), None);
    call.acknowledge_answer(&a, &cc("ack")).await.unwrap();
    assert_eq!(server.requests_to(&cc("ack"))[0].text(), "null");
    post_media_descriptions(&a, &cc("md"), &json!({ "requestId": 1 }))
        .await
        .unwrap();
    assert_eq!(server.requests_to(&cc("md"))[0].json()["requestId"], 1);

    answer_transfer_request(&a, &cc("ta"), None).await.unwrap();
    answer_transfer_request(&a, &cc("ta"), Some(0))
        .await
        .unwrap();
    let sent = server.requests_to(&cc("ta"));
    assert_eq!(sent[0].json(), json!({ "transferAcceptance": {} }));
    assert_eq!(
        sent[1].json(),
        json!({ "transferCompletion": { "code": 0 } })
    );
    // Our token never goes elsewhere.
    let e = answer_transfer_request(&a, "https://evil.example/t", None)
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Transfer answer: not a Teams service link");
    // A failed request names only the status.
    server.json("POST", &cc("ack"), 404, json!({ "detail": "secret" }));
    let e = call.acknowledge_answer(&a, &cc("ack")).await.unwrap_err();
    assert_eq!(
        e.to_string(),
        "Media acknowledgement failed: HTTP 404 Not Found"
    );
    assert!(server.requests_to("https://evil.example").is_empty());
}

#[tokio::test]
async fn ringing_calls_are_declined_and_answered_calls_hung_up_on_their_legs() {
    let server = MockServer::start();
    server.sign_in();
    server.json("DELETE", &cc("reject"), 200, json!({}));
    server.json("POST", &cc("end"), 200, json!({}));
    server.json("DELETE", &cc("leg"), 200, json!({}));
    let a = auth();
    let forked_call = IncomingCall::parse(&forked().to_string()).unwrap();
    a.decline(&forked_call).await.unwrap();
    let reject = &server.requests_to(&cc("reject"))[0];
    assert_eq!(reject.method, "DELETE");
    assert_eq!(
        reject.json(),
        json!({ "callEnd": { "code": 603, "subCode": 0, "phrase": "RejectCall" } })
    );
    let legacy_call = IncomingCall::parse(&legacy(None).to_string()).unwrap();
    a.decline(&legacy_call).await.unwrap();
    assert_eq!(server.requests_to(&cc("end")).len(), 1);
    // A forked call without a reject link can't be declined.
    let mut v = forked();
    v["callNotification"]["links"]
        .as_object_mut()
        .unwrap()
        .remove("reject");
    let no_reject = IncomingCall::parse(&v.to_string()).unwrap();
    assert!(a.decline(&no_reject).await.is_err());

    let mut call = active(notification(legacy(None)), Some(me()));
    call.call_leg = Some(cc("leg"));
    call.keep_alive = Some(Default::default());
    a.hang_up(call).await.unwrap();
    let leg = &server.requests_to(&cc("leg"))[0];
    assert_eq!(leg.method, "DELETE");
    assert_eq!(
        leg.json(),
        json!({ "callEnd": { "code": 0, "subCode": 0, "phrase": "CallEndReasonLocalUserInitiated" } })
    );
    // Without a leg (an acceptance that named none) it ends on the
    // invitation's end link, as Teams' hang-up link stays the one it had.
    let no_leg = active(notification(legacy(None)), Some(me()));
    a.hang_up(no_leg).await.unwrap();
    assert_eq!(server.requests_to(&cc("end")).len(), 2);
    // A refused end surfaces.
    server.json("POST", &cc("end"), 500, json!({}));
    assert!(
        a.hang_up(active(notification(legacy(None)), None))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn call_auth_loads_the_stored_skype_token_and_probes_only_forked_calls() {
    let server = MockServer::start();
    server.sign_in();
    let loaded = CallAuth::load(&crate::calling::call_account::CallKey::of_store())
        .await
        .unwrap();
    assert_eq!(loaded.skype_token.token, "test-skype");
    let a = auth();
    let mut video = IncomingCall::parse(
        &json!({
            "callInvitation": { "callModalities": ["Audio", "Video"], "links": { "acceptance": cc("a") } },
        })
        .to_string(),
    )
    .unwrap();
    assert!(a.probe_video(&mut video).await);
    // A forked call without our Trouter socket (or whose attach fails)
    // stays unattached.
    let mut f = IncomingCall::parse(&forked().to_string()).unwrap();
    assert!(!a.probe_video(&mut f).await);
    assert!(f.attached.is_none());
    assert!(server.requests_to(&cc("attach")).len() <= 1);
}

#[test]
fn invitations_tell_group_calls_meetings_and_tenants() {
    // A group chat's call (multi-party, its chat).
    let group = json!({
        "callNotification": { "from": { "id": "8:orgid:a", "displayName": "" }, "links": { "attach": cc("attach") }, "conversationType": "groupCall" },
        "groupChat": { "threadId": "19:grp@thread.v2" },
    });
    let call = IncomingCall::parse(&group.to_string()).unwrap();
    assert_eq!(call.group_thread(), Some("19:grp@thread.v2"));
    assert_eq!(call.thread_id().as_deref(), Some("19:grp@thread.v2"));
    assert!(call.is_conference());
    assert_eq!(call.caller_name(), "Unknown caller");
    assert_eq!(call.caller_tenant(), None);
    // A meeting's chat names the conversation without being a group call.
    let meeting = json!({
        "callNotification": { "links": { "attach": cc("attach") }, "conversationType": "meeting" },
        "groupChat": { "threadId": "19:meeting_x@thread.tacv2" },
    });
    let call = IncomingCall::parse(&meeting.to_string()).unwrap();
    assert_eq!(call.group_thread(), None);
    assert_eq!(
        call.thread_id().as_deref(),
        Some("19:meeting_x@thread.tacv2")
    );
    assert!(call.is_conference());
    let multi = json!({
        "callNotification": { "links": { "attach": cc("attach") } },
        "conversationInvitation": { "isMultiParty": true },
    });
    assert!(
        IncomingCall::parse(&multi.to_string())
            .unwrap()
            .is_conference()
    );
    // A legacy invitation's tenant and invitation data; a 1:1 isn't a
    // conference.
    let mut v = legacy(None);
    v["callInvitation"]["invitationData"] = json!({ "proximity": "1234" });
    let call = IncomingCall::parse(&v.to_string()).unwrap();
    assert_eq!(call.caller_tenant().as_deref(), Some("t-ada"));
    assert_eq!(call.invitation_data().unwrap()["proximity"], "1234");
    assert!(!call.is_conference());
    assert_eq!(call.thread_id(), None);
    // invitationData that isn't an object is none.
    v["callInvitation"]["invitationData"] = json!("x");
    assert!(
        IncomingCall::parse(&v.to_string())
            .unwrap()
            .invitation_data()
            .is_none()
    );
    // An invitation wrapped in a Trouter body is read too.
    let wrapped = json!({ "body": legacy(None) });
    assert!(IncomingCall::parse(&wrapped.to_string()).is_some());
    assert!(IncomingCall::parse("not json").is_none());
    let empty = IncomingCall {
        invite_key: InviteKey::fresh(),
        notification: None,
        forked: None,
        attached: None,
        news: Default::default(),
        group_thread: None,
        context: Default::default(),
        key: Default::default(),
    };
    assert_eq!(empty.call_id(), None);
    assert_eq!(empty.caller_id(), None);
}

#[test]
fn local_participants_build_teams_callbacks() {
    let m = me();
    assert_eq!(
        m.json(),
        json!({ "id": "8:orgid:me", "displayName": "Test User", "endpointId": "ep-1", "participantId": "pid-1", "languageId": "en-US" })
    );
    let c = m.callback("call/end/");
    assert!(c.starts_with(&format!("{SURL}callAgent/ep-1/")), "{c}");
    assert!(c.ends_with("/call/end/"), "{c}");
    assert_eq!(modalities(false), json!(["Audio"]));
    assert_eq!(modalities(true), json!(["Audio", "Video"]));
}

/// This thread's Trouter endpoint (our socket) while it lives.
struct Endpoint;

impl Endpoint {
    fn set() -> Self {
        crate::trouter::test_endpoint::set(Some((SURL.into(), "ep-1".into())));
        Self
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        crate::trouter::test_endpoint::set(None);
    }
}

#[tokio::test]
async fn a_forked_call_is_probed_attached_once_and_accepted_on_its_leg() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({ "callInvitation": {
            "callModalities": ["Audio"],
            "links": { "acceptance": cc("accept") },
        } }),
    );
    server.json(
        "POST",
        &cc("accept"),
        200,
        json!({ "callAcceptanceAcknowledgement": {
            "links": {
                "callLeg": cc("leg"),
                "hold": cc("hold"),
                "transfer": cc("transfer"),
                "mediaRenegotiation": cc("reneg"),
            },
            "callKeepAliveInterval": 600,
        } }),
    );
    server.json("DELETE", &cc("leg"), 200, json!({}));
    let a = auth();
    let mut call = IncomingCall::parse(&forked().to_string()).unwrap();
    // Ringing: the invitation is fetched to tell a video call.
    assert!(!a.probe_video(&mut call).await);
    assert!(call.attached.is_some());
    let active = a.answer(call, false, true).await.unwrap();
    // Answering reuses the probe's attach.
    let attach = server.requests_to(&cc("attach"));
    assert_eq!(attach.len(), 1);
    let from = &attach[0].json()["additionalActions"][0]["input"]["participants"]["from"];
    // Our identity from the sign-in, the participant id the service gave us,
    // and our socket.
    assert_eq!(
        from["id"],
        format!("8:orgid:{}", crate::test_support::ME_OID)
    );
    assert_eq!(from["displayName"], "Test User");
    assert_eq!(from["participantId"], "p-1");
    assert_eq!(from["endpointId"], "ep-1");
    let accept = server.requests_to(&cc("accept"))[0].json();
    assert_eq!(
        accept["callAcceptance"]["acceptedBy"]["participantId"],
        "p-1"
    );
    assert!(active.me.is_some());
    assert_eq!(active.call_leg.as_deref(), Some(cc("leg").as_str()));
    assert_eq!(active.hold_link.as_deref(), Some(cc("hold").as_str()));
    assert_eq!(
        active.transfer_link.as_deref(),
        Some(cc("transfer").as_str())
    );
    assert_eq!(
        active.renegotiation_link.as_deref(),
        Some(cc("reneg").as_str())
    );
    assert!(active.keep_alive.is_some());
    assert_eq!(active.call_id().as_deref(), Some("call-2"));
    // No media yet: re-offers wait for it.
    assert!(!active.can_reoffer());
    a.hang_up(active).await.unwrap();
    assert_eq!(server.requests_to(&cc("leg"))[0].method, "DELETE");
}

/// An invitation that names no call id: its attach (the probe), its
/// acceptance and the call itself all carry the one tag the invitation
/// says, so what comes for it before it's stored is known as its own
/// (Codex on #1139). A forked call's and a non-forked one's alike.
#[tokio::test]
async fn a_call_without_an_id_has_one_tag_from_its_probe_to_its_answer() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    let attached = json!({ "callInvitation": { "links": { "acceptance": cc("forked-accept") } } });
    server.json("POST", &cc("attach"), 200, attached);
    server.json("POST", &cc("forked-accept"), 200, json!({}));
    server.json("POST", &cc("accept"), 200, json!({}));
    for (mut push, paths) in [
        (forked(), vec!["attach", "forked-accept"]),
        (legacy(None), vec!["accept"]),
    ] {
        push["debugContent"] = json!({ "callId": "" });
        let mut call = IncomingCall::parse(&push.to_string()).unwrap();
        push["debugContent"] = json!(null);
        let unnamed = IncomingCall::parse(&push.to_string()).unwrap();
        assert_eq!(unnamed.call_id(), None);
        let tag = call.callback_tag().expect("a tag without a call id");
        assert_eq!(unnamed.callback_tag().as_ref(), Some(&tag));
        auth().probe_video(&mut call).await;
        let active = auth().answer(call, false, true).await.unwrap();
        assert_eq!(active.call_tag(), Some(tag.as_str()), "{paths:?}");
        for path in paths {
            let sent = server.requests_to(&cc(path));
            assert_eq!(sent.len(), 1, "{path}");
            let body = sent[0].json().to_string();
            assert!(
                body.contains(&format!("/x{tag}/callAgent/ep-1/")),
                "{path}: {body}"
            );
        }
    }
}

#[tokio::test]
async fn a_forked_call_answered_without_a_probe_attaches_then() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json(
        "POST",
        &cc("attach"),
        200,
        json!({ "callInvitation": { "links": { "acceptance": cc("accept") } } }),
    );
    server.json("POST", &cc("accept"), 200, json!({}));
    let call = IncomingCall::parse(&forked().to_string()).unwrap();
    let active = auth().answer(call, true, false).await.unwrap();
    assert_eq!(server.requests_to(&cc("attach")).len(), 1);
    // No leg: nothing to keep alive.
    assert!(active.keep_alive.is_none() && active.call_leg.is_none());
    assert_eq!(
        server.requests_to(&cc("accept"))[0].json()["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio", "Video"])
    );
    // A failed probe leaves the call to attach when answered.
    server.json("POST", &cc("attach"), 503, json!({}));
    let mut ringing = IncomingCall::parse(&forked().to_string()).unwrap();
    assert!(!auth().probe_video(&mut ringing).await);
    assert!(ringing.attached.is_none());
}

#[tokio::test]
async fn a_new_offer_in_a_one_to_one_call_keeps_its_video() {
    // Teams moving a 1:1 video call to a new offer (not a meeting
    // processor's): our answer takes the video again, sending while our
    // camera is on, as the call's first answer did (it used to refuse it,
    // and the camera couldn't carry on in the new session).
    let offer = "v=0\r\na=group:BUNDLE 0 1\r\n\
        m=audio 9 RTP/SAVP 111 0\r\na=ice-ufrag:u\r\na=ice-pwd:pppppppppppppppppppppp\r\n\
        a=fingerprint:sha-256 AA:BB\r\na=setup:actpass\r\na=mid:0\r\na=sendrecv\r\n\
        a=rtpmap:111 opus/48000/2\r\na=rtpmap:0 PCMU/8000\r\na=label:main-audio\r\n\
        m=video 9 RTP/SAVP 108\r\na=mid:1\r\na=sendrecv\r\na=rtpmap:108 H264/90000\r\n\
        a=fmtp:108 level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f\r\n\
        a=label:main-video\r\n";
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("reanswer"), 200, json!({}));
    let reanswer = |camera: bool| Reanswer {
        offer: offer.to_string(),
        url: cc("reanswer"),
        neg: json!({ "callModalities": ["Audio", "Video"] }),
        new_offer: true,
        meeting: false,
        from_mixer: false,
        reanswer: None,
        sharing: false,
        camera,
        me: None,
        controller: None,
    };
    let http = crate::auth::token_hosts::http_client();
    let (sdp, moved, _, _) =
        send_reanswer(&http, &Default::default(), "test-skype", reanswer(true))
            .await
            .unwrap();
    let (local, _, map) = moved.expect("the media moves");
    assert!(map.is_none());
    let video = cfg!(feature = "video");
    assert_eq!(local.receive_video, video);
    assert_eq!(local.camera_on, video);
    assert_eq!(sdp.contains("a=rtpmap:108 H264/90000"), video, "{sdp}");
    // Camera off: the video is still received, ours isn't sent.
    let (_, moved, _, _) = send_reanswer(&http, &Default::default(), "test-skype", reanswer(false))
        .await
        .unwrap();
    let (local, _, _) = moved.unwrap();
    assert_eq!(local.receive_video, video);
    assert!(!local.camera_on);
    let posted = server.requests_to(&cc("reanswer"));
    assert_eq!(posted.len(), 2);
    assert_eq!(posted[0].json()["mediaAnswer"]["mediaContent"]["blob"], sdp);
}

// --- What an answered call asks its conversation for (TASK-0657) --------

fn err_of<T>(r: Result<T>) -> String {
    match r {
        Ok(_) => panic!("expected an error"),
        Err(e) => format!("{e:#}"),
    }
}

/// The meeting call's conversation links, to change in a test.
fn links(call: &mut ActiveCall) -> &mut serde_json::Map<String, serde_json::Value> {
    call.notification
        .conversation
        .as_mut()
        .and_then(|c| c["links"].as_object_mut())
        .unwrap()
}

#[tokio::test]
async fn the_calls_participant_list_is_read_from_its_own_teams_link() {
    let server = MockServer::start();
    server.sign_in();
    let reply = json!({ "response": { "participants": [
        { "id": "28:bdd75849-e0a6-4cce-8fc1-d7c0d4da43e5", "endpoints": [] }
    ] } });
    server.json("POST", &cc("all"), 200, reply.clone());
    let mut call = meeting_call();
    links(&mut call).insert("getAllParticipants".into(), json!(cc("all")));
    let a = auth();
    // Prepared from the call, sent without it (the reply as the service
    // gives it: the roster form leaves a recorder's endpoints out).
    let request = call.participants_reply_request(&a).unwrap();
    assert_eq!(request.await.unwrap(), reply);
    let sent = server.requests_to(&cc("all"));
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].json(),
        json!({ "from": "8:orgid:me", "scope": "call", "scenario": 0 })
    );
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));

    // Only a Teams service link is asked; with none, or outside the
    // conversation, nothing is sent.
    links(&mut call).insert(
        "getAllParticipants".into(),
        json!("https://evil.example/all"),
    );
    assert!(err_of(call.participants_reply_request(&a)).contains("No participant list"));
    links(&mut call).remove("getAllParticipants");
    assert!(err_of(call.participants_reply_request(&a)).contains("No participant list"));
    let mut outside = meeting_call();
    links(&mut outside).insert("getAllParticipants".into(), json!(cc("all")));
    outside.me = None;
    assert!(
        err_of(outside.participants_reply_request(&a)).contains("Not in the call's conversation")
    );
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn merging_a_held_call_adds_each_person_with_the_leg_they_replace() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("add"), 200, json!({}));
    let people = [
        super::super::outgoing::MergePerson {
            id: "8:orgid:ann".into(),
            participant_id: "p-ann".into(),
            display_name: Some("Ann".into()),
            replacement: Some(json!({ "replaces": cc("legs/ann") })),
        },
        super::super::outgoing::MergePerson {
            id: "8:orgid:bo".into(),
            participant_id: "p-bo".into(),
            display_name: None,
            replacement: None,
        },
    ];
    let a = auth();
    meeting_call()
        .merge_in_request(&a, "19:group@thread.v2", &people)
        .await
        .unwrap();
    let sent = server.requests_to(&cc("add"));
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    // We ask, in Teams' language field, for both people on the group chat
    // of everyone in both calls.
    assert_eq!(body["participants"]["from"]["id"], "8:orgid:me");
    assert_eq!(body["participants"]["from"]["languageId"], "en-US");
    assert_eq!(
        body["participants"]["to"],
        json!([
            { "id": "8:orgid:ann", "participantId": "p-ann", "displayName": "Ann",
              "replacementDetails": { "replaces": cc("legs/ann") } },
            { "id": "8:orgid:bo", "participantId": "p-bo" },
        ])
    );
    assert_eq!(body["groupChat"]["threadId"], "19:group@thread.v2");
    assert_eq!(
        body["links"]["addParticipantSuccess"],
        cb("conversation/addParticipantSuccess/")
    );
    assert_eq!(
        body["links"]["addParticipantFailure"],
        cb("conversation/addParticipantFailure/")
    );
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));

    // No addParticipant link, or not in the conversation: refused before
    // anything is sent.
    let mut no_link = meeting_call();
    links(&mut no_link).remove("addParticipant");
    assert!(
        err_of(
            no_link
                .merge_in_request(&a, "19:group@thread.v2", &people)
                .await
        )
        .contains("No addParticipant link")
    );
    let mut outside = meeting_call();
    outside.me = None;
    assert!(
        err_of(
            outside
                .merge_in_request(&a, "19:group@thread.v2", &people)
                .await
        )
        .contains("Not in the call's conversation")
    );
    assert_eq!(server.requests_to(&cc("add")).len(), 1);
}

#[tokio::test]
async fn shared_content_is_joined_only_on_a_teams_link_and_forgotten_when_refused() {
    use super::super::content_sharing::{CHAIN_ID_HEADER, Session};
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("join"),
        200,
        json!({ "contentSharing": {
            "links": { "takeControl": cc("take") },
            "sessionState": "{\"s\":1}",
            "sequenceNumber": 2,
        } }),
    );
    server.json("POST", &cc("refused"), 403, json!({}));
    let session = |corr: &str, link: Option<String>| Session {
        correlation_id: corr.into(),
        presenter: "8:orgid:presenter".into(),
        join_link: link,
        ..Default::default()
    };
    let mut call = meeting_call();
    let s = call
        .join_content(session("j1", Some(cc("join"))))
        .await
        .unwrap();
    assert_eq!(s.state, "{\"s\":1}");
    assert_eq!(s.sequence, 2);
    assert_eq!(s.links.take_control, Some(cc("take")));
    assert!(call.joined_content.contains_key("j1"));
    let sent = server.requests_to(&cc("join"));
    assert_eq!(sent.len(), 1);
    // Teams' calling headers: the session's chain, the call's.
    assert_eq!(sent[0].header(CHAIN_ID_HEADER), Some("j1"));
    assert_eq!(sent[0].header("x-microsoft-skype-chain-id"), Some("call-9"));
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-ic3"));
    assert_eq!(
        sent[0].json()["contentSharing"]["links"]["sessionUpdate"],
        cb("conversation/contentSharingUpdate/")
    );

    // A join the service refuses is forgotten again.
    assert!(err_of(call.join_content(session("j2", Some(cc("refused")))).await).contains("403"));
    assert!(!call.joined_content.contains_key("j2"));
    // No join link, a link that isn't Teams', or outside a conversation:
    // refused, nothing sent, nothing followed.
    assert!(err_of(call.join_content(session("j3", None)).await).contains("no join link"));
    assert!(
        err_of(
            call.join_content(session("j4", Some("https://evil.example/join".into())))
                .await
        )
        .contains("not a Teams service link")
    );
    let mut outside = active(notification(legacy(None)), None);
    assert!(
        err_of(outside.join_content(session("j5", Some(cc("join")))).await)
            .contains("Not in a conversation")
    );
    assert_eq!(server.requests_to(&cc("join")).len(), 1);
    for gone in ["j3", "j4"] {
        assert!(!call.joined_content.contains_key(gone));
    }
    assert!(outside.joined_content.is_empty());
}

#[tokio::test]
async fn a_media_change_needs_the_conversation_a_renegotiation_link_and_media() {
    let server = MockServer::start();
    server.sign_in();
    let a = auth();
    let mut call = meeting_call();
    assert!(
        err_of(
            call.offer_media(&a, webrtc_audio::Reoffer::Camera(true))
                .await
        )
        .contains("can't renegotiate media")
    );
    call.renegotiation_link = Some(cc("renegotiate"));
    assert!(
        err_of(
            call.offer_media(&a, webrtc_audio::Reoffer::Share(true))
                .await
        )
        .contains("No media to change")
    );
    let mut outside = active(notification(legacy(None)), None);
    outside.renegotiation_link = Some(cc("renegotiate"));
    assert!(
        err_of(
            outside
                .offer_media(&a, webrtc_audio::Reoffer::Camera(false))
                .await
        )
        .contains("needs a Teams call")
    );
    assert!(!call.reoffer_pending());
    // Nothing to describe to the meeting without media either.
    call.media_descriptions = Some((cc("descriptions"), std::sync::atomic::AtomicU64::new(1)));
    assert!(call.media_descriptions_request().is_none());
    assert!(server.requests().is_empty());
}

// --- The call's links at a new push address (TASK-1041, TASK-1042) --------

/// A newer Trouter session than the call's.
const NEW_SESSION: &str = "https://pub-ent-uswe-02-t.trouter.teams.microsoft.com/v4/f/def/";

/// `me`'s callback at that session, under the call's tag.
fn moved_cb(tag: &str, path: &str) -> String {
    signaling::trouter_callback(&format!("{NEW_SESSION}x{tag}/"), "ep-2", path)
}

/// A forked call attached and answered over the server, with its leg and,
/// when `conversation`, its conversation's notificationLinks link.
async fn answered(server: &MockServer, conversation: bool) -> ActiveCall {
    server.sign_in();
    let mut links = json!({ "updateEndpointMetadata": cc("meta") });
    if conversation {
        links["notificationLinks"] = cc("notify").into();
    }
    let attach = json!({
        "callInvitation": { "links": { "acceptance": cc("accept") } },
        "additionalActionResponses": [{ "output": { "links": links } }],
    });
    let ack = json!({ "callAcceptanceAcknowledgement": {
        "links": { "callLeg": cc("leg") }, "callKeepAliveInterval": 600,
    } });
    server.json("POST", &cc("attach"), 200, attach);
    server.json("POST", &cc("accept"), 200, ack);
    server.json("POST", &cc("notify"), 200, json!({}));
    server.json("POST", &cc("leg"), 200, json!({}));
    let mut call = IncomingCall::parse(&forked().to_string()).unwrap();
    let a = auth();
    a.probe_video(&mut call).await;
    a.answer(call, false, true).await.unwrap()
}

#[tokio::test]
async fn an_answered_calls_links_move_to_a_new_address_as_a_placed_ones() {
    let server = MockServer::start();
    let _ep = Endpoint::set();
    let mut call = answered(&server, true).await;
    let tag = call.call_tag().unwrap().to_string();
    // Both are kept alive from the answer on.
    assert!(
        call.keep_alive
            .as_ref()
            .unwrap()
            .next_keep_alive()
            .is_some()
    );
    assert!(call.links.next_keep_alive().is_some());
    assert!(!call.links_behind_live_session());
    let same = call.links_updates_for(SURL, "ep-1");
    assert!(same.0.is_none() && same.1.is_none());

    crate::trouter::test_endpoint::set(Some((NEW_SESSION.into(), "ep-2".into())));
    assert!(call.links_behind_live_session());
    let (conversation, leg) = call.links_updates_for(NEW_SESSION, "ep-2");
    conversation
        .expect("the conversation's")
        .send()
        .await
        .unwrap();
    leg.expect("the leg's").send().await.unwrap();
    // The conversation: the join the attach made, at the new address, our
    // participant the one that joined.
    let attached = server.requests_to(&cc("attach"))[0].json();
    let join = &attached["additionalActions"][0]["input"];
    let told = server.requests_to(&cc("notify"))[0].json();
    assert_eq!(told["participants"]["from"], join["participants"]["from"]);
    assert_eq!(told["participants"]["from"]["endpointId"], "ep-1");
    assert_eq!(told["roster"]["type"], "Delta");
    assert_eq!(
        told["roster"]["rosterUpdate"],
        moved_cb(&tag, "conversation/rosterUpdate/")
    );
    let joined = join["conversationRequest"]["links"].as_object().unwrap();
    let links = told["links"].as_object().unwrap();
    assert!(links.keys().eq(joined.keys()), "{links:?}");
    for (name, url) in links {
        assert_eq!(url, &moved_cb(&tag, &format!("conversation/{name}/")));
    }
    // The leg: what the attach and the acceptance gave, and no more.
    let told = server.requests_to(&cc("leg"))[0].json();
    let links = told["callParticipantUpdate"]["links"].as_object().unwrap();
    let mut keys: Vec<_> = links.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "balanceUpdate",
            "controlVideoStreaming",
            "end",
            "mediaRenegotiation",
            "replacement",
            "retargetCompletion",
            "transfer"
        ]
    );
    assert_eq!(links["end"], moved_cb(&tag, "call/end/"));

    // Once per address; the call's new requests name it, and it's still
    // the endpoint that joined.
    assert!(!call.links_behind_live_session());
    let again = call.links_updates_for(NEW_SESSION, "ep-2");
    assert!(again.0.is_none() && again.1.is_none());
    let me = call.me.as_ref().unwrap();
    assert_eq!(me.callback("call/end/"), moved_cb(&tag, "call/end/"));
    assert_eq!(call.endpoint_id(), Some("ep-1"));
}

#[tokio::test]
async fn an_answered_call_without_a_conversation_link_moves_its_leg_alone() {
    let server = MockServer::start();
    let _ep = Endpoint::set();
    let mut call = answered(&server, false).await;
    let (conversation, leg) = call.links_updates_for(NEW_SESSION, "ep-2");
    assert!(conversation.is_none() && leg.is_some());
    // Hung up before it went: nothing goes, and the leg only gets its end.
    server.json("DELETE", &cc("leg"), 200, json!({}));
    auth().hang_up(call).await.unwrap();
    assert!(leg.unwrap().send().await.is_err());
    let sent = server.requests_to(&cc("leg"));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "DELETE");
}

/// The address changes between the attach (as it rings) and the answer: the
/// call lands with callbacks at the older one, and they are moved.
#[tokio::test]
async fn a_call_attached_before_the_address_changed_is_moved_once_answered() {
    let server = MockServer::start();
    let _ep = Endpoint::set();
    let first = answered(&server, true).await;
    drop(first);
    let a = auth();
    let mut ringing = IncomingCall::parse(&forked().to_string()).unwrap();
    a.probe_video(&mut ringing).await;
    crate::trouter::test_endpoint::set(Some((NEW_SESSION.into(), "ep-2".into())));
    let mut call = a.answer(ringing, false, true).await.unwrap();
    assert!(call.links_behind_live_session());
    let (conversation, leg) = call.links_updates_for(NEW_SESSION, "ep-2");
    let body = conversation.expect("the conversation's").body().to_string();
    assert!(!body.contains(SURL), "{body}");
    let leg = leg.expect("the leg's");
    assert!(leg.body()["callParticipantUpdate"]["links"]["end"].is_string());
    assert!(!call.links_behind_live_session());
}

#[tokio::test]
async fn an_answered_calls_leg_follows_a_retarget_of_its_own() {
    let server = MockServer::start();
    let _ep = Endpoint::set();
    let mut call = answered(&server, true).await;
    let moved = |tag: Option<&str>, leg: serde_json::Value| {
        json!({ "callAgentPath": "call/mediaAcknowledgement/", "callTag": tag,
            "body": { "links": { "callLeg": leg } } })
        .to_string()
    };
    let tag = call.call_tag().unwrap().to_string();
    // Another call's, and a plain acknowledgement: the leg stays.
    assert!(!call.retarget(&moved(Some("0123456789ab"), cc("leg2").into())));
    assert!(!call.retarget(&moved(Some(&tag), serde_json::Value::Null)));
    assert_eq!(call.call_leg, Some(cc("leg")));
    assert!(call.retarget(&moved(Some(&tag), cc("leg2").into())));
    assert_eq!(call.call_leg, Some(cc("leg2")));
    let (_, leg) = call.links_updates_for(NEW_SESSION, "ep-2");
    server.json("POST", &cc("leg2"), 200, json!({}));
    leg.unwrap().send().await.unwrap();
    assert_eq!(server.requests_to(&cc("leg2")).len(), 1);
    // An acceptance that gave no leg: told as soon as one comes.
    let mut call = active(notification(legacy(None)), Some(me()));
    let none = call.links_updates_for(NEW_SESSION, "ep-2");
    assert!(none.0.is_none() && none.1.is_none());
    assert!(call.retarget(&moved(None, cc("leg3").into())));
    crate::trouter::test_endpoint::set(Some((NEW_SESSION.into(), "ep-2".into())));
    assert!(call.links_behind_live_session());
    assert!(call.links_updates_for(NEW_SESSION, "ep-2").1.is_some());
}

#[tokio::test]
async fn nothing_goes_while_an_answered_calls_hang_up_is_out() {
    use crate::calling::call_links::tests::{held_hang_up, within};
    let server = MockServer::start();
    let _ep = Endpoint::set();
    let mut call = answered(&server, true).await;
    let (conversation, leg) = call.links_updates_for(NEW_SESSION, "ep-2");
    let (mut arrived, answer) = held_hang_up(&server, &cc("leg"));
    let hung_up = tokio::spawn(async move { auth().hang_up(call).await });
    within("the hang-up at the server", arrived.recv())
        .await
        .expect("the hang-up");
    let (conversation, leg) = (conversation.unwrap(), leg.unwrap());
    let sent = within("the conversation's refusal", conversation.send()).await;
    assert!(sent.is_err());
    let sent = within("the leg's refusal", leg.send()).await;
    assert!(sent.is_err());
    answer.send(()).unwrap();
    let hung_up = within("the end of the hang-up", hung_up).await;
    hung_up.unwrap().unwrap();
    assert!(server.requests_to(&cc("notify")).is_empty());
    assert_eq!(server.requests_to(&cc("leg")).len(), 1);
}

// --- Answering a WebRTC offer (TASK-0657.06) ---------------------------

/// The accept's answer, with the call's leg.
fn accept_with_leg(server: &MockServer) {
    server.json(
        "POST",
        &cc("accept"),
        200,
        json!({ "callAcceptanceAcknowledgement": { "links": { "callLeg": cc("leg") } } }),
    );
}

/// A call from Teams on the web (a DTLS-SRTP offer) is answered with our
/// media's answer, accepted, and its media connects: here the caller is a
/// session of our own on this machine, its offer the invitation's and our
/// posted answer the one it takes.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_web_callers_offer_is_answered_and_its_media_connects() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("answer"), 200, json!({}));
    accept_with_leg(&server);
    let caller = webrtc_audio::LocalAudio::prepare(&Default::default())
        .await
        .unwrap();
    let offer = caller.offer_sdp();
    let call = IncomingCall::parse(&legacy(Some(&offer)).to_string()).unwrap();
    let answering = tokio::spawn(async move { auth().answer(call, false, true).await });
    // The caller takes our answer once it's posted, as Teams would.
    let answer = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        loop {
            if let Some(r) = server.requests_to(&cc("answer")).first() {
                break r.json();
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("our answer is posted");
    let sdp = answer["mediaAnswer"]["mediaContent"]["blob"]
        .as_str()
        .expect("an SDP answer")
        .to_string();
    let ours = webrtc_audio::WebRtcOffer::parse(&sdp).expect("a DTLS-SRTP answer");
    let theirs = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        webrtc_audio::WebRtcAudioSession::start_as_offerer(caller, ours),
    )
    .await
    .expect("the caller connects in time")
    .expect("the caller's media connects");
    let active = tokio::time::timeout(std::time::Duration::from_secs(30), answering)
        .await
        .expect("answered in time")
        .unwrap()
        .expect("the call is answered");
    // Connected, on the leg the acceptance gave, the microphone on.
    assert!(active.has_audio());
    assert_eq!(active.call_leg.as_deref(), Some(cc("leg").as_str()));
    assert!(!active.webrtc.as_ref().unwrap().is_muted());
    assert_eq!(server.requests_to(&cc("accept")).len(), 1);
    // Nothing ended.
    assert!(server.requests_to(&cc("leg")).is_empty());
    drop(theirs);
}

/// Invited into a meeting (a cast adding a room, someone adding us): the
/// processor's offer is answered as a meeting join's is, on its own mids,
/// and accepted; media that can't connect then hangs the call up on its
/// leg and the answer fails with why.
#[tokio::test]
async fn a_meetings_invitation_is_answered_as_a_meeting_and_hung_up_without_media() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("answer"), 200, json!({}));
    accept_with_leg(&server);
    server.json("DELETE", &cc("leg"), 200, json!({}));
    // The processor nowhere to be reached: this machine's discard port.
    let offer = super::super::webrtc_audio::tests::processor_move_offer()
        .replace("52.113.222.85", "127.0.0.1")
        .replace(" 3478 ", " 9 ")
        .replace(" 3480 ", " 9 ");
    assert!(webrtc_audio::MidMap::for_meeting_offer(&offer).is_some());
    let call = IncomingCall::parse(&legacy(Some(&offer)).to_string()).unwrap();
    let e = tokio::time::timeout(
        std::time::Duration::from_secs(60),
        auth().answer(call, false, true),
    )
    .await
    .expect("over in time")
    .err()
    .expect("the answer fails");
    assert!(format!("{e:#}").contains("media couldn't connect"), "{e:#}");
    // Answered on the processor's mids (sharing 3, data 4), accepted, then
    // ended on its leg.
    let answer = server.requests_to(&cc("answer"));
    assert_eq!(answer.len(), 1);
    let blob = answer[0].json()["mediaAnswer"]["mediaContent"]["blob"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        blob.contains("a=mid:3\r\n") && blob.contains("a=mid:4\r\n"),
        "{blob}"
    );
    assert_eq!(server.requests_to(&cc("accept")).len(), 1);
    let leg = server.requests_to(&cc("leg"));
    assert_eq!(leg.len(), 1);
    assert_eq!(leg[0].method, "DELETE");
}

/// TASK-1131: an answer with the mute handed in by whoever answers (the
/// window, the toast, a headset): a mute click while it connects (our
/// answer posted, the caller's media not yet up) leaves the answered call
/// muted, on that same flag; and an answer muted by the setting ("mute
/// when answering") starts muted and stays so.
#[cfg(feature = "audio")]
#[tokio::test]
async fn an_answer_keeps_a_mute_clicked_while_it_connects() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    accept_with_leg(&server);
    // (microphone on, the flag's start, a click while it connects)
    let cases = [(true, false, Some(true)), (false, false, None)];
    for (n, (microphone_on, start, click)) in cases.into_iter().enumerate() {
        let answer_url = cc(&format!("answer-{n}"));
        server.json("POST", &answer_url, 200, json!({}));
        let caller = webrtc_audio::LocalAudio::prepare(&Default::default())
            .await
            .unwrap();
        let offer = caller.offer_sdp();
        let mut invitation = legacy(Some(&offer));
        invitation["callInvitation"]["links"]["mediaAnswer"] = json!(answer_url);
        let call = IncomingCall::parse(&invitation.to_string()).unwrap();
        let mute = Arc::new(AtomicBool::new(start));
        let handed = mute.clone();
        let answering = tokio::spawn(async move {
            webrtc_audio::with_call_mute(handed, auth().answer(call, false, microphone_on)).await
        });
        let answer = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                if let Some(r) = server.requests_to(&answer_url).first() {
                    break r.json();
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("our answer is posted");
        // Connecting: our answer out, the caller's media not yet up.
        if let Some(c) = click {
            mute.store(c, SeqCst);
        }
        let sdp = answer["mediaAnswer"]["mediaContent"]["blob"]
            .as_str()
            .expect("an SDP answer")
            .to_string();
        let ours = webrtc_audio::WebRtcOffer::parse(&sdp).expect("a DTLS-SRTP answer");
        let theirs = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            webrtc_audio::WebRtcAudioSession::start_as_offerer(caller, ours),
        )
        .await
        .expect("the caller connects in time")
        .expect("the caller's media connects");
        let active = tokio::time::timeout(std::time::Duration::from_secs(30), answering)
            .await
            .expect("answered in time")
            .unwrap()
            .expect("the call is answered");
        let what = if click.is_some() {
            "a mute clicked while the answer connected was set back"
        } else {
            "an answer muted by the setting isn't muted"
        };
        assert!(active.webrtc.as_ref().unwrap().is_muted(), "{what}");
        assert!(mute.load(SeqCst), "{what} (the flag handed in)");
        assert!(
            active.mute_flag().is_some_and(|f| Arc::ptr_eq(&f, &mute)),
            "the answered call's mute isn't the flag handed in"
        );
        drop(theirs);
    }
}

/// [`an_answer_keeps_a_mute_clicked_while_it_connects`] for an offer with
/// SDES keys (Codex on #1131): its media takes the mute handed in, so what
/// shuts it while the answer connects (a click, a recording that asks)
/// counts from the first frame; answered without the mic, it starts shut.
#[tokio::test]
async fn an_sdes_answer_takes_the_mute_handed_in() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    accept_with_leg(&server);
    let peer = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = peer.local_addr().unwrap().port();
    let pwd = uuid::Uuid::new_v4().simple().to_string();
    let offer = format!(
        "{}a=candidate:1 1 UDP 100 127.0.0.1 {port} typ host\r\n",
        sdes_offer().replace("0123456789012345678901", &pwd)
    );
    tokio::spawn(async move {
        let mut buf = [0u8; 1500];
        while let Ok((n, from)) = peer.recv_from(&mut buf).await {
            if ice::is_stun_request(&buf[..n]) {
                ice::answer_check(&peer, &buf[..n], from, &pwd).await;
            }
        }
    });
    // (microphone on, shut while it connects)
    for (n, (microphone_on, shut)) in [(true, true), (false, false), (true, false)]
        .into_iter()
        .enumerate()
    {
        let answer_url = cc(&format!("answer-sdes-{n}"));
        server.json("POST", &answer_url, 200, json!({}));
        let mut invitation = legacy(Some(&offer));
        invitation["callInvitation"]["links"]["mediaAnswer"] = json!(answer_url);
        let call = IncomingCall::parse(&invitation.to_string()).unwrap();
        let mute = Arc::new(AtomicBool::new(false));
        let handed = mute.clone();
        let answering = tokio::spawn(async move {
            webrtc_audio::with_call_mute(handed, auth().answer(call, false, microphone_on)).await
        });
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            while server.requests_to(&answer_url).is_empty() {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("our answer is posted");
        if shut {
            mute.store(true, SeqCst);
        }
        let active = tokio::time::timeout(std::time::Duration::from_secs(30), answering)
            .await
            .expect("answered in time")
            .unwrap()
            .expect("the call is answered");
        let sends = |c: &ActiveCall| !c.audio.as_ref().expect("its SDES media").is_muted();
        let open = microphone_on && !shut;
        assert_eq!(
            sends(&active),
            open,
            "case {n}: the mic as the media has it"
        );
        assert_eq!(active.is_muted(), !open, "case {n}: your mute");
        // One flag: what is set on the one handed in, the media has.
        mute.store(open, SeqCst);
        assert_eq!(sends(&active), !open, "case {n}: a mute of its own");
    }
}

/// An answered call whose audio is SDES media (an offer without DTLS),
/// its mic as the answer left it (`muted`). A peer answers its checks.
async fn sdes_call(muted: bool) -> ActiveCall {
    sdes_call_at(muted).await.0
}

/// [`sdes_call`], and the address its media is sent from.
async fn sdes_call_at(muted: bool) -> (ActiveCall, std::net::SocketAddr) {
    let creds = |u: &str| ice::IceCredentials {
        ufrag: u.into(),
        pwd: uuid::Uuid::new_v4().simple().to_string(),
    };
    let keys = |seed: u8| {
        srtp::SdesKeys::Cm(srtp::SrtpKeyingMaterial {
            master_key: std::array::from_fn(|i| seed.wrapping_add(i as u8)),
            master_salt: std::array::from_fn(|i| seed.wrapping_add(2 * i as u8)),
            tag: 1,
        })
    };
    let (ours, theirs) = (creds("ua"), creds("ub"));
    let peer = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let peer_addr = peer.local_addr().unwrap();
    let pwd = theirs.pwd.clone();
    tokio::spawn(async move {
        let mut buf = [0u8; 1500];
        while let Ok((n, from)) = peer.recv_from(&mut buf).await {
            if ice::is_stun_request(&buf[..n]) {
                ice::answer_check(&peer, &buf[..n], from, &pwd).await;
            }
        }
    });
    let candidate = ice::IceCandidate {
        foundation: "1".into(),
        component: 1,
        transport: ice::Transport::Udp,
        priority: 100,
        address: peer_addr.ip().to_string(),
        port: peer_addr.port(),
        candidate_type: ice::CandidateType::Host,
        raddr: None,
        rport: None,
    };
    let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let from = socket.local_addr().unwrap();
    let media = MediaSession::start_with_ice_on(
        socket,
        &[candidate],
        &ours,
        &theirs,
        &keys(3),
        &keys(5),
        std::sync::Arc::new(muted.into()),
    )
    .await
    .unwrap();
    let mut call = active(notification(legacy(None)), None);
    call.audio = Some(media);
    call.sdes_mic = SdesMic::muted_at_start(muted);
    (call, from)
}

/// Whether the SDES media sends the mic (its one flag, which the send loop
/// reads).
fn sdes_sends(call: &ActiveCall) -> bool {
    !call.audio.as_ref().unwrap().is_muted()
}

// Codex on #979 (0.6.6): "Don't use audio" on an SDES call was the media's
// mute flag only. The call said it had audio again (is_no_audio read the
// WebRTC media alone), a headset's unmute opened the mic, and so did a
// resume after it. Each of the three keeps the mic shut until it is lifted
// itself, in any order.
#[tokio::test]
async fn an_sdes_calls_no_audio_keeps_the_mic_shut_whatever_comes_after() {
    // No audio, then a headset's unmute.
    let c = sdes_call(false).await;
    assert!(sdes_sends(&c) && c.audio_on());
    c.set_no_audio(true);
    assert!(c.is_no_audio() && !c.audio_on());
    assert!(!c.is_muted(), "no audio isn't your mute");
    c.set_muted(false);
    assert!(!sdes_sends(&c), "a headset's unmute opened the mic");
    assert!(c.is_no_audio());

    // No audio, then hold and resume.
    let c = sdes_call(false).await;
    c.set_no_audio(true);
    c.set_held(true);
    assert!(!sdes_sends(&c));
    c.set_held(false);
    assert!(!sdes_sends(&c), "a resume opened the mic");
    assert!(c.is_no_audio());

    // Muted, no audio, then audio on again: still muted.
    let c = sdes_call(true).await;
    assert!(!sdes_sends(&c) && c.is_muted());
    c.set_no_audio(true);
    c.set_no_audio(false);
    assert!(c.audio_on() && c.is_muted());
    assert!(!sdes_sends(&c), "audio on again lifted your mute");
    c.set_muted(false);
    assert!(sdes_sends(&c));

    // Held, then muted and unmuted: still held; resumed, it sends.
    let c = sdes_call(false).await;
    c.set_held(true);
    c.set_muted(true);
    c.set_muted(false);
    assert!(!sdes_sends(&c), "an unmute lifted the hold");
    c.set_held(false);
    assert!(sdes_sends(&c));

    // Shown again with audio off, then unmuted: still shut; shown again
    // with audio on, it sends.
    let c = sdes_call(false).await;
    c.shown_again(None, Some(false));
    c.shown_again(Some(false), None);
    assert!(!sdes_sends(&c) && c.is_no_audio());
    c.shown_again(Some(false), Some(true));
    assert!(sdes_sends(&c) && c.audio_on());
}

// Codex on #981: "Don't use audio" without a mute of your own is no mute
// (is_muted), but what a call that takes over hands on (a replacement's
// answer, a transfer's new call) is the mic as it is shut here: else the
// new call's mic opened by itself. A hold of ours shuts it too, not the
// other side's, and not while a merge or consult of ours holds the call
// (`hold_counts` false). Muted only: as before; nothing: open.
const MIC_HANDED_ON: [MicRow; 8] = [
    // muted, no audio, held by us, held by them, hold counts, handed on shut
    (false, true, false, false, true, true),
    (true, false, false, false, true, true),
    (true, true, false, false, true, true),
    (false, false, false, false, true, false),
    (false, false, true, false, true, true),
    (false, false, false, true, true, false),
    (false, false, true, false, false, false),
    (true, false, true, false, false, true),
];
type MicRow = (bool, bool, bool, bool, bool, bool);

#[tokio::test]
async fn an_sdes_calls_no_audio_hands_a_shut_mic_to_the_call_after_it() {
    // (An SDES call has no hold of the other side's to tell.)
    for (muted, no_audio, held, _, hold_counts, shut) in MIC_HANDED_ON.into_iter().filter(|r| !r.3)
    {
        let c = sdes_call(muted).await;
        c.set_no_audio(no_audio);
        c.set_held(held);
        assert_eq!(c.is_muted(), muted, "SDES: is_muted is your mute alone");
        assert_eq!(
            c.mic_shut(hold_counts),
            shut,
            "SDES call (muted {muted}, no audio {no_audio}, held {held}, hold counts \
             {hold_counts}): the mic handed on"
        );
    }
}

#[cfg(feature = "audio")]
#[tokio::test]
async fn a_webrtc_calls_no_audio_hands_a_shut_mic_to_the_call_after_it() {
    use crate::calling::webrtc_audio::session_tests as media;
    let (la, lb) = (media::local(41, false).await, media::local(42, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&webrtc_audio::WebRtcOffer::parse(&offer_sdp).unwrap());
    let (_caller, ours) = media::call(la, lb, &offer_sdp, &answer_sdp).await;
    let mut c = active(notification(legacy(None)), None);
    c.webrtc = Some(ours);
    for (muted, no_audio, held, theirs, hold_counts, shut) in MIC_HANDED_ON {
        c.set_muted(muted);
        c.set_no_audio(no_audio);
        c.set_held(held);
        c.webrtc.as_ref().unwrap().set_held_by_peer(theirs);
        assert_eq!(c.is_muted(), muted, "WebRTC: is_muted is your mute alone");
        assert_eq!(
            c.mic_shut(hold_counts),
            shut,
            "WebRTC call (muted {muted}, no audio {no_audio}, held by us {held}, by them \
             {theirs}, hold counts {hold_counts}): the mic handed on"
        );
    }
}

// --- Leaving with the sign-in lapsed --------------------------------------

/// Leaves `call` with the Skype token lapsed and its renewal held by the
/// server: `media_runs` must say no by the time the renewal is out. The
/// hang-up goes once it's answered, with the new token.
async fn leaves_with_its_media_stopped_first(
    server: &MockServer,
    mut call: ActiveCall,
    media_runs: impl Fn() -> bool,
) {
    use crate::auth::oauth::net_tests::{WORK_TOKEN, token_endpoint};
    let limit = std::time::Duration::from_secs(10);
    let mut config = crate::test_support::signed_in_config();
    config.skype_token = Some(crate::auth::StoredToken {
        token: "old-skype".into(),
        expires_at: Some(1),
    });
    server.sign_in_with(config);
    token_endpoint(server, WORK_TOKEN);
    let (there, mut asked) = tokio::sync::mpsc::unbounded_channel();
    let (answer, told) = std::sync::mpsc::channel::<()>();
    let told = std::sync::Mutex::new(told);
    let authz = "https://teams.microsoft.com/api/authsvc/v1.0/authz";
    server.on("POST", authz, move |_| {
        let _ = there.send(());
        let _ = told.lock().unwrap().recv();
        let tokens = json!({ "skypeToken": "new-skype", "expiresIn": 86399 });
        crate::test_support::Reply::json(200, json!({ "tokens": tokens }))
    });
    server.json("DELETE", &cc("leg"), 200, json!({}));
    call.call_leg = Some(cc("leg"));
    call.key = crate::calling::call_account::CallKey::of_store();
    assert!(media_runs(), "no media to stop");

    let left = tokio::spawn(call.leave());
    let renewal = tokio::time::timeout(limit, asked.recv()).await;
    renewal.expect("the renewal never went").unwrap();
    assert!(
        !media_runs(),
        "our media still ran while the sign-in was renewed"
    );
    assert!(server.requests_to(&cc("leg")).is_empty());
    answer.send(()).unwrap();
    let left = tokio::time::timeout(limit, left).await;
    left.expect("the hang-up never ended").unwrap().unwrap();
    let sent = server.requests_to(&cc("leg"));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("x-skypetoken"), Some("new-skype"));
}

#[tokio::test]
async fn leaving_an_sdes_call_stops_its_media_before_the_sign_in_is_renewed() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    let (call, from) = sdes_call_at(false).await;
    // (Its socket is open as long as anything of the media runs.)
    let runs = || std::net::UdpSocket::bind(from).is_err();
    leaves_with_its_media_stopped_first(&server, call, runs).await;
}

#[cfg(feature = "audio")]
#[tokio::test]
async fn leaving_a_webrtc_call_stops_its_microphone_before_the_sign_in_is_renewed() {
    use crate::calling::webrtc_audio::session_tests as media;
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = MockServer::start();
    // (A session's microphone here is a channel: open while it's read.)
    let mics = [media::give_devices(), media::give_devices()];
    let (la, lb) = (media::local(43, false).await, media::local(44, false).await);
    let offer_sdp = la.offer_sdp();
    let answer_sdp = lb.answer_sdp(&webrtc_audio::WebRtcOffer::parse(&offer_sdp).unwrap());
    let (_caller, ours) = media::call(la, lb, &offer_sdp, &answer_sdp).await;
    let mut call = active(notification(legacy(None)), None);
    call.webrtc = Some(ours);
    // (The caller's stays open all through: ours is the second.)
    let runs = || {
        mics.iter()
            .filter(|d| d.mic.send(Vec::new()).is_ok())
            .count()
            == 2
    };
    leaves_with_its_media_stopped_first(&server, call, runs).await;
    let open = mics.iter().filter(|d| d.mic.send(Vec::new()).is_ok());
    assert_eq!(open.count(), 1, "the caller's own microphone");
}

// --- TASK-1143: an answered call's mute, as the others are told it -----

/// An answered call whose attach's conversation answer has the endpoint
/// state link (`cc("conv/state")`).
fn stating_call() -> ActiveCall {
    ActiveCall::answered_for_tests(json!({ "updateEndpointState": cc("conv/state") }))
}

/// Each endpoint state sent: (isMuted, its sequence number), in order.
fn told(server: &MockServer) -> Vec<(bool, u64)> {
    server
        .requests_to(&cc("conv/state"))
        .iter()
        .map(|r| {
            let b = r.json();
            let s = &b["endpointState"];
            (
                s["state"]["isMuted"].as_bool().unwrap(),
                s["endpointStateSequenceNumber"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// A test server signed in, whose endpoint state link answers with
/// `first` (after `delay`), then 200 at once.
fn state_server(first: u16, delay: std::time::Duration) -> MockServer {
    let server = MockServer::start();
    server.sign_in();
    let n = std::sync::atomic::AtomicUsize::new(0);
    server.on("POST", &cc("conv/state"), move |_| {
        if n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            std::thread::sleep(delay);
            return crate::test_support::Reply::json(first, json!({}));
        }
        crate::test_support::Reply::json(200, json!({}))
    });
    server
}

// Teams' body (updateEndpointState): who we are, the state, a rising
// sequence number.
#[tokio::test]
async fn answered_mute_told_in_teams_body() {
    let server = state_server(200, std::time::Duration::ZERO);
    let call = stating_call();
    call.tell_mute(true).await.unwrap();
    call.tell_mute(false).await.unwrap();
    assert_eq!(told(&server), [(true, 1), (false, 2)]);
    let body = server.requests_to(&cc("conv/state"))[0].json();
    assert_eq!(body["from"]["id"], "8:orgid:me");
    assert_eq!(body["from"]["endpointId"], "ep-1");
}

// Two quick clicks, the first's request slow (and, the second time,
// failing): the last click's state is what stands, sent after the first;
// a click that a newer one overtook before its turn isn't sent at all.
#[tokio::test]
async fn answered_mute_told_last_after_quick_clicks() {
    for first in [200, 500] {
        let server = state_server(first, std::time::Duration::from_millis(400));
        let call = stating_call();
        let a = tokio::spawn(call.tell_mute(true));
        // The first is out (and slow) before the next clicks.
        while server.requests_to(&cc("conv/state")).is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let b = tokio::spawn(call.tell_mute(false));
        let c = tokio::spawn(call.tell_mute(true));
        let d = tokio::spawn(call.tell_mute(false));
        let first_went = a.await.unwrap();
        assert_eq!(first_went.is_ok(), first == 200, "{first}");
        for t in [b, c, d] {
            t.await.unwrap().unwrap();
        }
        assert_eq!(
            told(&server),
            [(true, 1), (false, 2)],
            "first answered {first}: not the last state at the end"
        );
    }
}

// A call answered without an attach (a legacy invitation) has no link:
// nothing is sent (its log says so once).
#[tokio::test]
async fn answered_mute_told_nowhere_without_the_link() {
    let server = state_server(200, std::time::Duration::ZERO);
    let call = active(notification(legacy(None)), Some(me())).with_endpoint_state(&auth().http);
    call.tell_mute(true).await.unwrap();
    // Nor a meeting answer whose links have none.
    let call = ActiveCall::answered_for_tests(json!({ "updateEndpointMetadata": cc("meta") }));
    call.tell_mute(true).await.unwrap();
    assert!(server.requests_to(CC).is_empty(), "{:?}", told(&server));
}

// A first request that never answers holds the later tells back for
// its limit only (not the client's minute): the next click is sent then,
// with a higher sequence number than the one that hangs.
#[tokio::test]
async fn answered_mute_told_after_a_request_that_never_answers() {
    let server = state_server(200, std::time::Duration::from_secs(30));
    let call = stating_call().with_tell_limit(std::time::Duration::from_millis(300));
    let started = std::time::Instant::now();
    let a = tokio::spawn(call.tell_mute(true));
    while server.requests_to(&cc("conv/state")).is_empty() {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    call.tell_mute(false).await.unwrap();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "the next click waited {:?} for a request that hangs",
        started.elapsed()
    );
    let hung = a.await.unwrap().unwrap_err().to_string();
    assert!(hung.contains("no answer"), "{hung}");
    assert_eq!(told(&server), [(true, 1), (false, 2)]);
}

// What else changes the mic tells what a placed call tells today: hold
// and "Don't use audio" send no endpoint state. Then a mute tells your
// mute alone, whatever those two say. (An answered call doesn't follow
// the meeting's mute yet: nothing to tell there.)
#[tokio::test]
async fn answered_mute_told_for_hold_and_no_audio_as_a_placed_calls() {
    let server = state_server(200, std::time::Duration::ZERO);
    let call = stating_call();
    call.set_held(true);
    assert!(told(&server).is_empty(), "hold told a state");
    call.set_no_audio(true);
    assert!(told(&server).is_empty(), "no audio told a state");
    call.tell_mute(false).await.unwrap();
    assert_eq!(told(&server), [(false, 1)], "your mute isn't what was told");
}

// --- TASK-1149: an answered call follows the meeting's mute -------------

/// An answered call whose conversation has the endpoint state link (and
/// the unmute link, with `unmute`), its server answering both.
fn meeting_muted_call(server: &MockServer, unmute: bool) -> ActiveCall {
    server.json("POST", &cc("conv/unmute"), 200, json!({}));
    let mut links = json!({ "updateEndpointState": cc("conv/state") });
    if unmute {
        links["unmute"] = json!(cc("conv/unmute"));
    }
    ActiveCall::answered_for_tests(links)
}

// Muted by the meeting: only ask_unmute (a click's) asks it, with Teams'
// body and no state told; telling the state (as storing the call or the
// meeting's own turns do) never asks.
#[tokio::test]
async fn answered_meeting_mute_asks_only_for_a_click() {
    let server = state_server(200, std::time::Duration::ZERO);
    let call = meeting_muted_call(&server, true);
    assert_eq!(call.endpoint_id(), Some("ep-1"));
    call.set_server_muted(true);
    assert!(call.can_ask_unmute());
    call.tell_mute(true).await.unwrap();
    call.tell_mute(false).await.unwrap();
    assert_eq!(told(&server), [(true, 1), (false, 2)]);
    assert!(
        server.requests_to(&cc("conv/unmute")).is_empty(),
        "a tell asked"
    );
    call.ask_unmute().expect("an ask").await.unwrap();
    let asked = server.requests_to(&cc("conv/unmute"));
    assert_eq!(asked.len(), 1, "the meeting wasn't asked");
    assert_eq!(
        asked[0].json(),
        json!({ "from": asked[0].json()["from"], "mediaTypes": ["audio"] })
    );
    assert_eq!(asked[0].json()["from"]["id"], "8:orgid:me");
    assert_eq!(
        told(&server),
        [(true, 1), (false, 2)],
        "the ask told a state"
    );
}

// The answered call's unmute link follows the conversation's updates the
// way a placed call's does: given, taken away, kept by an update without
// links; another call's update (its callback tag) and a link that isn't
// the service's change nothing / count as none. Without it nothing is
// asked.
#[tokio::test]
async fn answered_meeting_mute_link_follows_the_conversations_updates() {
    let server = state_server(200, std::time::Duration::ZERO);
    let mut call = meeting_muted_call(&server, false);
    call.set_server_muted(true);
    assert!(!call.can_ask_unmute());
    assert!(call.ask_unmute().is_none());
    // A recorded conversationUpdate's shape (trimmed), with the call's tag.
    let update = |links: serde_json::Value| {
        json!({ "callAgentPath": "conversation/conversationUpdate/", "callTag": "a1b2c3d4e5f6",
            "body": { "sequenceNumber": 12, "links": links } })
    };
    let allowed = update(json!({ "mute": cc("conv/mute"), "unmute": cc("conv/unmute") }));
    let mut other = allowed.clone();
    other["callTag"] = "0f3a9b2c4d5e".into();
    assert!(!call.apply_unmute_link(&other), "another call's update");
    assert!(!call.can_ask_unmute());
    assert!(call.apply_unmute_link(&allowed));
    call.ask_unmute().expect("an ask").await.unwrap();
    assert_eq!(server.requests_to(&cc("conv/unmute")).len(), 1);
    let mut bare = allowed.clone();
    bare["body"].as_object_mut().unwrap().remove("links");
    assert!(!call.apply_unmute_link(&bare));
    assert!(call.can_ask_unmute());
    for link in ["https://example.com/unmute", ""] {
        assert!(
            call.apply_unmute_link(&update(json!({ "unmute": link }))),
            "{link}"
        );
        assert!(call.ask_unmute().is_none(), "{link}");
        assert!(call.apply_unmute_link(&allowed));
    }
    assert!(call.apply_unmute_link(&update(json!({ "mute": cc("conv/mute") }))));
    assert!(call.ask_unmute().is_none());
    assert_eq!(
        server.requests_to(CC).len(),
        1,
        "{:?}",
        server.requests_to(CC)
    );
}

// The Mic button is shut only by the meeting: without a link but not muted
// by the meeting (a 1:1 call, a group call before its links come), it
// stays usable; muted by the meeting without the link it's shut, and
// opens at once when the link comes or the meeting lifts its mute. Our
// own mute isn't read at all: these calls have no media to mute, so the
// source says it (TASK-1149).
#[tokio::test]
async fn answered_cannot_unmute_self_only_when_the_meeting_muted_us() {
    let server = state_server(200, std::time::Duration::ZERO);
    let one_to_one = ActiveCall::answered_for_tests(json!({}));
    assert!(!one_to_one.cannot_unmute_self(), "a 1:1 call without links");
    let mut call = meeting_muted_call(&server, false);
    assert!(
        !call.cannot_unmute_self(),
        "no unmute link yet, not muted by the meeting"
    );
    call.set_server_muted(true);
    assert!(call.cannot_unmute_self());
    let update = |links: serde_json::Value| {
        json!({ "callAgentPath": "conversation/conversationUpdate/", "callTag": "a1b2c3d4e5f6",
            "body": { "sequenceNumber": 12, "links": links } })
    };
    assert!(call.apply_unmute_link(&update(json!({ "unmute": cc("conv/unmute") }))));
    assert!(!call.cannot_unmute_self(), "the link came");
    assert!(call.apply_unmute_link(&update(json!({ "mute": cc("conv/mute") }))));
    assert!(call.cannot_unmute_self());
    call.set_server_muted(false);
    assert!(!call.cannot_unmute_self(), "the meeting lifted its mute");
    assert!(server.requests_to(CC).is_empty());
    for (file, src) in [
        ("incoming.rs", include_str!("incoming.rs")),
        ("outgoing.rs", include_str!("outgoing.rs")),
    ] {
        let f = &src[src.find("pub fn cannot_unmute_self(").expect(file)..];
        let body = &f[..f.find("\n    }\n").expect(file)];
        assert!(
            !body.contains("is_muted()"),
            "{file}: our own mute never shuts the button"
        );
    }
}

// The meeting can be asked only when the ask can be sent: the unmute link
// without the call's conversation (no updateEndpointState: no client or
// token) can't, so a click leaves nothing pending.
#[test]
fn answered_meeting_mute_can_ask_only_what_it_can_send() {
    // (links) -> can ask
    let rows = [
        (
            json!({ "unmute": cc("conv/unmute"), "updateEndpointState": cc("conv/state") }),
            true,
        ),
        (json!({ "unmute": cc("conv/unmute") }), false),
        (json!({ "updateEndpointState": cc("conv/state") }), false),
    ];
    for (links, can) in rows {
        let call = ActiveCall::answered_for_tests(links.clone());
        assert_eq!(call.can_ask_unmute(), can, "{links}");
        assert_eq!(call.ask_unmute().is_some(), can, "{links}");
    }
}

// --- Recording consent of a meeting we were invited into (TASK-1200) ------

/// The attach's meetingDetails of a meeting whose recording needs our
/// agreement now (one runs).
fn consent_details(actively_required: bool) -> serde_json::Value {
    json!({
        "threadId": "19:meeting_x@thread.v2",
        "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": actively_required,
        },
    })
}

/// A meeting we were invited into whose recording asks our agreement,
/// with the conversation's publishState link when `link`.
fn consent_call(link: bool) -> ActiveCall {
    let mut n = notification(legacy(None));
    let links = if link {
        json!({ "publishState": cc("publish"), "updateEndpointMetadata": cc("meta") })
    } else {
        json!({ "updateEndpointMetadata": cc("meta") })
    };
    n.conversation = Some(json!({ "links": links }));
    n.meeting_details = Some(consent_details(true));
    active(n, Some(me()))
}

#[test]
fn an_answered_meeting_takes_its_recording_consent_from_the_attach() {
    use super::super::recording_consent::Consent;
    // Answered while a recording asks for our agreement: needed at once.
    let c = consent_call(true);
    assert!(
        c.recording_consent_required(),
        "the answered call's recording consent wasn't read"
    );
    let (details, consent) = c.recording_consent();
    assert!(details.enabled && details.actively_required);
    assert_eq!(consent, Consent::None);

    // Our agreement already in the attach's roster: nothing asked.
    let mut n = notification(legacy(None));
    n.meeting_details = Some(consent_details(true));
    n.initial_roster = Some(json!({ "8:orgid:me": { "publishedStates": [
        { "stateType": "consentToRecording" }
    ] } }));
    let c = active(n, Some(me()));
    assert!(!c.recording_consent_required());
    assert_eq!(c.recording_consent().1, Consent::Agreed);

    // Consent on, but no recording asks it yet; and a 1:1 call's attach
    // says nothing of it.
    let mut n = notification(legacy(None));
    n.meeting_details = Some(consent_details(false));
    assert!(!active(n, Some(me())).recording_consent_required());
    let c = active(notification(legacy(None)), Some(me()));
    assert!(!c.recording_consent_required());
    assert_eq!(c.recording_consent(), Default::default());

    // The recording notice with the answered call's consent: it asks, and
    // never says we agree by attending (what it said before: the window
    // had no consent for an answered call).
    let p = super::super::roster::Processing {
        recording: Some("8:orgid:other".into()),
        ..Default::default()
    };
    let (details, consent) = consent_call(true).recording_consent();
    let n = super::super::recording_consent::notice(
        &p,
        details,
        consent,
        "8:orgid:me",
        |_| "Grace".into(),
        "https://example.com/privacy",
    )
    .unwrap();
    assert!(!n.text.contains("By attending"), "{}", n.text);
    assert!(
        n.text.contains("You must agree to be included."),
        "{}",
        n.text
    );
}

#[test]
fn an_answered_meeting_follows_its_recording_consent_updates() {
    use super::super::recording_consent::Consent;
    // Consent on, nothing asked yet; then a recording starts.
    let mut n = notification(legacy(None));
    n.meeting_details = Some(consent_details(false));
    let mut c = active(n, Some(me()));
    let started = json!({ "meetingDetails": { "recordingConsentDetails": {
        "explicitRecordingConsentEnabled": true,
        "consentActivelyRequired": true,
    } } });
    assert!(c.apply_recording_consent(&started));
    assert!(c.recording_consent_required());
    assert!(!c.apply_recording_consent(&started), "nothing new");

    // Someone else's agreement isn't ours.
    let other = json!({ "body": { "participants": { "8:orgid:other": { "publishedStates": [
        { "stateType": "consentToRecording" }
    ] } } } });
    assert!(!c.apply_recording_consent(&other));
    assert!(c.recording_consent_required());

    // Ours, as the roster shows it.
    let ours = json!({ "body": { "participants": { "8:orgid:me": { "publishedStates": [
        { "stateType": "consentToRecording" }
    ] } } } });
    assert!(c.apply_recording_consent(&ours));
    assert!(!c.recording_consent_required());
    assert_eq!(c.recording_consent().1, Consent::Agreed);
}

// TASK-1200: an update kept while we answered may be older than the attach's
// answer, whose number is the conversation's.
#[test]
fn an_update_older_than_the_attach_changes_nothing_it_said_of_consent() {
    let update = |n: u64, asked: bool| {
        json!({ "callAgentPath": "conversation/conversationUpdate/", "body": {
            "sequenceNumber": n, "meetingDetails": consent_details(asked) } })
    };
    let attached = |details: Option<serde_json::Value>| {
        let mut n = notification(legacy(None));
        n.conversation = Some(json!({ "links": {}, "sequenceNumber": 5 }));
        n.meeting_details = details;
        active(n, Some(me()))
    };
    let mut c = attached(Some(consent_details(true)));
    assert!(c.recording_consent_required());
    c.apply_recording_consent(&update(4, false));
    assert!(
        c.recording_consent_required(),
        "an older one opened the mic"
    );
    c.apply_recording_consent(&update(6, false));
    assert!(!c.recording_consent_required());

    // An attach that says nothing of it: the update does.
    let mut c = attached(None);
    c.apply_recording_consent(&update(4, true));
    assert!(c.recording_consent_required(), "nobody is asked");
}

#[tokio::test]
async fn an_answered_meeting_publishes_its_consent_over_its_own_link() {
    use super::super::recording_consent::Consent;
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", &cc("publish"), 200, json!({}));
    let mut c = consent_call(true);
    let op = c.publish_recording_consent_op(&auth(), true);
    let (_, consent) = op.run(&mut c).await.unwrap();
    assert_eq!(consent, Consent::Agreed);
    assert!(!c.recording_consent_required());
    let sent = server.requests_to(&cc("publish"));
    assert_eq!(sent.len(), 1);
    let body = sent[0].json();
    assert_eq!(body["publishedState"]["stateType"], "consentToRecording");
    assert_eq!(body["publishedState"]["sequenceNumber"], 1);
    assert_eq!(body["from"]["id"], "8:orgid:me");

    // No: declined, as Teams has it (mic, camera and sharing stay shut).
    let mut c = consent_call(true);
    let op = c.publish_recording_consent_op(&auth(), false);
    let (_, consent) = op.run(&mut c).await.unwrap();
    assert_eq!(consent, Consent::Declined);
    assert!(c.recording_consent_required());
    assert_eq!(
        server.requests_to(&cc("publish"))[1].json()["publishedState"]["stateType"],
        "denyConsentToRecording"
    );

    // A refused publish changes nothing.
    server.json("POST", &cc("publish"), 500, json!({}));
    let mut c = consent_call(true);
    let op = c.publish_recording_consent_op(&auth(), true);
    assert!(op.run(&mut c).await.is_err());
    assert!(c.recording_consent_required());

    // Without the conversation's link nothing is sent, and the mic stays
    // shut: the window says why.
    let mut c = consent_call(false);
    let op = c.publish_recording_consent_op(&auth(), true);
    let e = op.run(&mut c).await.unwrap_err();
    assert!(
        e.to_string().contains("doesn't take recording consent"),
        "{e}"
    );
    assert!(c.recording_consent_required());
    assert_eq!(server.requests_to(&cc("publish")).len(), 3);
}

// Codex on #1131: Raise hand and reactions in a meeting that called us in,
// with a joined meeting's bodies, over the answered call's own links.
#[tokio::test]
async fn an_answered_meeting_takes_our_hand_and_reactions_over_its_own_links() {
    let server = MockServer::start();
    server.sign_in();
    server.json(
        "POST",
        &cc("publish"),
        200,
        json!({ "publishStateResponse": { "stateId": "hand-1" } }),
    );
    server.json("POST", &cc("remove"), 200, json!({}));
    server.json("POST", &cc("message"), 200, json!({}));
    let call = |links: serde_json::Value| {
        let mut n = notification(legacy(None));
        n.conversation = Some(json!({ "links": links }));
        active(n, Some(me()))
    };
    let mut c = call(json!({
        "publishState": cc("publish"), "removeState": cc("remove"), "sendMessage": cc("message"),
    }));
    let op = c.raise_hand_op(&auth(), true, 9);
    op.run(&mut c).await.unwrap();
    assert_eq!(c.hand.as_deref(), Some("hand-1"));
    let up = server.requests_to(&cc("publish"))[0].json();
    assert_eq!(up["from"]["id"], "8:orgid:me");
    assert_eq!(
        up["publishedState"],
        json!({ "content": { "skinTone": 5 }, "level": "user", "stateType": "raiseHands", "sequenceNumber": 1 })
    );
    // The roster's id doesn't replace the one we know.
    c.note_hand(Some("other".into()));
    let op = c.raise_hand_op(&auth(), false, 0);
    op.run(&mut c).await.unwrap();
    assert_eq!(c.hand, None);
    let down = server.requests_to(&cc("remove"))[0].json();
    assert_eq!(down["scope"], "specified");
    assert_eq!(down["stateIds"], json!(["hand-1"]));
    assert_eq!(down["sequenceNumber"], 2);
    // Lowering one whose id never came is refused, not sent.
    let op = c.raise_hand_op(&auth(), false, 0);
    let e = op.run(&mut c).await.unwrap_err();
    assert!(e.to_string().contains("isn't known yet"), "{e}");
    assert_eq!(server.requests_to(&cc("remove")).len(), 1);

    c.send_reaction_request(&auth(), "heart", 2).await.unwrap();
    let sent = server.requests_to(&cc("message"))[0].json();
    assert_eq!(sent["from"]["id"], "8:orgid:me");
    assert_eq!(sent["messageContent"][0]["type"], "Reaction");
    assert_eq!(
        sent["messageContent"][0]["payload"]["values"][0]["name"],
        "heart"
    );

    // Without the links nothing is sent, and it says so.
    let mut c = call(json!({}));
    for up in [true, false] {
        let op = c.raise_hand_op(&auth(), up, 0);
        let e = op.run(&mut c).await.unwrap_err();
        assert!(e.to_string().contains("doesn't take raised hands"), "{e}");
    }
    let e = c
        .send_reaction_request(&auth(), "like", 0)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("doesn't take reactions"), "{e}");
}

#[tokio::test]
async fn a_meeting_answered_while_its_recording_asks_consent_starts_muted() {
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    server.json("POST", &cc("answer"), 200, json!({}));
    server.json("POST", &cc("accept"), 200, json!({}));
    let mut call = IncomingCall::parse(&legacy(Some(&sdes_offer())).to_string()).unwrap();
    call.notification.as_mut().unwrap().meeting_details = Some(consent_details(true));
    // Asked with video and the mic on: answered muted, without video.
    let active = auth().answer(call, true, true).await.unwrap();
    // (Its SDES mic's mute: this test's media has no candidate to reach.)
    assert!(
        active
            .sdes_mic
            .muted
            .load(std::sync::atomic::Ordering::SeqCst),
        "answered with the mic open while the recording asks consent"
    );
    assert!(active.recording_consent_required());
    let accept = server.requests_to(&cc("accept"))[0].json();
    assert_eq!(
        accept["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio"])
    );

    // Without a recording to agree to it answers as asked.
    let mut call = IncomingCall::parse(&legacy(Some(&sdes_offer())).to_string()).unwrap();
    call.notification.as_mut().unwrap().meeting_details = Some(consent_details(false));
    let active = auth().answer(call, false, true).await.unwrap();
    assert!(
        !active
            .sdes_mic
            .muted
            .load(std::sync::atomic::Ordering::SeqCst)
    );
}

/// TASK-1200: a meeting answered while its recording asks our agreement
/// answers on a mute of its own, shut: an unmute click between the answer
/// and connected (on the flag handed in by whoever answers, the window not
/// yet knowing of the consent) opens nothing.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_click_while_a_consent_gated_answer_connects_opens_nothing() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    let server = MockServer::start();
    server.sign_in();
    let _ep = Endpoint::set();
    accept_with_leg(&server);
    server.json("POST", &cc("answer-c"), 200, json!({}));
    let caller = webrtc_audio::LocalAudio::prepare(&Default::default())
        .await
        .unwrap();
    let offer = caller.offer_sdp();
    let mut invitation = legacy(Some(&offer));
    invitation["callInvitation"]["links"]["mediaAnswer"] = json!(cc("answer-c"));
    let mut call = IncomingCall::parse(&invitation.to_string()).unwrap();
    call.notification.as_mut().unwrap().meeting_details = Some(consent_details(true));
    // Answered with the mic on, the handed flag unmuted.
    let mute = Arc::new(AtomicBool::new(false));
    let handed = mute.clone();
    let answering = tokio::spawn(async move {
        webrtc_audio::with_call_mute(handed, auth().answer(call, true, true)).await
    });
    let answer = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        loop {
            if let Some(r) = server.requests_to(&cc("answer-c")).first() {
                break r.json();
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("our answer is posted");
    // Connecting: an unmute click (the window's flag) before the media is up.
    mute.store(false, SeqCst);
    let sdp = answer["mediaAnswer"]["mediaContent"]["blob"]
        .as_str()
        .expect("an SDP answer")
        .to_string();
    let ours = webrtc_audio::WebRtcOffer::parse(&sdp).expect("a DTLS-SRTP answer");
    let theirs = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        webrtc_audio::WebRtcAudioSession::start_as_offerer(caller, ours),
    )
    .await
    .expect("the caller connects in time")
    .expect("the caller's media connects");
    let active = tokio::time::timeout(std::time::Duration::from_secs(30), answering)
        .await
        .expect("answered in time")
        .unwrap()
        .expect("the call is answered");
    assert!(
        active.webrtc.as_ref().unwrap().is_muted(),
        "a click while the consent-gated answer connected opened the mic"
    );
    assert!(
        !active.mute_flag().is_some_and(|f| Arc::ptr_eq(&f, &mute)),
        "the consent-gated answer took the window's flag"
    );
    assert!(active.recording_consent_required());
    // Our acceptance says the mic is off; no video was accepted.
    let accept = server.requests_to(&cc("accept"))[0].json();
    assert_eq!(
        accept["callAcceptance"]["acceptedCallModalities"],
        json!(["Audio"])
    );
    drop(theirs);
}

/// A recording that begins asking for our agreement stops our camera and
/// sharing with the change itself, whatever the app shows of them by then
/// (TASK-1200, Codex on #1139). Nothing else a meeting says does.
#[cfg(all(feature = "audio", feature = "screencast"))]
#[tokio::test]
async fn a_recording_that_asks_stops_an_answered_calls_camera_and_share() {
    use crate::calling::webrtc_audio::session_tests as media;
    use crate::calling::{camera::AVATAR_DEVICE, screencast::ScreenCapture};
    let (la, lb) = (media::local(53, true).await, media::local(54, true).await);
    let offer_sdp = la.offer_sdp_with_video();
    let offer = webrtc_audio::WebRtcOffer::parse(&offer_sdp).unwrap();
    let answer_sdp = lb.answer_sdp_with(&offer, true);
    let (_theirs, ours) = media::call(la, lb, &offer_sdp, &answer_sdp).await;
    let mut c = active(notification(legacy(None)), None);
    c.webrtc = Some(ours);
    // A drawn picture for both: no device is opened.
    let start = |c: &mut ActiveCall| {
        c.set_camera(true, Some(AVATAR_DEVICE.to_string())).unwrap();
        let (capture, frames) = ScreenCapture::from_camera(AVATAR_DEVICE).unwrap();
        c.start_share(capture, frames).unwrap();
        assert!(c.camera_on() && c.is_sharing());
    };
    let consent = |given: bool| {
        json!({ "meetingDetails": { "recordingConsentDetails": {
            "explicitRecordingConsentEnabled": true,
            "consentActivelyRequired": !given,
        } } })
    };
    start(&mut c);
    let other = json!({ "meetingDetails": { "meetingCapability": { "isRecapEnabled": true } } });
    c.apply_recording_consent(&other);
    c.apply_recording_consent(&consent(true));
    assert!(!c.recording_consent_required());
    assert!(c.camera_on() && c.is_sharing(), "stopped for nothing");

    assert!(c.apply_recording_consent(&consent(false)));
    assert!(c.recording_consent_required());
    assert!(!c.camera_on(), "the camera sends on unasked");
    assert!(!c.is_sharing(), "the share goes on unasked");

    // No longer asked: nothing comes back by itself, and both start again.
    assert!(c.apply_recording_consent(&consent(true)));
    assert!(!c.camera_on() && !c.is_sharing());
    start(&mut c);
}
