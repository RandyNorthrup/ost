// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The connected call, answered or placed (media_call_logic.rs and
//! backend.rs' MediaCall, TASK-0943.11), on calls with no media yet over
//! the engine's local test server.

use super::*;
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

const ACK: &str = "https://cc-uswe-01.cc.skype.com/cc/v1/leg/mediaAcknowledgement";

fn answered() -> ActiveCall {
    ActiveCall::answered_for_tests(json!({}))
}

/// Which of the two it is.
fn kind(call: Option<MediaCall<'_>>) -> &'static str {
    match call {
        Some(MediaCall::Answered(_)) => "answered",
        Some(MediaCall::Placed(_)) => "placed",
        None => "none",
    }
}

/// What a re-offer that didn't go out says.
async fn failure(call: &mut MediaCall<'_>, op: MediaOp<()>) -> String {
    assert!(op.is_failed(), "it would go out");
    match (call, op) {
        (MediaCall::Answered(c), MediaOp::Answered(op)) => op.run(c).await,
        (MediaCall::Placed(c), MediaOp::Placed(op)) => op.run(c).await,
        _ => panic!("the operation is for the other kind of call"),
    }
    .unwrap_err()
    .to_string()
}

#[test]
fn the_answered_call_is_shown_before_a_placed_one() {
    let _server = MockServer::start();
    let (mut a, mut p) = (answered(), test_call::call());
    assert_eq!(kind(shown(Some(&mut a), Some(&mut p))), "answered");
    assert_eq!(kind(shown(Some(&mut a), None)), "answered");
    assert_eq!(kind(shown(None, Some(&mut p))), "placed");
    assert_eq!(kind(shown(None, None)), "none");
    // MediaCall::of gives it the slot's calls each in its place.
    let mut slot = CallSlot::default();
    assert_eq!(kind(MediaCall::of(&mut slot)), "none");
    slot.outgoing = Some(p);
    assert_eq!(kind(MediaCall::of(&mut slot)), "placed");
    slot.active = Some(a);
    assert_eq!(kind(MediaCall::of(&mut slot)), "answered");
}

/// An answered call's re-offer needs the auth loaded for it and says why
/// it can't go without; a placed call's never asks for it.
#[tokio::test]
async fn an_answered_calls_reoffer_needs_its_auth() {
    let server = MockServer::start();
    server.sign_in();
    let mut a = answered();
    let auth = Some(CallAuth::load(a.key()).await);
    assert!(matches!(auth, Some(Ok(_))), "the test call's own token");
    let refused = Some(Err(anyhow::anyhow!("signed out")));
    for (auth, says) in [
        // The call changed while the slot was let go: no auth for it.
        (&None, "The call changed; try again"),
        (&refused, "signed out"),
        // With it, the call itself answers (this one has no link for it).
        (&auth, "This call can't renegotiate media"),
    ] {
        let mut call = MediaCall::Answered(&mut a);
        let op = reoffer_op(&mut call, auth, Reoffer::Camera(true));
        assert_eq!(failure(&mut call, op).await, says);
        // The same through MediaCall, which then waits for no answer.
        let op = call.offer_media_op(auth, Reoffer::Camera(true));
        assert_eq!(failure(&mut call, op).await, says);
        assert!(!call.reoffer_pending());
    }
    let mut p = test_call::call();
    let mut call = MediaCall::Placed(&mut p);
    for auth in [&None, &refused] {
        let op = reoffer_op(&mut call, auth, Reoffer::Share(true));
        assert_eq!(failure(&mut call, op).await, "No media to change");
    }
}

/// Sharing and Hold go on to the engine's call, answered or placed alike: one
/// with no media refuses the share, saying why, and nothing of it is held.
/// (That it takes the hold shows only with media, in the engine's tests.)
#[test]
fn share_and_hold_go_on_to_the_call_itself() {
    use teams_cli::calling::screencast::ScreenCapture;
    let _server = MockServer::start();
    let (mut a, mut p) = (answered(), test_call::call());
    for mut call in [MediaCall::Answered(&mut a), MediaCall::Placed(&mut p)] {
        let (capture, frames, _stopped) = ScreenCapture::for_tests();
        let refused = call.start_share(capture, frames).unwrap_err();
        assert_eq!(refused.to_string(), "No media to share on");
        assert!(!call.is_held());
        call.set_held(true);
        assert!(!call.is_held(), "no media of ours to hold");
    }
}

#[test]
fn only_a_reoffer_that_goes_out_awaits_an_answer() {
    let fail = || anyhow::anyhow!("no");
    assert!(awaits_answer(&MediaOp::Placed(Op::request(async {
        Ok(())
    }))));
    assert!(awaits_answer(&MediaOp::Answered(Op::request(async {
        Ok(())
    }))));
    assert!(!awaits_answer(&MediaOp::Placed(Op::fail(fail()))));
    assert!(!awaits_answer(&MediaOp::Answered(Op::fail(fail()))));
}

/// The answer to our re-offer is acknowledged once, with an empty POST;
/// an answered call without its auth sends nothing.
#[tokio::test]
async fn an_answer_is_acknowledged_with_the_calls_auth() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", ACK, 200, json!({}));
    let mut a = answered();
    let auth = Some(CallAuth::load(a.key()).await);
    let refused = Some(Err(anyhow::anyhow!("signed out")));
    let call = MediaCall::Answered(&mut a);
    for (auth, says) in [
        (&None, "The call changed; try again"),
        (&refused, "signed out"),
    ] {
        let e = acknowledge(&call, auth, ACK).await.unwrap_err();
        assert_eq!(e.to_string(), says);
    }
    assert!(server.requests_to(ACK).is_empty(), "sent without auth");
    call.acknowledge_answer_request(&auth, ACK).await.unwrap();
    assert_eq!(server.requests_to(ACK).len(), 1);

    let mut p = test_call::call();
    let call = MediaCall::Placed(&mut p);
    call.acknowledge_answer_request(&None, ACK).await.unwrap();
    let sent = server.requests_to(ACK);
    assert_eq!(sent.len(), 2, "a placed call signs its own");
    assert!(sent.iter().all(|r| r.method == "POST"));
}

#[test]
fn the_camera_goes_on_only_as_the_policy_allows_and_off_always() {
    let no = || anyhow::bail!("video is off");
    assert_eq!(
        camera_allowed(true, no).unwrap_err().to_string(),
        "video is off"
    );
    assert!(camera_allowed(true, || Ok(())).is_ok());
    let asked = std::cell::Cell::new(false);
    camera_allowed(false, || {
        asked.set(true);
        no()
    })
    .expect("off is always allowed");
    assert!(!asked.get(), "off doesn't ask the policy");
}

/// A connected call whose media isn't up: Share is off with that call's
/// own reason, the camera can't start, nothing is pending or held, and
/// what the other side sends about media changes nothing.
#[test]
fn a_call_without_media_offers_no_camera_or_share() {
    let server = MockServer::start();
    server.sign_in();
    let (mut a, mut p) = (answered(), test_call::call());
    for (mut call, describes, blocker) in [
        // (Answered 1:1: no link to renegotiate with, no descriptions.)
        (
            MediaCall::Answered(&mut a),
            false,
            "no mediaRenegotiation link",
        ),
        // (A meeting joined: it has both.)
        (MediaCall::Placed(&mut p), true, "no WebRTC media"),
    ] {
        assert_eq!(call.describes_media(), describes, "{blocker}");
        assert_eq!(call.share_blocker(), Some(blocker));
        assert!(!call.can_share() && !call.can_reoffer(), "{blocker}");
        assert!(!call.is_sharing() && !call.share_ended(), "{blocker}");
        assert!(!call.held_by_peer(), "{blocker}");

        let e = call.set_camera(false).unwrap_err();
        assert_eq!(e.to_string(), "No video in this call");
        // On: the policy, not known yet here, refuses it first.
        let e = call.set_camera(true).unwrap_err();
        assert_eq!(e.to_string(), "Your meeting policy turned video off");

        // No re-offer of ours: none to answer, refuse, time out or repeat.
        assert!(!call.reoffer_pending(), "{blocker}");
        assert_eq!(call.pending_reoffer(), None);
        let e = call.take_reoffer_answer("v=0").unwrap_err();
        assert_eq!(e.to_string(), "No media to change");
        assert_eq!(call.cancel_reoffer(), None);
        assert_eq!(call.expire_reoffer(1), None);
        call.note_glare(Reoffer::Camera(true));
        assert!(!call.glare_waiting(), "{blocker}");
        assert_eq!(call.take_glare_resend(), None);

        // Theirs is answered at once: there is no camera to spare.
        assert_eq!(call.reoffer_hold(&json!({})), std::time::Duration::ZERO);
        assert!(call.reoffer_net_due().is_none(), "{blocker}");
        call.stop_share();
        assert!(!call.is_sharing(), "{blocker}");
    }
}
