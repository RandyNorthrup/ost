// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Screen and content-camera capture offer decisions
//! (`offer_capture_logic.rs`, TASK-0943.09).

use super::*;

fn call(id: Option<&str>, same_queue: bool, describes_media: bool) -> TurnCall {
    TurnCall {
        id: id.map(str::to_string),
        same_queue,
        held: false,
        describes_media,
    }
}

#[test]
fn matches_expected_accepts_any_call_when_none_and_only_matching_id_when_some() {
    assert!(matches_expected(Some("call-1"), None));
    assert!(matches_expected(None, None));
    assert!(matches_expected(Some("call-1"), Some("call-1")));
    assert!(!matches_expected(Some("call-2"), Some("call-1")));
    assert!(!matches_expected(None, Some("call-1")));
}

#[test]
fn on_turn_enforces_consent_identity_queue_hold_and_policy_in_order() {
    // Recording consent required takes precedence over call identity and policy:
    // nothing may start sharing before the user agrees to be recorded.
    let mut policy_checked = false;
    let err = on_turn(true, None, Some("call-1"), || {
        policy_checked = true;
        true
    })
    .expect_err("recording consent blocks sharing first");
    assert!(err.is::<ConsentNeeded>(), "expected ConsentNeeded: {err:#}");
    assert!(!policy_checked);

    // No call, wrong call id, or a replaced queue after waiting for the turn
    // all fail with "The call has ended".
    for (desc, c) in [
        ("ended", None),
        ("another call", Some(call(Some("call-2"), true, true))),
        ("replaced queue", Some(call(Some("call-1"), false, true))),
    ] {
        let err = on_turn(false, c.as_ref(), Some("call-1"), || true).expect_err(desc);
        assert_eq!(err.to_string(), "The call has ended", "{desc}");
    }

    // Held meanwhile (a meeting or a 1:1 call): nothing starts, and the policy
    // isn't asked. A call that isn't the one asked for has ended, held or not.
    for meeting in [true, false] {
        let mut policy_checked = false;
        let held = TurnCall {
            held: true,
            ..call(Some("call-1"), true, meeting)
        };
        let err = on_turn(false, Some(&held), Some("call-1"), || {
            policy_checked = true;
            true
        })
        .expect_err("a held call shares nothing");
        assert_eq!(err.to_string(), "The call is on hold");
        assert!(!policy_checked);
        let err = on_turn(false, Some(&held), Some("call-2"), || true).expect_err("another call");
        assert_eq!(err.to_string(), "The call has ended");
    }

    // 1:1 call (!describes_media) routes to re-offer without evaluating the
    // meeting policy check here.
    let one_on_one = call(Some("call-1"), true, false);
    let mut policy_checked = false;
    let action = on_turn(false, Some(&one_on_one), Some("call-1"), || {
        policy_checked = true;
        false
    })
    .expect("1:1 call proceeds to re-offer");
    assert_eq!(action, TurnAction::Reoffer);
    assert!(
        !policy_checked,
        "1:1 re-offer checks policy when Teams answers, not here"
    );

    // Meeting (describes_media) refuses if the meeting policy changed while
    // waiting for the picker, token refresh, or queue turn.
    let meeting = call(Some("call-1"), true, true);
    let err = on_turn(false, Some(&meeting), Some("call-1"), || false)
        .expect_err("disallowed meeting policy blocks sharing");
    assert_eq!(
        err.to_string(),
        "Your meeting policy doesn't allow sharing this"
    );

    // Meeting with consent satisfied, matching call and queue and an allowing
    // policy starts immediately and describes media.
    let action = on_turn(false, Some(&meeting), Some("call-1"), || true)
        .expect("meeting share starts and describes");
    assert_eq!(action, TurnAction::StartAndDescribe);
}

#[tokio::test]
async fn complete_described_stops_share_on_error_and_checks_consent_only_on_success() {
    // Describe failure stops the share on the call that started it and skips
    // undo_unconsented.
    let mut stopped = false;
    let mut checked_consent = false;
    let err = complete_described(
        async { Err(anyhow::anyhow!("503 service unavailable")) },
        || async { stopped = true },
        || async {
            checked_consent = true;
            Started::Runs
        },
    )
    .await
    .expect_err("describe failure propagates");
    assert_eq!(err.to_string(), "503 service unavailable");
    assert!(stopped, "failed describe rolls back the started share");
    assert!(
        !checked_consent,
        "undo_unconsented does not run after a failed describe"
    );

    // Recording consent becoming required while describing returns ConsentNeeded
    // (undo_unconsented already stopped the share and informed the meeting).
    let mut stopped = false;
    let err = complete_described(
        async { Ok(()) },
        || async { stopped = true },
        || async { Started::Asks },
    )
    .await
    .expect_err("new consent requirement cancels sharing");
    assert!(err.is::<ConsentNeeded>(), "expected ConsentNeeded: {err:#}");
    assert!(!stopped);

    // Clean describe with consent intact returns Ok(true) (already sharing).
    let mut stopped = false;
    let started = complete_described(
        async { Ok(()) },
        || async { stopped = true },
        || async { Started::Runs },
    )
    .await
    .expect("meeting share succeeded");
    assert!(started);
    assert!(!stopped);

    // Stopped while the meeting was told, with nothing asking any more: not
    // sharing, and no error (it doesn't come back by itself).
    let mut stopped = false;
    let started = complete_described(
        async { Ok(()) },
        || async { stopped = true },
        || async { Started::Stopped },
    )
    .await
    .expect("nothing to ask or to tell");
    assert!(!started);
    assert!(!stopped);
}

#[test]
fn stage_reoffer_share_preserves_an_existing_pending_share_when_offer_fails_prep() {
    // A failed offer preparation (e.g. another re-offer is still awaiting its
    // answer) must leave any earlier pending share intact and return false.
    let mut share = Some("new-capture");
    let mut pending = Some(("earlier call", "earlier-capture"));
    let keep = |capture| ("this call", capture);
    assert!(
        !stage_reoffer_share(false, &mut share, &mut pending, keep),
        "failed prep does not stage or mark waiting"
    );
    assert_eq!(pending, Some(("earlier call", "earlier-capture")));
    assert_eq!(share, Some("new-capture"));

    // A prepared offer moves the capture into share_pending right away (before
    // the request replies, in case the peer's answer arrives first), with the
    // call it was offered to.
    assert!(
        stage_reoffer_share(true, &mut share, &mut pending, keep),
        "prepared offer stages capture and marks waiting"
    );
    assert_eq!(pending, Some(("this call", "new-capture")));
    assert_eq!(share, None);
}

#[tokio::test]
async fn complete_reoffer_and_clear_pending_share_clean_up_only_failed_staged_offers_for_same_call()
{
    // Call ended or held before the offer -> says so, cleanup not run.
    let mut cleared = false;
    let err = complete_reoffer(None, true, || async { cleared = true })
        .await
        .expect_err("no call to offer it to");
    assert_eq!(err.to_string(), "The call has ended or is on hold");
    assert!(!cleared);

    // Offer sent -> Ok(false) (waits for Teams' answer), pending stays staged.
    let mut cleared = false;
    let started_now = complete_reoffer(Some(Ok(())), true, || async { cleared = true })
        .await
        .expect("reoffer sent");
    assert!(
        !started_now,
        "1:1 re-offer returns false until Teams answers"
    );
    assert!(!cleared);

    // Offer failed, but preparation never staged this share (has_waiting=false):
    // must NOT clear an earlier re-offer's pending share.
    let mut cleared = false;
    let err = complete_reoffer(
        Some(Err(anyhow::anyhow!("another reoffer in flight"))),
        false,
        || async { cleared = true },
    )
    .await
    .expect_err("offer error propagates");
    assert_eq!(err.to_string(), "another reoffer in flight");
    assert!(
        !cleared,
        "failed prep must not clear another offer's pending capture"
    );

    // Offer failed after staging (has_waiting=true): runs cleanup and propagates Err.
    let mut cleared = false;
    let err = complete_reoffer(
        Some(Err(anyhow::anyhow!("488 not acceptable"))),
        true,
        || async { cleared = true },
    )
    .await
    .expect_err("offer failure propagates");
    assert_eq!(err.to_string(), "488 not acceptable");
    assert!(cleared, "failed staged offer cleans up pending capture");

    // Cleanup only clears share_pending when the shown call still matches the
    // queue that staged it; another call's pending share is untouched.
    let mut pending = Some("other-calls-capture");
    clear_pending_share(false, &mut pending);
    assert_eq!(pending, Some("other-calls-capture"));
    clear_pending_share(true, &mut pending);
    assert_eq!(pending, None);
}
