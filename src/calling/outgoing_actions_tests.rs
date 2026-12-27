// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a placed call's actions do when they are refused, answered late or
//! told only part (outgoing.rs, TASK-0657.07), over the local test server
//! as outgoing_net_tests.rs: what is sent, that a refusal here sends
//! nothing, and what the call is afterwards.

use super::super::call_request::Applied;
use super::super::content_sharing::{Session, SessionLinks};
use super::test_call::{CONV, LEG, call, l, leg, me, me_mri};
use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::{Value, json};

const NOT_TEAMS: &str = "https://evil.example.com/conv/c1/x/";

/// Azure AD's token endpoint (a renewal).
const LOGIN: &str = "https://login.microsoftonline.com/";

/// A signed-in account whose conversation links all answer 200 `{}`.
fn server() -> MockServer {
    let server = MockServer::start();
    server.sign_in();
    for m in ["POST", "PUT", "DELETE"] {
        server.json(m, CONV, 200, json!({}));
        server.json(m, LEG, 200, json!({}));
    }
    server
}

/// Our side of a connected call, as a meeting's or a 1:1's, that gets each
/// speaker's own audio (`per_speaker`) or the mix; and the other side,
/// which has to stay.
#[cfg(feature = "audio")]
async fn media(
    n: u32,
    meeting: bool,
    per_speaker: bool,
) -> (WebRtcAudioSession, WebRtcAudioSession) {
    use super::super::webrtc_audio::{session_tests, with_unmixed};
    let mut la = session_tests::local(n, meeting).await;
    let mut lb = session_tests::local(n + 1, meeting).await;
    (la.meeting, lb.meeting) = (meeting, meeting);
    let offer = match meeting {
        true => la.offer_sdp_meeting(),
        false => la.offer_sdp(),
    };
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    let answer = match meeting {
        true => lb.answer_sdp_meeting(&offer, &parsed),
        false => lb.answer_sdp(&parsed),
    };
    let mut answer = with_unmixed(&answer, per_speaker);
    if meeting {
        // The data stream a meeting's media processor names on its last
        // line: with it the session runs a meeting's control plane.
        answer.push_str("a=x-source-streamid:5\r\n");
    }
    session_tests::call(la, lb, &offer, &answer).await
}

fn err_text<T>(r: Result<T>) -> String {
    match r {
        Ok(_) => panic!("expected an error"),
        Err(e) => format!("{e:#}"),
    }
}

/// How many requests went to the conversation's link `name`.
fn sent(server: &MockServer, name: &str) -> usize {
    server.requests_to(&l(name)).len()
}

/// What an operation says once its answer is applied to the call as it is
/// by then.
fn settled<T: 'static>(
    call: &mut OutgoingCall,
    apply: impl FnOnce(&mut OutgoingCall) -> Applied<OutgoingCall, T>,
) -> Result<T> {
    match apply(call) {
        Applied::Done(r) => r,
        Applied::Then(_) => panic!("one step"),
    }
}

// --- Language groups ------------------------------------------------------

/// A refusal Teams doesn't try again (another status, or a 404 or 500
/// without its sub codes) fails at once, after one request; a link that
/// isn't Teams' gets none.
#[tokio::test]
async fn joining_a_language_group_that_is_refused_is_asked_once() {
    let server = server();
    let mut c = call();
    for (n, status) in [403, 404, 500].into_iter().enumerate() {
        server.on("POST", &l("joinMeetingGroup"), move |_| {
            Reply::json(status, json!({ "subCode": 1 }))
        });
        let e = err_text(c.join_meeting_group("French").await);
        assert!(
            e.contains(&format!("Join meeting group failed: HTTP {status}")),
            "{e}"
        );
        assert_eq!(sent(&server, "joinMeetingGroup"), n + 1, "{status}");
    }
    c.group_links.0 = Some(NOT_TEAMS.into());
    let e = err_text(c.join_meeting_group("French").await);
    assert!(e.contains("not a Teams service link"), "{e}");
    assert_eq!(server.requests().len(), 3, "nothing sent elsewhere");
}

// --- Admission from the lobby ---------------------------------------------

/// An admission that names nothing: we're in, what only the meeting gives
/// (admitting, muting, roles…) is refused here with nothing sent, and what
/// the lobby's join gave already goes on where it was.
#[tokio::test]
async fn an_admission_that_names_nothing_keeps_what_the_join_gave() {
    let server = server();
    let mut c = call();
    c.in_lobby = true;
    c.thread_id = String::new();
    c.lobby_thread = Some("19:lobby@thread.v2".into());
    c.capability.locked = true;
    c.event.phase = "staging".into();
    c.publish_mute(true).await.unwrap();

    c.admit_from_lobby(&json!({}));
    assert!(!c.in_lobby());
    assert_eq!(c.thread(), "", "the meeting's chat isn't named yet");
    assert_eq!(c.lobby_thread(), Some("19:lobby@thread.v2"));
    assert_eq!(c.controller.as_deref(), Some(CONV));
    assert!(c.capability().locked);
    assert_eq!(c.event().phase, "staging");

    // Given up: nothing goes to the lobby's links.
    let before = server.requests().len();
    assert!(err_text(c.admit("8:orgid:x", "X", false).await).contains("no lobby to admit from"));
    assert!(err_text(c.admit_all().await).contains("no lobby to admit from"));
    assert!(err_text(c.remove("8:orgid:x", "X").await).contains("can't remove people"));
    assert!(err_text(c.mute_all().await).contains("can't mute others"));
    assert!(err_text(c.set_role("8:orgid:x", "presenter").await).contains("can't change roles"));
    assert!(err_text(c.participants().await).contains("No participant list"));
    assert!(err_text(c.send_reaction("like", 0).await).contains("doesn't take reactions"));
    assert!(!c.can_ask_unmute());
    assert_eq!(server.requests().len(), before, "a refusal sends nothing");

    // Kept: our endpoint state, its count going on, and raised hands.
    c.publish_mute(false).await.unwrap();
    let states = server.requests_to(&l("updateEndpointState"));
    assert_eq!(states.len(), 2);
    assert_eq!(states[1].json(), endpoint_state_body(&me(), false, 2));
    c.raise_hand(true).await.unwrap();
    assert_eq!(sent(&server, "publishState"), 1);
}

/// The chat named on admission is the meeting's only when it is a chat's
/// thread, and only while none is known.
#[test]
fn an_admission_names_the_meetings_chat_only_by_a_thread() {
    let _server = server();
    let named = |id: &str| json!({ "activeModalities": { "groupChat": { "threadId": id } } });
    let mut c = call();
    c.thread_id = String::new();
    c.admit_from_lobby(&named("48:notes"));
    assert_eq!(c.thread(), "", "not a chat's thread");
    c.admit_from_lobby(&named("19:meeting_named@thread.v2"));
    assert_eq!(c.thread(), "19:meeting_named@thread.v2");
    c.admit_from_lobby(&named("19:meeting_other@thread.v2"));
    assert_eq!(c.thread(), "19:meeting_named@thread.v2");
}

/// Let into a town hall: the admission's own live state is the call's.
#[test]
fn an_admission_to_a_town_hall_brings_its_live_state() {
    let _server = server();
    let mut c = call();
    c.admit_from_lobby(&json!({ "meetingDetails": { "meetingCapability": {
        "forceAttendeeStreaming": true,
        "meetingLiveState": { "phase": "live", "seqNum": 6 },
    } } }));
    let e = c.event();
    assert!(e.town_hall);
    assert_eq!((e.phase.as_str(), e.seq), ("live", 6));
}

// --- An event's updates ---------------------------------------------------

/// The layout's sequence number counts wherever the update has it, never
/// goes back, and isn't made up when the update has none: our next layout
/// is numbered from it.
#[tokio::test]
async fn our_next_layout_is_numbered_from_the_highest_one_seen() {
    let server = server();
    let mut c = call();
    let layout = |kind: &str, seq: Option<u64>| {
        let mut d = json!({ "layout": { "kind": kind, "participants": [] } });
        if let Some(n) = seq {
            d["sequenceNumber"] = n.into();
        }
        d
    };
    assert!(c.apply_event(&json!({ "layoutDetails": layout("SPEAKER", Some(7)) })));
    assert_eq!(c.layout_seq, 7);
    assert!(c.apply_event(&json!({ "body": { "layoutDetails": layout("GRID", Some(4)) } })));
    assert_eq!(c.event().layout.kind, "GRID");
    assert_eq!(c.layout_seq, 7, "an older number");
    assert!(c.apply_event(&json!({ "body": { "layoutDetails": layout("SIDEBYSIDE", None) } })));
    assert_eq!(c.layout_seq, 7, "no number");

    c.set_meeting_layout(&[]).await.unwrap();
    let sent = server.requests_to(&l("setMeetingLayout"));
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].text().contains("\"sequenceNumber\":7"),
        "{}",
        sent[0].text()
    );
    assert_eq!(c.layout_seq, 8);
}

/// One update that names everything (live state, layout, start time and
/// breakout managers) replaces all of it; one that names the live state
/// alone keeps the other three, and an empty manager list counts.
#[test]
fn an_update_replaces_only_what_it_names() {
    let _server = server();
    let mut c = call();
    let update = |phase: &str, managers: Value, rest: Value| {
        let mut v = rest;
        v["meetingDetails"] = json!({
            "meetingCapability": { "meetingLiveState": { "phase": phase, "seqNum": 1 } },
        });
        if !managers.is_null() {
            v["meetingDetails"]["breakoutDetails"] =
                json!({ "mainMeetingProperties": { "breakoutRoomManagers": managers } });
        }
        v
    };
    let everything = |kind: &str, start: &str| json!({ "layoutDetails": { "layout": { "kind": kind } }, "conversationStartTime": start });
    let first = "2026-12-08T10:00:01Z";
    assert!(c.apply_event(&update(
        "staging",
        json!([{ "id": "8:orgid:m" }]),
        everything("SPEAKER", first)
    )));
    assert!(c.apply_event(&update("live", Value::Null, json!({}))));
    let e = c.event();
    assert_eq!(e.phase, "live");
    assert_eq!(e.layout.kind, "SPEAKER");
    assert_eq!(e.conversation_start, first);
    assert_eq!(e.breakout_managers, ["8:orgid:m"]);

    let later = "2026-12-08T11:00:00Z";
    assert!(c.apply_event(&update("live", json!([]), everything("GRID", later))));
    let e = c.event();
    assert_eq!(e.layout.kind, "GRID");
    assert_eq!(e.conversation_start, later);
    assert!(e.breakout_managers.is_empty(), "the last manager removed");

    // Nothing of an event's: nothing changes.
    assert!(!c.apply_event(&json!({ "body": { "participants": {} } })));
    assert_eq!(c.event(), e);
}

// --- Joining the preheated call -------------------------------------------

/// The pre-join's answers go with the join's own request; a call that is
/// joined already sends nothing more, whichever way it is asked.
#[tokio::test]
async fn a_preheated_join_carries_the_pre_joins_answers_once() {
    use super::super::join_checks::JoinAnswers;
    let server = server();
    let mut c = call();
    c.preheated = true;
    c.metadata_link = None;
    let answers = JoinAnswers {
        captcha: Some(json!({ "answer": "abc" })),
        consent: true,
    };
    c.join_preheated_with(false, true, Some(&answers))
        .await
        .unwrap();
    assert!(!c.is_preheated());
    let state = server.requests_to(&l("updateEndpointState"));
    assert_eq!(state.len(), 1);
    let body = state[0].json();
    assert_eq!(body["captchaContent"], json!({ "answer": "abc" }));
    assert_eq!(body["publishedStates"][0]["stateType"], "consentToJoin");
    assert_eq!(
        body["endpointState"]["endpointProperties"]["preheatProperties"],
        0
    );
    assert!(body["endpointState"].get("state").is_none(), "not muted");

    c.join_preheated_with(true, true, Some(&answers))
        .await
        .unwrap();
    c.join_preheated_as_set(true, Some(&answers)).await.unwrap();
    assert_eq!(server.requests().len(), 1, "{:?}", server.requests());
}

/// The meeting refuses the join (its CAPTCHA answered wrong): the call
/// stays preheated and hidden, no metadata follows, and the next try is a
/// newer state with the new answers.
#[tokio::test]
async fn a_refused_preheated_join_stays_hidden_and_can_be_tried_again() {
    use super::super::join_checks::JoinAnswers;
    let server = server();
    server.sequence(
        "POST",
        &l("updateEndpointState"),
        vec![Reply::json(403, json!({})), Reply::json(200, json!({}))],
    );
    let mut c = call();
    c.preheated = true;
    c.metadata_link = None;
    let answer = |a: &str| JoinAnswers {
        captcha: Some(json!({ "answer": a })),
        consent: false,
    };
    let e = err_text(c.join_preheated_with(true, true, Some(&answer("a"))).await);
    assert!(e.contains("Join (preheated) failed: HTTP 403"), "{e}");
    assert!(c.is_preheated());
    c.join_preheated_with(true, true, Some(&answer("b")))
        .await
        .unwrap();
    assert!(!c.is_preheated());
    let sent = server.requests();
    assert_eq!(sent.len(), 2);
    let last = sent[1].json();
    assert_eq!(last["captchaContent"]["answer"], "b");
    assert_eq!(last["endpointState"]["endpointStateSequenceNumber"], 2);
    assert_eq!(last["endpointState"]["state"]["isMuted"], true);
}

// --- Taking control of a presentation --------------------------------------

/// A session we view, that can be taken over.
fn viewed(sequence: u64) -> Session {
    Session {
        correlation_id: "v1".into(),
        presenter: "8:orgid:presenter".into(),
        state: "{\"page\":1}".into(),
        sequence,
        links: SessionLinks {
            take_control: Some(l("takeControl")),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Refused, the presentation stays the presenter's and we go on viewing
/// it; a link that isn't Teams' gets no request.
#[tokio::test]
async fn a_refused_takeover_leaves_the_presenter_in_control() {
    let server = server();
    server.on("POST", &l("takeControl"), |_| Reply::text(403, "no"));
    let mut c = call();
    c.joined_content.insert("v1".into(), viewed(2));
    let e = err_text(c.take_content_control("v1").await);
    assert!(e.contains("403"), "{e}");
    assert!(c.my_content().is_none());
    assert_eq!(c.joined_content["v1"], viewed(2));
    assert_eq!(server.requests().len(), 1);

    let mut foreign = viewed(2);
    foreign.links.take_control = Some(NOT_TEAMS.into());
    c.joined_content.insert("v1".into(), foreign);
    let e = err_text(c.take_content_control("v1").await);
    assert!(e.contains("not a Teams service link"), "{e}");
    assert!(c.my_content().is_none());
    assert_eq!(server.requests().len(), 1, "nothing sent elsewhere");
}

/// The presentation ended while our takeover was out: there is nothing to
/// present, and the answer brings nothing back.
#[tokio::test]
async fn a_takeover_answered_after_the_presentation_ended_is_dropped() {
    let server = server();
    let mut c = call();
    c.joined_content.insert("v1".into(), viewed(2));
    let apply = c.take_content_control_op("v1").send().await;
    let end = json!({ "callAgentPath": "conversation/contentSharingEnd/", "body": { "contentSharing": {
        "contentSharingCorrelationId": "v1" } } });
    assert_eq!(c.content_event(&end), Some(("v1".into(), None)));
    let e = err_text(settled(&mut c, apply));
    assert!(e.contains("The presentation ended"), "{e}");
    assert!(c.my_content().is_none() && c.joined_content.is_empty());
    assert_eq!(sent(&server, "takeControl"), 1);
}

/// The state we present from is the newest: the answer's when it is newer
/// or has no number, the one an update brought meanwhile when the answer
/// is older; an answer that says nothing of it leaves it as it was.
#[tokio::test]
async fn a_takeover_presents_from_the_newest_state() {
    const HAD: &str = "{\"page\":1}";
    for (answer, state, sequence) in [
        (
            json!({ "sessionState": "new", "sequenceNumber": 6 }),
            "new",
            6,
        ),
        (
            json!({ "sessionState": "new", "sequenceNumber": 5 }),
            "new",
            5,
        ),
        (
            json!({ "sessionState": "old", "sequenceNumber": 4 }),
            HAD,
            5,
        ),
        (json!({ "sessionState": "new" }), "new", 5),
        (json!({ "sessionState": "", "sequenceNumber": 6 }), HAD, 6),
        (json!({}), HAD, 5),
        (Value::Null, HAD, 5),
    ] {
        let server = server();
        let reply = answer.clone();
        server.on("POST", &l("takeControl"), move |_| match &reply {
            Value::Null => Reply::text(200, "accepted"),
            r => Reply::json(200, r.clone()),
        });
        let mut c = call();
        c.joined_content.insert("v1".into(), viewed(5));
        let mine = c.take_content_control("v1").await.unwrap();
        assert_eq!(
            (mine.state.as_str(), mine.sequence),
            (state, sequence),
            "{answer}"
        );
        assert!(mine.mine, "{answer}");
        assert_eq!(mine.presenter, me_mri().to_ascii_lowercase());
        assert_eq!(c.my_content(), Some(&mine));
        assert!(c.joined_content.is_empty());
    }
}

// --- Media changes ---------------------------------------------------------

/// A meeting that sends each speaker's own audio while spatial audio is
/// off is asked for the mix again, when the call can renegotiate; one that
/// sends the mix, and a 1:1 call, are left as they are.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_meetings_audio_is_renegotiated_only_when_it_is_not_as_wanted() {
    use super::super::webrtc_audio::Reoffer;
    let server = server();
    for (n, meeting, per_speaker, change) in [
        (81, true, true, Some(Reoffer::Unmixed(false))),
        (83, true, false, None),
        (85, false, true, None),
    ] {
        let (ours, _theirs) = media(n, meeting, per_speaker).await;
        let mut c = call();
        c.media = Some(ours);
        assert_eq!(c.unmixed(), meeting && per_speaker, "{n}");
        assert_eq!(c.unmixed_change(), change, "{n}");
        c.renegotiation_link = None;
        assert_eq!(c.unmixed_change(), None, "{n}: no way to change it");
    }
    assert!(server.requests().is_empty(), "looking sends nothing");
}

/// A media change goes to the call's renegotiation link and waits for its
/// answer; refused there, nothing waits and it can be made again. Without
/// the link nothing goes out and nothing waits.
#[cfg(all(feature = "audio", feature = "video"))]
#[tokio::test]
async fn a_refused_media_change_is_not_waited_for() {
    use super::super::webrtc_audio::Reoffer;
    let server = server();
    let link = leg("mediaRenegotiation");
    let change = Reoffer::Unmixed(false);
    let (ours, _theirs) = media(87, true, true).await;
    let mut c = call();
    c.media = Some(ours);

    c.renegotiation_link = None;
    assert!(!c.can_reoffer());
    assert_eq!(c.share_blocker(), Some("no mediaRenegotiation link"));
    let e = err_text(c.offer_media(change).await);
    assert!(e.contains("can't renegotiate media"), "{e}");
    assert!(!c.reoffer_pending());
    assert!(server.requests().is_empty());

    c.renegotiation_link = Some(link.clone());
    server.sequence(
        "POST",
        &link,
        vec![Reply::json(403, json!({})), Reply::json(202, json!({}))],
    );
    let e = err_text(c.offer_media(change).await);
    assert!(e.contains("403"), "{e}");
    assert!(!c.reoffer_pending(), "refused: no answer will come");
    // One dropped for the other side's own change goes first.
    c.note_glare(change);
    assert!(c.glare_waiting());
    assert!(err_text(c.offer_media(change).await).contains("still waiting"));
    assert_eq!(c.take_glare_resend(), Some((change, true)));
    assert_eq!(server.requests_to(&link).len(), 1);
    c.offer_media(change).await.unwrap();
    assert_eq!(server.requests_to(&link).len(), 2);
    let (token, waiting) = c.pending_reoffer().expect("its answer is waited for");
    assert_eq!(waiting, change);
    // One at a time: another change isn't sent meanwhile.
    assert!(err_text(c.offer_media(change).await).contains("still waiting"));
    assert_eq!(server.requests_to(&link).len(), 2);
    // Its answer never comes: given up, by that change's own token only.
    assert_eq!(c.expire_reoffer(token + 1), None);
    assert_eq!(c.expire_reoffer(token), Some(change));
    assert!(!c.reoffer_pending());
}

/// A media description the old leg refuses after the call moved to another
/// one is no failure: the new leg is described as the move finishes.
#[tokio::test]
async fn the_old_legs_refusal_after_the_move_is_no_failure() {
    let server = server();
    server.json("POST", &l("updateMediaDescriptions"), 406, json!({}));
    let mut c = call();
    let late = c.describe_media_request(true, false);
    let owed = c.retarget(LegLinks {
        call_leg: leg("callLeg2"),
        keep_alive_secs: None,
        hold: None,
        transfer: None,
        replacement: None,
        renegotiation: None,
        media_descriptions: Some(leg("descriptions2")),
    });
    assert!(!owed, "nothing of ours is sending");
    late.await.unwrap();
    assert_eq!(sent(&server, "updateMediaDescriptions"), 1);
    // What the move didn't name stays; the next description goes to the
    // new leg.
    assert_eq!(c.hold_link, Some(leg("hold")));
    c.describe_media(false, false).await.unwrap();
    assert_eq!(server.requests_to(&leg("descriptions2")).len(), 1);
}

/// A 1:1 call describes its media to nobody until Teams' mixer takes it
/// over; then to the mixer. A link that comes later doesn't take the
/// mixer's place.
#[tokio::test]
async fn a_1_to_1_call_describes_its_media_once_a_mixer_has_it() {
    let server = server();
    let mut c = call();
    c.media_descriptions = None;
    c.describe_media(true, false).await.unwrap();
    assert!(!c.describes_media());
    assert!(server.requests().is_empty());

    assert!(c.adopt_media_descriptions(leg("mixer")));
    assert!(!c.adopt_media_descriptions(leg("another")));
    c.describe_media(true, false).await.unwrap();
    let sent = server.requests();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].url, leg("mixer"));
}

/// A call without media has no audio to turn on: it doesn't say it has.
#[test]
fn a_call_without_media_has_no_audio_on() {
    let _server = server();
    let c = call();
    c.set_no_audio(false);
    assert!(!c.audio_on() && !c.is_no_audio());
}

// --- Hold and hang up -----------------------------------------------------

/// Resumed, but held for another call while the request was out: the
/// service resumed it (its link is used up), our media stays held.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_resume_answered_after_a_newer_hold_leaves_the_media_held() {
    let server = server();
    let (ours, _theirs) = media(89, false, false).await;
    let mut c = call();
    c.media = Some(ours);
    c.set_held(true);
    c.resume_link = Some(leg("resume"));
    let apply = c.hold_op(false).send().await;
    c.queue().force_hold();
    settled(&mut c, apply).unwrap();
    assert_eq!(server.requests_to(&leg("resume")).len(), 1);
    assert!(c.is_held(), "held for the other call");
    assert_eq!(c.resume_link, None);
    // Ours alone to resume now: nothing more is sent.
    c.hold(false).await.unwrap();
    assert!(!c.is_held());
    assert_eq!(server.requests().len(), 1);
}

/// A town hall's viewer whose join gave no leave link hangs up its leg, as
/// any call.
#[tokio::test]
async fn a_stream_watcher_without_a_leave_link_ends_its_leg() {
    let server = server();
    let mut c = call();
    c.streaming = true;
    c.leave_link = None;
    c.hang_up().await.unwrap();
    let sent = server.requests();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        (sent[0].method.as_str(), &sent[0].url),
        ("DELETE", &leg("callLeg"))
    );
}

/// With no live Skype token a call that has only its end link isn't ended
/// there: it leaves its conversation with the IC3 token.
#[tokio::test]
async fn an_end_link_without_a_skype_token_is_left_alone() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = server();
    let mut ended = crate::test_support::signed_in_config();
    ended.set_skype_token("ended-skype".into(), Some(0));
    server.sign_in_with(ended);
    server.json("POST", LOGIN, 500, json!({}));
    let mut c = call();
    c.call_leg = None;
    c.key = crate::calling::call_account::CallKey::of_store()
        .with_own(crate::auth::StoredToken::new("ended-own".into(), Some(0)));
    c.hang_up().await.unwrap();
    assert!(server.requests_to(LEG).is_empty());
    let left = server.requests_to(&l("leave"));
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].header("authorization"), Some("Bearer test-ic3"));
}

/// While a failed join is watched for its late answer, the call's other
/// events are let by: the answer that comes after them is hung up.
#[tokio::test]
async fn a_failed_joins_other_events_do_not_end_the_watch_for_its_answer() {
    let server = server();
    let (tx, rx) = tokio::sync::broadcast::channel(8);
    end_late_leg(
        rx,
        "t1".into(),
        crate::auth::token_hosts::http_client(),
        "test-skype".into(),
    );
    let event = |path: &str, body: Value| event_hub::Event {
        kind: EventKind::Call,
        json: json!({ "callTag": "t1", "callAgentPath": path, "body": body }).to_string(),
        session: crate::auth::session(),
    };
    let answer = json!({ "callAcceptance": {
        "mediaContent": { "blob": "v=0" }, "links": { "callLeg": leg("lateLeg") } } });
    for e in [
        event("conversation/rosterUpdate/", json!({ "participants": {} })),
        event("call/acceptance/", answer),
    ] {
        assert!(tx.send(e).is_ok());
    }
    // (The watch ends, its receiver gone, once the leg's end was answered.)
    tx.closed().await;
    let ended = server.requests();
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(
        (ended[0].method.as_str(), &ended[0].url),
        ("DELETE", &leg("lateLeg"))
    );
}

/// The account's IC3 token gone too, a refused Skype token isn't tried a
/// second time: one request, and the refusal is told.
#[tokio::test]
async fn a_refused_skype_token_is_not_sent_again() {
    let _one = crate::auth::oauth::net_tests::ONE_AT_A_TIME.lock().await;
    let server = server();
    let mut config = crate::test_support::signed_in_config();
    config.set_ic3_token("ended-ic3".into(), Some(0));
    server.sign_in_with(config);
    server.json("POST", LOGIN, 500, json!({}));
    server.json("POST", &l("removeParticipant"), 401, json!({}));
    let e = err_text(call().remove("8:orgid:x", "X").await);
    assert!(e.contains("Remove failed: HTTP 401"), "{e}");
    let sent = server.requests_to(&l("removeParticipant"));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
    assert_eq!(sent[0].header("authorization"), None);
}

// --- Refusals that come after something newer ------------------------------

/// A refused Call me, room or presentation takes back only what it had
/// begun: one begun since stays.
#[tokio::test]
async fn a_late_refusal_leaves_what_was_begun_since() {
    let server = server();
    for link in ["addParticipantAndModality", "addModality"] {
        server.on("POST", &l(link), |_| Reply::text(403, "no"));
    }
    let mut c = call();
    let (first, second) = ("4:+15550100001", "4:+15550100002");
    let refused = c.call_me_back_op(first).send().await;
    let next = c.call_me_back_op(second);
    assert!(err_text(settled(&mut c, refused)).contains("Call me failed"));
    assert_eq!(c.call_me_pending(), Some(second));
    assert!(next.run(&mut c).await.is_err());
    assert_eq!(c.call_me_pending(), None, "its own refusal");

    let room = |n: u8| format!("8:orgid:00000000-0000-0000-0000-0000000000{n:02}");
    let refused = c.add_room_op(&room(1), "One", None, false).send().await;
    let next = c.add_room_op(&room(2), "Two", None, false);
    assert!(err_text(settled(&mut c, refused)).contains("Adding the room failed"));
    assert_eq!(c.room_pending, Some(room(2)));
    assert!(next.run(&mut c).await.is_err());
    assert_eq!(c.room_pending, None);

    let board = || json!({ "contentType": "whiteboard" });
    let refused = c
        .start_content_sharing_op(board(), "One", None)
        .send()
        .await;
    let _next = c.start_content_sharing_op(board(), "Two", None);
    assert!(settled(&mut c, refused).is_err());
    assert_eq!(c.my_content().map(|m| m.subject.as_str()), Some("Two"));
}

// --- What the updates say of presentations --------------------------------

/// The start of our presentation may name no session of its own and bring
/// no state: it is ours, with the state we gave. Another event is none.
#[test]
fn a_started_presentation_keeps_the_state_we_gave() {
    let _server = server();
    let mut c = call();
    let _op = c.start_content_sharing_op(json!({}), "Board", Some("mine"));
    assert_eq!(
        c.content_started(&json!({ "callAgentPath": "conversation/rosterUpdate/" })),
        None
    );
    assert!(c.my_content().is_some());
    let started = json!({ "callAgentPath": "conversation/addModalitySuccess/", "body": { "contentSharing": {
        "sessionId": "s1", "links": { "updateSessionState": l("updateSessionState") } } } });
    let s = c.content_started(&started).expect("ours").unwrap();
    assert_eq!((s.session_id.as_str(), s.state.as_str()), ("s1", "mine"));
    assert_eq!(s.links.update_state, Some(l("updateSessionState")));
}

/// An update without a number is the latest; one of a session we don't
/// view is passed on and nothing is kept of it. That we present ourselves
/// (from another device) isn't someone else's takeover.
#[test]
fn updates_of_viewed_and_other_presentations() {
    let _server = server();
    let mut c = call();
    c.joined_content.insert("v1".into(), viewed(5));
    let update = |corr: &str| {
        json!({ "callAgentPath": "conversation/contentSharingUpdate/", "body": { "contentSharing": {
            "contentSharingCorrelationId": corr, "sessionState": "now" } } })
    };
    let told = |corr: &str| Some((corr.to_string(), Some("now".to_string())));
    assert_eq!(c.content_event(&update("v1")), told("v1"));
    assert_eq!(c.joined_content["v1"].state, "now");
    assert_eq!(c.content_event(&update("v2")), told("v2"));
    assert_eq!(c.joined_content.len(), 1);

    let ours =
        json!({ "contentSharing": { "contentSharingCorrelationId": "v1", "presenter": me_mri() } });
    assert_eq!(c.content_presenter(&ours), None);
    assert_eq!(c.joined_content["v1"].presenter, "8:orgid:presenter");
    assert_eq!(c.joined_content["v1"].presenter_updates, 0);
}

/// A join whose answer isn't JSON leaves the session as it was offered.
#[tokio::test]
async fn joining_a_presentation_answered_without_json_keeps_its_state() {
    let server = server();
    server.on("POST", &l("join"), |_| Reply::text(200, "accepted"));
    let mut c = call();
    let mut offered = viewed(3);
    offered.join_link = Some(l("join"));
    let s = c.join_content(offered).await.unwrap();
    assert_eq!((s.state.as_str(), s.sequence), ("{\"page\":1}", 3));
    assert!(c.joined_content.contains_key("v1"));
}

// --- States ----------------------------------------------------------------

/// Sign language mode without the links it needs: refused, with only what
/// can still go out sent (the earlier state's removal).
#[tokio::test]
async fn sign_language_states_without_their_links_are_refused() {
    let server = server();
    let mut c = call();
    c.sign_state_id = Some("s-1".into());
    c.state_links.1 = None;
    let e = err_text(c.sign_language_state(None).await);
    assert!(e.contains("doesn't take sign language states"), "{e}");
    assert!(server.requests().is_empty());

    let mut c = call();
    c.sign_state_id = Some("s-1".into());
    c.state_links.0 = None;
    let on = Some(("dhhSigner", json!({})));
    let e = err_text(c.sign_language_state(on).await);
    assert!(e.contains("doesn't take sign language states"), "{e}");
    assert_eq!(c.sign_state_id, None);
    let sent = server.requests();
    assert_eq!(sent.len(), 1, "the earlier state's removal");
    assert_eq!(sent[0].url, l("removeState"));
    assert_eq!(sent[0].json()["stateIds"], json!(["s-1"]));
}

/// Yes to being recorded is published and kept; a roster that doesn't name
/// us, or says we didn't answer while we hadn't, changes nothing.
#[tokio::test]
async fn agreeing_to_be_recorded_is_published_and_kept() {
    use super::super::recording_consent::Consent;
    let server = server();
    let mut c = call();
    let roster =
        |who: &str| json!({ "roster": { "participants": { who: { "publishedStates": [] } } } });
    assert!(!c.apply_recording_consent(&roster(&me_mri())));
    assert!(!c.apply_recording_consent(&roster("8:orgid:other")));
    assert_eq!(c.recording_consent().1, Consent::None);
    c.publish_recording_consent(true).await.unwrap();
    assert_eq!(c.recording_consent().1, Consent::Agreed);
    let body = server.requests_to(&l("publishState"))[0].json();
    assert_eq!(body["publishedState"]["stateType"], "consentToRecording");
    assert!(!c.apply_recording_consent(&roster("8:orgid:other")));
    assert_eq!(c.recording_consent().1, Consent::Agreed);
}

/// Our network strength is our endpoint's state, numbered after the last;
/// a call that takes no states is told nothing.
#[tokio::test]
async fn our_network_strength_is_an_endpoint_state() {
    let server = server();
    let mut c = call();
    c.network_state_op(1).run(&mut c).await.unwrap();
    let state = server.requests_to(&l("publishState"))[0].json()["publishedState"].clone();
    assert_eq!(state["level"], "endpoint");
    assert_eq!(state["stateType"], super::super::roster::NETWORK_STATE);
    assert_eq!(state["sequenceNumber"], 1);
    assert_eq!(
        state["content"],
        super::super::network_quality::report_content("part-1", 1)
    );
    c.state_links.0 = None;
    let e = err_text(c.network_state_op(1).run(&mut c).await);
    assert!(e.contains("doesn't take published states"), "{e}");
    assert_eq!(server.requests().len(), 1);
}

/// Restart event asks for Teams' restarting phase, by the live state's
/// number; a meeting without a green room is asked nothing.
#[tokio::test]
async fn restarting_an_event_asks_for_its_phase() {
    let server = server();
    let mut c = call();
    c.event.seq = 5;
    c.restart_event_op().run(&mut c).await.unwrap();
    let body = server.requests_to(&l("updateMeetingLiveState"))[0].json();
    assert_eq!(
        body["meetingLiveState"],
        json!({ "phase": "restarting", "sequenceNumber": 5 })
    );
    c.live_state_link = None;
    let e = err_text(c.restart_event_op().run(&mut c).await);
    assert!(e.contains("no green room"), "{e}");
    assert_eq!(server.requests().len(), 1);
}

// --- What the updates say of the meeting -----------------------------------

/// Dialling in turned off mid-meeting: the numbers are kept, but Phone
/// audio isn't offered.
#[test]
fn phone_audio_goes_when_the_meeting_turns_dialling_in_off() {
    let _server = server();
    let mut c = call();
    let details = |allowed: bool| {
        json!({ "meetingCapability": {
            "allowPstnConferencing": allowed, "pstnConferencingDialOutType": "Enabled" } })
    };
    let mut on = details(true);
    on["pstnDetails"] = json!({ "acpMcuInfo": { "settings": {
        "tollNumber": "+15550100001", "participantPasscode": "123" } } });
    assert!(c.apply_phone_audio(&json!({ "meetingDetails": on })));
    assert!(c.phone_audio().available);
    assert!(c.apply_phone_audio(&json!({ "meetingDetails": details(false) })));
    assert!(!c.phone_audio().available);
    assert!(c.dial_in().is_some());
}

/// A timer changed under the same number is taken too.
#[test]
fn a_timer_changed_under_the_same_number_is_taken() {
    let _server = server();
    let mut c = call();
    let timer = |at: &str| {
        json!({ "meetingStates": { "timer": { "sequenceNumber": 3,
            "value": { "data": "{}", "lastEditTime": at } } } })
    };
    assert!(c.apply_timer(&timer("2026-12-01T10:00:00.000Z")));
    let before = c.timers().clone();
    assert!(c.apply_timer(&timer("2026-12-01T10:05:00.000Z")));
    assert_eq!(c.timers().sequence, 3);
    assert_ne!(c.timers(), &before);
}

/// A town hall's roster that names neither us nor a stream leaves our
/// place and the stream as they were.
#[test]
fn a_town_halls_other_rosters_change_nothing() {
    let _server = server();
    let mut c = call();
    c.streaming = true;
    c.in_lobby = true;
    let roster = json!({ "body": { "participants": { "8:orgid:other": { "endpoints": {} } } } });
    assert!(!c.apply_stream(&roster));
    assert!(c.in_lobby());
    assert!(c.stream().is_none());
}

/// A recorder's leaving told twice is one leaving: back in the call, it is
/// asked about anew.
#[test]
fn a_recorders_leaving_told_twice_is_undone_by_its_return() {
    let _server = server();
    let mut c = call();
    let gone = |version: u64| json!({ "body": { "participants": { "28:rec": { "state": "inactive", "version": version } } } });
    let full = json!({ "body": { "participants": { "28:rec": { "state": "active", "version": 3,
        "endpoints": { "e1": { "endpointMetadata": { "__platform": { "recording": { "compliance": {
            "state": "Active", "targets": { "x": "8:orgid:ann" } } } } } } } } } } });
    c.note_compliance(&full);
    c.note_compliance(&gone(4));
    c.note_compliance(&gone(5));
    assert_eq!(c.departed_bots, ["28:rec"]);
    c.note_compliance(&json!({ "body": { "participants": {
        "28:rec": { "details": { "displayName": "" }, "state": "active" } } } }));
    assert!(c.departed_bots.is_empty());
    assert!(c.joined_compliance().is_empty());
    assert_eq!(c.reduced_bots(), ["28:rec"]);
}

// --- Who and what a call names ---------------------------------------------

/// A 1:1 chat names its other member only between two people's ids.
#[test]
fn a_chat_that_names_no_other_person_names_nobody() {
    let id = "00000000-0000-0000-0000-000000000001";
    assert_eq!(
        callee_mri_for_chat(&format!("19:_{id}@unq.gbl.spaces"), id),
        None
    );
    assert_eq!(one_to_one_chat_id("me", id), None);
    assert_eq!(one_to_one_chat_id(id, "you"), None);
    assert_eq!(one_to_one_chat_id(id, id), None);
}

/// Answers and updates that leave out what is read from them give none.
#[test]
fn what_an_answer_leaves_out_is_not_made_up() {
    let organizer = |o: &str, t: &str| {
        meeting_organizer(&json!({ "meetingInfo": { "organizerId": o, "tenantId": t } }))
    };
    assert_eq!(organizer("o", "t").as_deref(), Some("o@t"));
    assert_eq!(organizer("", "t"), None);
    assert_eq!(organizer("o", ""), None);
    let no_people = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": {} });
    assert!(roster_legs(&no_people.to_string()).is_empty());
    let update = |path: &str| {
        json!({ "callAgentPath": path, "body": { "links": {
            "updateMediaDescriptions": l("updateMediaDescriptions") } } })
        .to_string()
    };
    assert_eq!(
        processor_media_descriptions(&update("call/mediaAcknowledgement/")),
        Some(l("updateMediaDescriptions"))
    );
    assert_eq!(processor_media_descriptions(&update("call/end/")), None);
    assert_eq!(invite_url(r#"{ "meetingDetails": "none" }"#), None);
    assert!(lobby_people(&json!({ "participants": "none" })).is_empty());
}

/// Links and chats that name no meeting, channel or group are refused
/// before anything is sent.
#[tokio::test]
async fn what_names_no_meeting_or_channel_is_not_called() {
    let server = server();
    let never = || {
        let (leave, cancel) = tokio::sync::oneshot::channel();
        std::mem::forget(leave);
        cancel
    };
    assert!(MeetingLink::parse_short("https://teams.microsoft.com/meet/?p=x").is_none());
    let nothing = MeetingLink {
        meeting_data: None,
        ..MeetingLink::by_code("123", "")
    };
    let e = err_text(join_meeting_with(&nothing, "1", JoinHow::default(), never()).await);
    assert!(e.contains("names no meeting"), "{e}");
    let chat = "19:abc@thread.v2";
    for id in [chat, "48:abc@thread.tacv2"] {
        let e = err_text(start_channel_meeting(id, "Now", None, never()).await);
        assert!(e.contains("Not a channel"), "{id}: {e}");
    }
    assert!(is_group_chat(chat));
    assert!(!is_group_chat("48:notes@thread.v2"));
    assert!(server.requests().is_empty());
}

/// A meeting chat's link takes its organizer from the chat's own join
/// link, not from another chat's, and is made only from real ids.
#[test]
fn a_meeting_chats_link_names_its_own_organizer() {
    let id = |n: u8| format!("00000000-0000-0000-0000-0000000000{n:02}");
    let thread = "19:meeting_abc@thread.v2";
    let made = MeetingLink::for_chat(thread, "", &id(1), &id(2)).expect("made from the ids");
    assert_eq!(made.thread_id, thread);
    assert_eq!(made.organizer_id, Some(id(1)));
    // Its own join link names the tenant alone: made from the ids all the
    // same, with its organizer.
    let half = format!(
        "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7b%22Tid%22%3a%22{}%22%7d",
        id(3)
    );
    let parsed = MeetingLink::parse(&half).expect("a meeting's link");
    assert_eq!((parsed.organizer_id, parsed.tenant_id), (None, Some(id(3))));
    let made = MeetingLink::for_chat(thread, &half, &id(1), &id(2)).expect("made from the ids");
    assert_eq!(
        (made.organizer_id, made.tenant_id),
        (Some(id(1)), Some(id(2)))
    );
    for (thread, organizer, tenant) in [
        ("48:notes", id(1), id(2)),
        (thread, "someone".to_string(), id(2)),
        (thread, id(1), "somewhere".to_string()),
    ] {
        assert!(
            MeetingLink::for_chat(thread, "", &organizer, &tenant).is_none(),
            "{thread} {organizer} {tenant}"
        );
    }
}

/// An acceptance without media of its own, with no early answer to take it
/// from, stays without: nothing is made up for it.
#[test]
fn an_acceptance_without_media_or_an_early_answer_has_none() {
    let bare = Acceptance::default();
    let mut early = None;
    let accepted = answer_step(&mut early, bare).expect("accepted");
    assert!(accepted.sdp.is_empty());
}
