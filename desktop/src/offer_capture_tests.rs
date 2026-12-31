// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `offer_capture` itself on the one call slot (TASK-0943.09): the call it
//! finds there on its turn decides, a share that isn't taken sends nothing,
//! and the capture it was given stops.

use super::*;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use teams_cli::calling::outgoing::test_call;
use teams_cli::calling::screencast::ScreenCapture;
use teams_cli::test_support::MockServer;

fn block_on(test: impl std::future::Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.unwrap().block_on(test);
}

/// Empties the call slot, after a failed test too: its calls aren't the
/// next one's.
struct Emptied;

impl Drop for Emptied {
    fn drop(&mut self) {
        block_on(async { *call_slot().lock().await = CallSlot::default() });
    }
}

/// `test` on a runtime of its own, with the one call slot to itself.
fn with_the_slot(test: impl std::future::Future<Output = ()>) {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    // (Letting go of the slot notes its call for the views' masking.)
    let _masking = identity_mask::MASKING_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let _emptied = Emptied;
    block_on(test);
}

/// Teams, that takes whatever a call of ours sends.
fn teams() -> MockServer {
    let server = MockServer::start();
    server.sign_in();
    for link in [
        test_call::leg("mediaRenegotiation"),
        test_call::l("updateMediaDescriptions"),
    ] {
        server.json("POST", &link, 200, json!({}));
    }
    server
}

/// Nothing of a share was sent: no re-offer, no word to the meeting.
fn assert_nothing_sent(server: &MockServer, why: &str) {
    for link in [
        test_call::leg("mediaRenegotiation"),
        test_call::l("updateMediaDescriptions"),
    ] {
        assert!(server.requests_to(&link).is_empty(), "{why}: {link}");
    }
}

/// Offers a capture, to the call `expected` names: why it wasn't taken, and
/// whether the capture stopped.
async fn refused(expected: Option<&str>) -> (anyhow::Error, bool) {
    let (capture, frames, stopped) = ScreenCapture::for_tests();
    let error = offer_capture(capture, frames, expected)
        .await
        .expect_err("the share isn't taken");
    (error, stopped.load(Ordering::SeqCst))
}

#[test]
fn a_share_goes_only_to_the_call_it_was_asked_for() {
    with_the_slot(async {
        let server = teams();
        let (error, stopped) = refused(None).await;
        assert_eq!(error.to_string(), "The call has ended", "no call");
        assert!(stopped, "no call");

        call_slot().lock().await.outgoing = Some(test_call::call());
        let (error, stopped) = refused(Some("another call")).await;
        assert_eq!(error.to_string(), "The call has ended", "another call");
        assert!(stopped, "another call");
        assert_nothing_sent(&server, "another call");
    });
}

/// The call ends while the share waits for its turn in the call's queue, and
/// the next one is in the slot by then. Both have the same id here, as a
/// meeting joined again: their queues tell them apart.
#[test]
fn a_share_waiting_for_its_turn_does_not_start_in_the_next_call() {
    with_the_slot(async {
        let server = teams();
        let call = test_call::call();
        let queue = call.queue().clone();
        call_slot().lock().await.outgoing = Some(call);
        let turn = queue.turn().await;
        let offer = refused(Some(test_call::CALL_ID));
        tokio::pin!(offer);
        let soon = std::time::Duration::from_millis(100);
        assert!(
            tokio::time::timeout(soon, &mut offer).await.is_err(),
            "it waits for the call's turn"
        );
        call_slot().lock().await.outgoing = Some(test_call::call());
        drop(turn);
        let (error, stopped) = offer.await;
        assert_eq!(error.to_string(), "The call has ended");
        assert!(stopped);
        assert_nothing_sent(&server, "the next call");
    });
}

/// TASK-1200: a recording that began while the picker was open asks for our
/// agreement first, in a call we joined and in one we answered.
#[test]
fn nothing_is_shared_before_we_agree_to_the_recording() {
    let asks = json!({ "meetingDetails": { "recordingConsentDetails": {
        "explicitRecordingConsentEnabled": true,
        "consentActivelyRequired": true,
    } } });
    with_the_slot(async {
        let server = teams();
        let mut joined = test_call::call();
        assert!(joined.apply_recording_consent(&asks));
        call_slot().lock().await.outgoing = Some(joined);
        let (error, stopped) = refused(None).await;
        assert!(error.is::<ConsentNeeded>(), "joined: {error:#}");
        assert!(stopped, "joined");

        let mut answered = ActiveCall::answered_for_tests(json!({}));
        assert!(answered.apply_recording_consent(&asks));
        *call_slot().lock().await = CallSlot {
            active: Some(answered),
            ..Default::default()
        };
        let (error, stopped) = refused(None).await;
        assert!(error.is::<ConsentNeeded>(), "answered: {error:#}");
        assert!(stopped, "answered");
        assert_nothing_sent(&server, "not agreed");
    });
}

/// In a meeting the share starts at once, with no re-offer; one that can't
/// start (no media here) isn't told to the meeting.
#[test]
fn a_meeting_is_not_told_of_a_share_that_did_not_start() {
    with_the_slot(async {
        let server = teams();
        call_slot().lock().await.outgoing = Some(test_call::call());
        let (error, stopped) = refused(Some(test_call::CALL_ID)).await;
        assert_eq!(error.to_string(), "No media to share on");
        assert!(stopped);
        assert_nothing_sent(&server, "not started");
        assert!(call_slot().lock().await.share_pending.is_none());
    });
}

/// In a 1:1 call the share waits for the answer to a re-offer. When the
/// re-offer can't be made, the capture of an earlier one that still waits
/// stays as it is.
#[test]
fn a_re_offer_that_is_not_made_leaves_the_waiting_share_alone() {
    with_the_slot(async {
        let _server = teams();
        let call = ActiveCall::answered_for_tests(json!({}));
        let (capture, frames, waiting): (_, _, Arc<AtomicBool>) = ScreenCapture::for_tests();
        let earlier = PendingShare {
            queue: call.queue().clone(),
            media: (capture, frames),
        };
        *call_slot().lock().await = CallSlot {
            active: Some(call),
            share_pending: Some(earlier),
            ..Default::default()
        };
        let (error, stopped) = refused(None).await;
        assert_eq!(error.to_string(), "This call can't renegotiate media");
        assert!(stopped, "the new one's capture");
        assert!(call_slot().lock().await.share_pending.is_some());
        assert!(!waiting.load(Ordering::SeqCst), "the earlier one's capture");
    });
}
