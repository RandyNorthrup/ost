// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A consult's two calls when one of them goes (call_consult_logic.rs): the
//! second never rings, or is on, with no window.

use super::*;
use teams_cli::calling::consult::Event;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;
use tokio::sync::oneshot::Receiver;

const TAG: &str = "c0c0c0c0c0c0";

/// The starting call's cancel is the process's: the tests on it one at a
/// time.
fn alone() -> [std::sync::MutexGuard<'static, ()>; 2] {
    let alone = [&join_audio_tests::SHARED, &CANCEL_PLACING_TESTS]
        .map(|one| one.lock().unwrap_or_else(|e| e.into_inner()));
    // (Whatever a test that failed left.)
    drop(take_cancel_placing());
    alone
}

/// In a call, and a consult asked for in it: the slot, what withdraws the
/// consult, and the first call's id.
fn consulting() -> (CallSlot, Receiver<()>, String) {
    let (cancel, withdrawn) = tokio::sync::oneshot::channel();
    let target = Person {
        mri: "8:orgid:00000000-0000-0000-0000-00000000000b".into(),
        name: "Bob".into(),
    };
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        consult_state: Consult::Idle.step(Event::Start(target)).0,
        consult_tag: Some(TAG.into()),
        cancel_consult: Some(cancel),
        ..Default::default()
    };
    let first = MediaCall::of(&mut slot).and_then(|c| media_call_id(&c));
    (slot, withdrawn, first.expect("the first call's id"))
}

/// The other side ends the first call while the second rings: it goes on in
/// the same window, its cancel a placed call's. Left there, it is withdrawn
/// and not taken on; else it is on as any call.
#[test]
fn a_consult_still_ringing_goes_on_when_its_first_call_ends() {
    let _alone = alone();
    let _server = MockServer::start();
    for leaves in [true, false] {
        let (mut slot, mut withdrawn, first) = consulting();
        let window = call_generation();
        assert!(goes_out(&mut slot, TAG, &first, window));
        slot.outgoing = None;
        let (whom, shown_in) = rings_on(&mut slot).expect("it rings on");
        assert_eq!((whom.name.as_str(), shown_in), ("Bob", window));
        assert!(slot.consult_state == Consult::Idle && slot.consult_tag.is_none());
        assert!(slot.cancel_consult.is_none(), "End consult ends it too");
        assert!(rings_on(&mut slot).is_none(), "it goes on once");
        assert!(slot.busy(), "another call would take its window");

        assert!(withdrawn.try_recv().is_err(), "it was withdrawn");
        let id = slot.consult_alone.as_ref().map(|(_, id)| *id);
        assert!(id.is_some_and(still_rings), "End consult ends nothing");
        if leaves {
            let cancel = call_starting::leave_pressed();
            assert!(cancel.expect("Leave has its cancel").send(()).is_ok());
            assert!(withdrawn.try_recv().is_ok());
        }
        assert!(went_on(&mut slot, "another").is_none());
        let id = went_on(&mut slot, TAG).expect("its start knows");
        assert_eq!(call_starting::over(id).is_some(), !leaves);
        assert!(went_on(&mut slot, TAG).is_none() && !still_rings(id));
    }
}

/// Leave pressed once the first call's end was read, before the window
/// shows the consult: the window stays ended, and the consult is withdrawn.
#[test]
fn a_consult_left_before_the_window_shows_it_stays_unshown() {
    let _alone = alone();
    let _server = MockServer::start();
    let (mut slot, mut withdrawn, first) = consulting();
    assert!(goes_out(&mut slot, TAG, &first, call_generation()));
    slot.outgoing = None;
    let (_, window) = rings_on(&mut slot).expect("it rings on");
    assert!(still_its_window(window));
    // (As Leave does it: the window's end, then the start's cancel.)
    CALL_GENERATION.fetch_add(1, Ordering::SeqCst);
    let cancel = call_starting::leave_pressed().expect("Leave has its cancel");
    assert!(!still_its_window(window), "shown after it was left");
    assert!(cancel.send(()).is_ok() && withdrawn.try_recv().is_ok());
    let id = went_on(&mut slot, TAG).expect("its start knows");
    assert!(!still_rings(id) && !clear_cancel_placing(id), "taken on");
}

/// Its recording began asking for our agreement while it rang: answered, it
/// starts muted, though the window's mic is on.
#[test]
fn a_consult_whose_recording_asks_starts_muted() {
    let _alone = alone();
    let _server = MockServer::start();
    for asks in [true, false] {
        let mut slot = CallSlot::default();
        let mut call = test_call::call();
        let tag = call.call_tag().to_string();
        let said = serde_json::json!({
            "callAgentPath": "conversation/conversationUpdate/",
            "body": { "sequenceNumber": 1, "meetingDetails": { "recordingConsentDetails": {
                "explicitRecordingConsentEnabled": true, "consentActivelyRequired": asks } } },
        });
        slot.keep_early_consent(tag, &said.to_string());
        let mute = begin_mute(false);
        let muted = starts_muted(&mut slot, &mut call, &mute);
        assert_eq!(call.recording_consent_required(), asks, "nobody is asked");
        assert!(muted == asks, "heard before we agreed");
        assert_eq!(mute.load(Ordering::SeqCst), asks);
        assert!(starting_mute().is_none(), "a later click opens it");
    }
}

/// Not on its way yet as the first call ends: nobody is rung. Nor once End
/// consult was pressed, or when another call is shown by then.
#[test]
fn a_consult_goes_out_only_for_the_call_it_was_asked_in() {
    let _alone = alone();
    let _server = MockServer::start();
    let window = call_generation();
    let (mut slot, _withdrawn, first) = consulting();
    assert!(!goes_out(&mut slot, "another", &first, window));
    assert!(!goes_out(&mut slot, TAG, "another", window));
    slot.outgoing = None;
    assert!(rings_on(&mut slot).is_none(), "nobody was rung yet");
    assert!(placing(&slot, TAG) && cancel_placing().is_none());
    assert!(!goes_out(&mut slot, TAG, &first, window));

    let (mut slot, _withdrawn, first) = consulting();
    assert!(goes_out(&mut slot, TAG, &first, window));
    assert!(consult_over(&mut slot) && slot.outgoing.is_some());
    slot.outgoing = None;
    assert!(rings_on(&mut slot).is_none(), "it was ended");
    assert!(cancel_placing().is_none());
}

/// Left just before the first call's end was read, or another call placed
/// by then: the consult has no window to go on in and is withdrawn. The
/// other call keeps its own cancel.
#[test]
fn a_consult_with_no_window_left_is_withdrawn() {
    let _alone = alone();
    let _server = MockServer::start();
    let (mut slot, mut withdrawn, first) = consulting();
    let ended = call_generation().wrapping_sub(1);
    assert!(goes_out(&mut slot, TAG, &first, ended));
    slot.outgoing = None;
    assert!(rings_on(&mut slot).is_none());
    assert!(withdrawn.try_recv().is_ok(), "it rings with no window");
    assert!(cancel_placing().is_none() && went_on(&mut slot, TAG).is_none());

    let (mut slot, mut withdrawn, first) = consulting();
    assert!(goes_out(&mut slot, TAG, &first, call_generation()));
    slot.outgoing = None;
    let (cancel, mut other) = tokio::sync::oneshot::channel();
    let id = set_cancel_placing(cancel);
    assert!(rings_on(&mut slot).is_none());
    assert!(withdrawn.try_recv().is_ok(), "it rings with no window");
    assert!(other.try_recv().is_err() && clear_cancel_placing(id));
}

/// Its first call parked or transferred away: one still ringing is
/// withdrawn, one that is on comes back to be hung up.
#[test]
fn a_consult_is_over_with_its_first_call() {
    let _alone = alone();
    let _server = MockServer::start();
    let (mut slot, mut withdrawn, _) = consulting();
    drop(slot.drop_shown());
    assert!(withdraw(&mut slot).is_none() && withdrawn.try_recv().is_ok());
    assert!(slot.consult_tag.is_none() && slot.consult_state == Consult::Idle);

    let (mut slot, _withdrawn, _) = consulting();
    slot.consult = Some(test_call::call());
    drop(slot.drop_shown());
    assert!(withdraw(&mut slot).is_some() && slot.consult.is_none());
    assert!(withdraw(&mut slot).is_none());
}

/// What needs the window: the first call's end, the consult's start and End
/// consult ask here, in this order.
#[test]
fn the_window_goes_on_with_the_consult() {
    let in_order = |source: &str, from: &str, to: &str, steps: &[&str]| {
        let at = source.find(from).unwrap_or_else(|| panic!("{from}"));
        let body = &source[at..at + source[at..].find(to).unwrap()];
        let mut at = 0;
        for step in steps {
            let next = body[at..].find(step);
            at += next.unwrap_or_else(|| panic!("{from}: missing, or too early: {step}"))
                + step.len();
        }
    };
    let backend = include_str!("backend.rs");
    in_order(
        backend,
        "        call_transfer::shown_call_ends(&slot);",
        "\n    }\n    fn keys(",
        &[
            "call_consult::shown_call_goes(&slot);",
            "slot.active.take()",
            "slot.consult.take()",
            "call_consult::rings_on(&mut slot)",
            "publish_consult(qt, &slot);",
            "if call_consult::still_its_window(window) {",
            "show_ringing_alone(",
            "call_waiting::publish_held(qt, &slot);",
            "return;",
            "call_waiting::restore(qt, &mut slot)",
        ],
    );
    in_order(
        include_str!("call_consult_logic.rs"),
        "pub(super) fn answered_alone(",
        "\n}\n",
        &[
            "let muted = starts_muted(slot, &mut call, mute);",
            "show_started_mute(qt, muted);",
            "slot.outgoing = Some(call);",
            "if !stands.still() {",
            "show_transferred_alone(has);",
            "tell_stored_consent(qt, slot);",
        ],
    );
    let calling = include_str!("backend_calling.rs");
    in_order(
        calling,
        "    pub fn consult_call(",
        "\n    }\n",
        &[
            "let generation = call_generation();",
            "runtime().spawn(",
            "if !call_consult::goes_out(&mut slot, &tag, &first, generation) {",
            "return;",
            "begin_mute(",
            "outgoing::place_call_tagged(",
            "let mut slot = call_slot().lock().await;",
            "call_consult::went_on(&mut slot, &tag)",
            "call_starting::left(",
            "return;",
            "call_consult::answered_alone(",
            "call_starting::back_to_held(",
            "if slot.consult_tag.as_deref() != Some(tag.as_str()) {",
            "if call_consult::placing(&slot, &tag) && slot_call(&slot).is_some()",
            "slot.consult = Some(call);",
            "call_starting::left(",
        ],
    );
    in_order(
        calling,
        "    pub fn consult_end(",
        "\n    }\n",
        &[
            "let mut slot = call_slot().lock().await;",
            "slot.consult_alone",
            "if call_consult::still_rings(id) {",
            "this.hang_up();",
            "return;",
            "call_consult::take_consult(&mut slot);",
        ],
    );
    in_order(
        calling,
        "    pub(super) fn show_ringing_alone(",
        "\n    }\n",
        &[
            "end_call_ui();",
            "show_as_plain_call();",
            "set_call_peer(",
            r#"set_call_state(QString::from("calling"));"#,
        ],
    );
}
