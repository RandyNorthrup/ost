// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

use super::super::{
    CallSlot, Preheat, PrejoinRequest, consent_blocks, consent_event, prejoin_needs,
};
use serde_json::{Value, json};
use teams_cli::calling::outgoing::{OutgoingCall, test_call};
use teams_cli::test_support::MockServer;

const MEETING: &str = "19:meeting_a@thread.v2/0";
const OTHER: &str = "19:meeting_b@thread.v2/0";
const ME: &str = "8:orgid:me";

fn page(needed: bool) -> PrejoinConsent {
    let mut p = PrejoinConsent::opened(7, MEETING);
    p.noted(7, needed);
    p
}

/// Nothing asks until the meeting needs our agreement, and only a Yes stops
/// it from asking: a No leaves the next press asking again. A recording that
/// ends before we join frees the switches; one that starts again after a Yes
/// finds them answered.
#[test]
fn the_pre_join_asks_while_the_meeting_needs_it_and_we_havent_agreed() {
    let mut p = page(false);
    assert!(!p.asks());
    p.noted(7, true);
    assert!(p.asks());
    assert!(p.answered(MEETING, ME, false));
    assert!(p.asks(), "a No isn't asked again");
    p.noted(7, false);
    assert!(!p.asks(), "asked though the recording ended");
    p.noted(7, true);
    assert!(p.answered(MEETING, ME, true));
    assert!(!p.asks());
    p.noted(7, false);
    p.noted(7, true);
    assert!(!p.asks());
}

/// What goes with the join: never asked, nothing; an answer as it was given,
/// also when the recording ended meanwhile, as Teams sends it.
#[test]
fn a_join_takes_the_answer_that_was_given() {
    let needed = |answer| AtJoin {
        needed: true,
        answer,
    };
    assert_eq!(page(true).at_join(MEETING, ME), needed(None));
    for agree in [true, false] {
        let mut p = page(true);
        assert!(p.answered(MEETING, ME, agree));
        assert_eq!(p.at_join(MEETING, ME), needed(Some(agree)));
        assert_eq!(p.at_join(MEETING, ME).agreed(), agree);
        p.noted(7, false);
        let free = AtJoin {
            needed: false,
            answer: Some(agree),
        };
        assert_eq!(p.at_join(MEETING, ME), free);
    }
}

/// An answer is its page's, its meeting's and its account's: a page opened
/// after it (the same meeting's too), a join of another meeting and another
/// account find none, and the call of an older page says nothing of this
/// one.
#[test]
fn an_answer_goes_to_no_other_page_meeting_or_account() {
    let mut p = page(true);
    assert!(p.answered(MEETING, ME, true));
    assert_eq!(p.at_join(OTHER, ME), AtJoin::default());
    assert_eq!(p.at_join("", ME), AtJoin::default());
    let other_account = p.at_join(MEETING, "8:orgid:other");
    assert_eq!(
        other_account,
        AtJoin {
            needed: true,
            answer: None
        }
    );
    let mut next = PrejoinConsent::opened(8, MEETING);
    assert_eq!(next.at_join(MEETING, ME), AtJoin::default());
    next.noted(7, true);
    assert!(!next.asks(), "an older page's call speaks for this one");
    // An answer for another meeting's pre-join, without a meeting (Meet
    // now) or without an account isn't kept.
    assert!(!next.answered(OTHER, ME, true));
    assert!(!next.answered(MEETING, "", true));
    assert!(!PrejoinConsent::opened(9, "").answered("", ME, true));
    next.noted(8, true);
    assert!(next.asks());
}

/// The answer goes beside the pre-join's others, and without one they are
/// as they were.
#[test]
fn the_answer_goes_beside_the_pre_joins_others() {
    let others = JoinAnswers {
        captcha: Some(json!({ "type": "HIP" })),
        consent: true,
        recording: None,
    };
    let at = |answer| AtJoin {
        needed: true,
        answer,
    };
    assert_eq!(at(None).with(None), None);
    assert_eq!(at(None).with(Some(others.clone())), Some(others.clone()));
    assert_eq!(
        at(Some(false)).with(None),
        Some(JoinAnswers {
            recording: Some(false),
            ..JoinAnswers::default()
        })
    );
    assert_eq!(
        at(Some(true)).with(Some(others.clone())),
        Some(JoinAnswers {
            recording: Some(true),
            ..others
        })
    );
}

fn asks() -> Value {
    json!({ "body": { "meetingDetails": { "recordingConsentDetails": {
        "explicitRecordingConsentEnabled": true,
        "consentActivelyRequired": true,
    } } } })
}

fn agreed(who: &str) -> Value {
    json!({ "body": { "participants": { who: { "publishedStates": [
        { "stateType": "consentToRecording" }
    ] } } } })
}

/// Joined with our agreement: the mic chosen in the pre-join stays shut
/// until the meeting shows the agreement as ours in that very call. Someone
/// else's isn't ours, another call's update isn't this one's. Then it opens,
/// and the camera with it.
#[test]
fn what_was_chosen_opens_once_the_meeting_shows_our_agreement() {
    let _server = MockServer::start();
    let mut call = test_call::call();
    let (id, tag) = (call.call_id().to_string(), call.call_tag().to_string());
    call.apply_recording_consent(&asks());
    let mut slot = Box::<CallSlot>::default();
    slot.outgoing = Some(call);
    let mut join = AgreedJoin::new(true, true);
    let state = |slot: &CallSlot| slot.outgoing.as_ref().unwrap().recording_consent().1;
    // Not there yet: whatever is shown says nothing of it.
    assert_eq!(join.step(Some(&id), Consent::Agreed, true), Step::Wait);
    assert_eq!(join.joined(id.clone(), true), None);
    // In the lobby no clock runs; in the meeting it starts, once.
    assert_eq!(join.step(Some(&id), state(&slot), false), Step::Wait);
    join.with_camera();
    let clock = join.step(Some(&id), state(&slot), true);
    assert_eq!(clock, Step::StartClock(join.number));
    assert_eq!(join.step(Some(&id), state(&slot), true), Step::Wait);

    let someone = agreed("8:orgid:someone-else");
    assert!(consent_event(&mut slot, Some(tag.clone()), &someone).is_none());
    let ours = agreed(&test_call::me_mri());
    assert!(consent_event(&mut slot, Some("0f3a9b2c4d5e".into()), &ours).is_none());
    assert!(consent_blocks(&slot));
    assert_eq!(join.step(Some(&id), state(&slot), true), Step::Wait);

    assert!(consent_event(&mut slot, Some(tag), &ours).is_some());
    assert!(!consent_blocks(&slot));
    assert_eq!(
        join.step(Some(&id), state(&slot), true),
        Step::Open {
            mic: true,
            camera: true
        }
    );
}

/// Another call shown meanwhile, or none: nothing opens, though our
/// agreement counts there. A No is no agreement.
#[test]
fn nothing_opens_in_another_call_or_after_a_no() {
    let waiting = || {
        let mut join = AgreedJoin::new(true, true);
        assert_eq!(join.joined("a".into(), true), None);
        join
    };
    let step = |shown, consent| waiting().step(shown, consent, false);
    assert_eq!(step(Some("b"), Consent::Agreed), Step::Over);
    assert_eq!(step(None, Consent::Agreed), Step::Over);
    assert_eq!(step(Some("a"), Consent::Declined), Step::Wait);
    assert_eq!(step(Some("a"), Consent::None), Step::Wait);
    // Chosen off stays off, and so does a mic whose audio was turned off
    // meanwhile; the camera isn't the mic's.
    let mut without = AgreedJoin::new(true, true);
    without.with_camera();
    without.without_mic();
    for (mut quiet, camera) in [(AgreedJoin::new(true, false), false), (without, true)] {
        assert_eq!(quiet.joined("a".into(), true), None);
        assert!(!quiet.mic());
        assert_eq!(
            quiet.step(Some("a"), Consent::Agreed, true),
            Step::Open { mic: false, camera }
        );
    }
    // Each has its own clock.
    let (one, two) = (waiting(), waiting());
    assert!(one.is(one.number) && !one.is(two.number));
}

/// We agreed, the recording ended before Join now and none runs now: the
/// join started as it was chosen, so its camera needn't wait. One that
/// started again on the way waits as any other.
#[test]
fn a_join_that_needs_no_agreement_doesnt_wait() {
    let mut join = AgreedJoin::new(false, true);
    join.with_camera();
    assert_eq!(
        join.joined("a".into(), false),
        Some(Step::Open {
            mic: false,
            camera: true
        })
    );
    let mut join = AgreedJoin::new(false, true);
    assert_eq!(join.joined("a".into(), true), None);
    assert_eq!(join.step(Some("a"), Consent::None, false), Step::Wait);
    // It needed our agreement as we joined, and the answer to the join no
    // longer says so: nothing opens before it shows.
    let mut join = AgreedJoin::new(true, true);
    assert_eq!(join.joined("a".into(), false), None);
    assert_eq!(join.step(Some("a"), Consent::None, false), Step::Wait);
}

/// The pre-join hears of its own call only, once that call is up, and with
/// the page it belongs to.
#[test]
fn the_pre_join_hears_what_its_own_call_needs() {
    let _server = MockServer::start();
    let preheat = |call: Option<OutgoingCall>| Preheat {
        page: PrejoinRequest::default(),
        url: String::new(),
        tag: test_call::call().call_tag().to_string(),
        call,
        cancel: None,
        stop: Default::default(),
        breakout: None,
        joining: false,
        early: Vec::new(),
    };
    let needs = |slot: &CallSlot, tag: &str| prejoin_needs(slot, tag).map(|(_, needed)| needed);
    let mut slot = Box::<CallSlot>::default();
    slot.preheat = Some(preheat(None));
    let tag = slot.preheat.as_ref().unwrap().tag.clone();
    assert_eq!(needs(&slot, &tag), None, "its call isn't up yet");
    slot.preheat = Some(preheat(Some(test_call::call())));
    assert_eq!(needs(&slot, &tag), Some(false));
    assert!(super::super::consent_elsewhere(&mut slot, &tag, &asks()));
    assert_eq!(needs(&slot, &tag), Some(true));
    assert_eq!(needs(&slot, "0f3a9b2c4d5e"), None, "another call's");
    let ours = agreed(&test_call::me_mri());
    assert!(super::super::consent_elsewhere(&mut slot, &tag, &ours));
    assert_eq!(needs(&slot, &tag), Some(false));
}

/// The body of `start` in `text`, up to `end`.
fn body<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).unwrap_or_else(|| panic!("no {start}"));
    let text = &text[from..];
    &text[..text.find(end).unwrap()]
}

fn in_order(text: &str, steps: &[&str]) {
    let mut from = 0;
    for step in steps {
        let at = text[from..].find(step);
        from += at.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
    }
}

/// Both joins of the pre-join, its own call's and a fresh one: what the
/// pre-join knows is read first, the join starts muted by it, the answer
/// goes with it, and what waits is told its call last, once the window
/// shows it. (The Qt side can't run here: its order is read.)
#[test]
fn both_joins_start_shut_and_take_the_answer_along() {
    let calling = include_str!("backend_calling.rs");
    let end = "\n    }\n";
    in_order(
        body(calling, "    pub(super) fn join_meeting_picked(", end),
        &[
            "let mut agreement = prejoin_agreement(join_url);",
            "agreement.needed |= call.recording_consent_required();",
            "let muted = !mic_chosen || agreement.needed;",
            "begin_mute_of(flag, muted)",
            ".begin_agreed_join(agreement, mic_chosen, &mute);",
            "agreement.with(take_prejoin_answers())",
            ".join_preheated_as_set(with_audio, answers.as_ref())",
            "let asks = call.recording_consent_required();",
            "slot.outgoing = Some(call);",
            "this.as_mut().show_joined(view, in_lobby);",
            "this.as_mut().agreed_join_is(id, asks);",
        ],
    );
    in_order(
        body(calling, "    pub(super) fn start_meeting_join(", end),
        &[
            "if prejoin_join != 0 && !JOIN_AS_ATTENDEE.load(",
            "prejoin_agreement(join_url)",
            "!mic_chosen || agreement.needed",
            ".reset_meeting_view(",
            "let mute = begin_mute(start_muted);",
            ".begin_agreed_join(agreement, mic_chosen, &mute);",
            "let answers = agreement.with(answers);",
            "answers: answers.as_ref(),",
            "let asks = call.recording_consent_required();",
            "slot.outgoing = Some(call);",
            "this.as_mut().show_joined(view, in_lobby);",
            "this.as_mut().agreed_join_is(shown_id, asks);",
        ],
    );
    let begin = body(calling, "    fn begin_agreed_join(", end);
    in_order(
        begin,
        &["if agreement.needed {", "start_asks(mute);", ".agreed()"],
    );
}

/// Any press on the mic or camera, a hold, an answer in the meeting, the
/// call's end and a locked screen end the wait: nothing opens by itself
/// after it. The recording's own mute doesn't. The audio turned off ends it
/// for the mic alone (joined without audio, the camera is still chosen). A
/// hold, the call's end and the lock end the lobby's camera with it.
#[test]
fn whatever_the_person_does_meanwhile_ends_the_wait() {
    let calling = include_str!("backend_calling.rs");
    let ends = "self.as_mut().end_agreed_join();";
    let all = "self.as_mut().nothing_opens_by_itself();";
    for (f, ends) in [
        ("    pub(super) fn mute_as_asked(", ends),
        ("    pub fn toggle_camera(", ends),
        ("    pub fn lobby_mic(", ends),
        ("    pub fn recording_consent(", ends),
        ("    pub fn toggle_hold(", all),
        ("    pub(super) fn end_call_ui(", all),
        ("    pub(super) fn reset_recording_consent(", all),
    ] {
        let f_body = body(calling, f, "\n    }\n");
        assert_eq!(f_body.matches(ends).count(), 1, "{f}");
        assert!(
            !f_body.contains("return") || f_body.find(ends) < f_body.find("return"),
            "{f}"
        );
    }
    let work = body(calling, "    fn mute_to(", "\n    }\n");
    assert!(!work.contains("end_agreed_join") && !work.contains("agreed_mic_over"));
    let no_audio = body(calling, "    pub fn use_no_audio(", "\n    }\n");
    assert!(no_audio.contains("self.as_mut().agreed_mic_over();"));
    assert!(!no_audio.contains("end_agreed_join"));
    let backend = include_str!("backend.rs");
    in_order(
        body(backend, "\npub fn machine_lock_changed(", "\n}\n"),
        &[
            "this.as_mut().nothing_opens_by_itself();",
            "if this.call_state().to_string() != \"connected\" {",
        ],
    );
    // Also in the moment the mic takes to open.
    assert!(
        body(calling, "    pub(super) fn end_agreed_join(", "\n    }\n")
            .contains("if self.rust().agreed_join.is_some() || calling::agreed_mic_waits() {")
    );
    // It opens the way a press does, once: the join waits for nothing more.
    in_order(
        body(calling, "    fn agreed_join_step(", "\n    }\n"),
        &[
            "Step::Open { mic, camera } => {",
            "mic && calling::call_muted() && !calling::call_recording_consent_required();",
            "self.as_mut().rust_mut().agreed_join = None;",
            "calling::set_agreed_waits(false);",
            "calling::set_agreed_mic_waits(opens);",
            "if opens {",
            "self.as_mut().mute_to(false, false);",
            "if camera && !calling::call_camera_on() {",
            "self.as_mut().turn_camera();",
        ],
    );
    // Read again with each change of the consent, and as the lobby lets us
    // in.
    let shows = body(
        calling,
        "    pub(super) fn show_recording_consent(",
        "\n    }\n",
    );
    assert!(
        shows
            .trim_end()
            .ends_with("self.as_mut().open_as_agreed();")
    );
    in_order(
        &backend[backend.find("\nasync fn on_call_event(").unwrap()..],
        &[
            "calling::set_call_state(QString::from(\"connected\"));",
            "this.as_mut().open_as_agreed();",
        ],
    );
}

/// A function of the call's backend.
fn of(start: &str) -> &'static str {
    body(include_str!("backend_calling.rs"), start, "\n    }\n")
}

/// Every way to mute ends the mic's wait and leaves the call muted, also
/// though it's muted already; only an unmute goes towards open. The camera
/// chosen still waits.
#[test]
fn a_mute_ends_the_mics_wait_whichever_button_it_came_from() {
    in_order(
        of("    pub(super) fn mute_as_asked("),
        &[
            "if muted {",
            "self.as_mut().agreed_mic_over();",
            "} else {",
            "self.as_mut().end_agreed_join();",
            "}",
            "self.mute_to(muted, true);",
        ],
    );
    in_order(
        of("    fn agreed_mic_over("),
        &[
            "calling::set_agreed_mic_waits(false);",
            "join.without_mic();",
        ],
    );
}

/// The window's button, a key: a press turns over what the screen shows.
#[test]
fn a_press_while_the_mic_waits_mutes() {
    in_order(
        of("    pub fn toggle_mute("),
        &[
            "let muted = self.mic_shown_on(&calling::call_state().to_string());",
            "self.mute_as_asked(muted);",
        ],
    );
}

/// A headset's button by HID turns over what the headset was told, and so
/// does a hands-free one's gain: not muted while the agreed mic waits, else
/// what the screen shows.
#[test]
fn a_headset_hears_no_mute_while_the_mic_waits() {
    in_order(
        of("    pub fn headset_state("),
        &[
            "muted: !hooked && self.headset_hears_muted(&state),",
            "let muted = in_call && self.headset_hears_muted(&state);",
            "sync_app_mute(in_call, muted);",
        ],
    );
    let hears = of("    fn headset_hears_muted(");
    assert!(
        hears
            .contains("headset_hears_muted(self.mic_shown_on(state), calling::agreed_mic_waits())"),
        "{hears}"
    );
}

/// The mic's wait lasts until the mic is open or held back, whichever way
/// the work leaves: the window hears of the mic first, the wait's end comes
/// behind it. A mic that was held back in the lobby shows off there, unless
/// something was pressed since.
#[test]
fn the_mics_wait_lasts_until_it_is_open_or_held_back() {
    let work = of("    fn mute_to(");
    in_order(
        work,
        &[
            "let turn = MUTE_TURNS.fetch_add(1, Ordering::SeqCst) + 1;",
            "let opens = (!muted && !pressed).then(|| {",
            "AgreedMicOpens {",
            "runtime().spawn(async move {",
            "let slot = call_slot().lock().await;",
            "if ask && !pressed {",
            "calling::set_call_muted_shown(true)",
            "calling::set_call_muted_shown(muted);",
            "drop(opens);",
            "publish.await",
        ],
    );
    assert_eq!(work.matches("drop(opens);").count(), 1);
    let calling = include_str!("backend_calling.rs");
    assert!(
        body(calling, "\nimpl Drop for AgreedMicOpens {", "\n}\n")
            .contains("self.qt.queue(move |this| this.agreed_mic_tried(turn));")
    );
    in_order(
        of("    fn agreed_mic_tried("),
        &[
            "if self.rust().agreed_join.is_some() {",
            "return;",
            "if calling::call_muted()",
            "== \"lobby\"",
            "&& mute_turn_stands(turn, MUTE_TURNS.load(Ordering::SeqCst))",
            "set_lobby_mic_asked(true);",
            "calling::set_agreed_mic_waits(false);",
        ],
    );
}

/// A headset that says it's muted counts, whatever the call has.
#[test]
fn a_headsets_mute_counts_while_the_mic_waits() {
    in_order(
        of("    pub(super) fn on_headset_action("),
        &[
            "Action::SetMuted(muted) => {",
            "calling_logic::device_mute_counts(muted, self.mic_shown_on(&state))",
            "self.mute_as_asked(muted);",
        ],
    );
}

/// A room's remote: its Mute is "already so" only when no mic is about to
/// open.
#[test]
fn a_room_remotes_mute_counts_while_the_mic_waits() {
    in_order(
        of("    pub fn room_remote_set_muted("),
        &[
            "calling_logic::device_mute_counts(mute, !calling::call_muted())",
            "self.mute_as_asked(mute);",
        ],
    );
    let remote = include_str!("room_remote.rs");
    in_order(
        &remote[remote.find("let state = RoomState {").unwrap()..],
        &[
            "muted: (crate::backend::calling::call_muted()",
            "&& !crate::backend::calling::agreed_mic_waits())",
            "|| !crate::backend::calling::call_has_audio(),",
        ],
    );
}

/// The phone that takes the audio over: muted, and the audio's end is the
/// mic's.
#[test]
fn the_phone_that_joined_ends_the_mics_wait() {
    let backend = include_str!("backend.rs");
    in_order(
        &backend[backend.find("\"call me: the phone joined\"").unwrap()..],
        &[
            "this.as_mut().mute_as_asked(true);",
            "this.as_mut().use_no_audio();",
        ],
    );
}

/// The meeting has us muted (an organizer, Mute all, its recording: a roster
/// says the same of each): the mic's wait ends, and a mic that opens without
/// a press never asks the meeting to lift that, read under the slot's lock.
#[test]
fn the_meetings_mute_holds_until_a_press() {
    let calling = include_str!("backend_calling.rs");
    in_order(
        body(calling, "\nfn show_meeting_mute(", "\n}\n"),
        &[
            "if call_generation() != generation {",
            "return;",
            "if server_muted {",
            "this.as_mut().muted_by_meeting();",
            "let turn = meeting_mute_turn(",
        ],
    );
    in_order(
        body(calling, "    fn muted_by_meeting(", "\n    }\n"),
        &[
            "if !calling::agreed_mic_waits() {",
            "return;",
            "== \"lobby\"",
            "set_lobby_mic_asked(true);",
            "self.agreed_mic_over();",
        ],
    );
    in_order(
        body(calling, "    fn mute_to(", "\n    }\n"),
        &[
            "let slot = call_slot().lock().await;",
            "let ask = route.ask;",
            "if ask && !pressed {",
            "window_shows_muted(true);",
            "return;",
            "call.ask_unmute()",
            "call.publish_mute_request(muted)",
        ],
    );
    // Only what opens by itself, and the recording's own mute, come without
    // a press.
    assert_eq!(calling.matches("mute_to(false, false)").count(), 1);
    assert_eq!(calling.matches("mute_to(true, false)").count(), 1);
}

/// OST's own mute zeroes a hands-free headset's gain, which comes back as
/// the headset's: nobody pressed, so it does nothing, also when it's heard
/// only after the call was unmuted again.
#[test]
fn osts_own_gain_is_no_press() {
    let start = include_str!("backend_qobject.rs");
    in_order(
        &start[start.find("hfp::start(").unwrap()..],
        &[
            "if muted && teams_cli::calling::hfp::zeroed_by_ost(&mic) {",
            "return;",
            "CALL.queue(move |call| {",
            "call.on_headset_action(",
        ],
    );
}

/// The lobby's screen asks for the call that waits there, and only while it
/// needs our agreement: the answer is that call's, as one in the meeting.
/// Its mic switch shows what was last asked, whichever way; a press that
/// only asks for the agreement isn't that. Off there ends the wait for the
/// mic alone.
#[test]
fn the_lobby_asks_for_its_own_call() {
    let calling = include_str!("backend_calling.rs");
    in_order(
        body(calling, "    pub fn lobby_asks_recording(", "\n    }\n"),
        &[
            "calling::call_state().to_string() == \"lobby\"",
            "&& calling::call_recording_consent_required()",
            "&& self.is_lobby_join(join_url);",
            "if asks {",
            "WindowCall::shown(self.rust())",
            ".consent_question = Some(question);",
        ],
    );
    let shown = body(calling, "    pub fn lobby_mic_on(", "\n    }\n");
    assert!(shown.contains("self.mic_shown_on(\"lobby\")"), "{shown}");
    in_order(
        body(calling, "    fn mic_shown_on(", "\n    }\n"),
        &[
            "let (_, asked) = lobby_join();",
            "calling_logic::mic_shown_on(",
            "state,",
            "calling::call_muted(),",
            "asked,",
            "calling::agreed_mic_waits(),",
        ],
    );
    in_order(
        body(calling, "    pub(super) fn mute_as_asked(", "\n    }\n"),
        &[
            "== \"lobby\"",
            "&& (muted || !calling::call_recording_consent_required())",
            "set_lobby_mic_asked(muted);",
            "self.mute_to(muted, true);",
        ],
    );
    in_order(
        body(calling, "    pub fn lobby_mic(", "\n    }\n"),
        &[
            "if step != calling_logic::LobbyMic::NotThisCall {",
            "if muted {",
            "self.as_mut().agreed_mic_over();",
            "} else if step != calling_logic::LobbyMic::AsIs {",
            "self.as_mut().end_agreed_join();",
        ],
    );
    in_order(
        body(calling, "    fn agreed_join_step(", "\n    }\n"),
        &[
            "== \"lobby\"",
            "set_lobby_mic_asked(false);",
            "self.as_mut().mute_to(false, false);",
        ],
    );
    // Both waits are told together, the whole one first: the mic's end
    // doesn't read as the question's.
    in_order(
        body(calling, "    fn wait_as_agreed(", "\n    }\n"),
        &[
            "calling::set_agreed_waits(",
            "calling::set_agreed_mic_waits(",
        ],
    );
}

/// The pre-join is told by its call as it comes up and at each change of it,
/// an update that comes late too; a page starts with nothing asked and
/// nothing answered, and a closed one keeps nothing.
#[test]
fn the_pre_join_is_told_as_its_call_changes() {
    let backend = include_str!("backend.rs");
    in_order(
        body(backend, "\nasync fn preheat_for_prejoin(", "\n}\n"),
        &[
            "placed_consent(&mut call, &v);",
            "p.call = Some(call);",
            "tell_prejoin_consent(&qt, &slot, &tag);",
        ],
    );
    let event = body(backend, "\nasync fn on_call_event(", "\n}\n");
    in_order(
        event,
        &[
            "tagged_call_logic::late_consent(&mut slot, tag, json)",
            "tell_prejoin_consent(qt, &slot, tag);",
            "return;",
            "&& consent_elsewhere(",
            "tell_prejoin_consent(qt, &slot, tag);",
        ],
    );
    let calling = include_str!("backend_calling.rs");
    in_order(
        body(calling, "    pub fn check_prejoin_phone(", "\n    }\n"),
        &[
            "clear_prejoin_answers();",
            "prejoin_consent::open(request.id(), &calling_logic::lobby_key(&url));",
            "calling::set_prejoin_recording_asks(false);",
            "preheat_for_prejoin(",
        ],
    );
    in_order(
        body(calling, "    pub fn cancel_prejoin(", "\n    }\n"),
        &[
            "clear_prejoin_answers();",
            "calling::set_prejoin_recording_asks(false);",
        ],
    );
    let clear = body(backend, "\npub(crate) fn clear_prejoin_answers(", "\n}\n");
    assert!(clear.contains("prejoin_consent::close();"));
}

/// The mic agreed to in the pre-join, opening by itself: mute_to's turns,
/// its work, which waits for the slot, and what ends the wait on the
/// window's thread, in the order a test runs them. What each handler does
/// is read in the source, by its own test.
struct Opening {
    turns: AtomicU64,
    mic: OpensByItself,
    /// Its own turn.
    turn: u64,
    open: bool,
}

impl Opening {
    /// Asked for, its work not run yet.
    fn asked() -> Self {
        let this = Self {
            turns: AtomicU64::new(6),
            mic: OpensByItself::none(),
            turn: 7,
            open: false,
        };
        assert_eq!(this.next(), 7);
        this.mic.begins(7);
        this
    }

    fn next(&self) -> u64 {
        self.turns.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn stands(&self, turn: u64) -> bool {
        super::super::mute_turn_stands(turn, self.turns.load(Ordering::SeqCst))
    }

    /// Its work has the slot.
    fn works(&mut self) {
        if self.stands(self.turn) && self.mic.may(self.turn) {
            self.open = true;
        }
    }

    /// A mute's work has it.
    fn mutes(&mut self, turn: u64) {
        if self.stands(turn) {
            self.open = false;
        }
    }
}

/// A handler (`start` in `text`) and what it does there, in this order.
fn does(text: &str, start: &str, end: &str, steps: &[&str]) {
    in_order(body(text, start, end), steps);
}

const CALLING: &str = include_str!("backend_calling.rs");

/// The screen locks while the mic is on its way open: shut behind the lock,
/// whether its work comes after that or has just run, with the window still
/// showing the call muted (Codex on #1294).
#[test]
fn a_lock_shuts_the_mic_that_is_opening_by_itself() {
    for opened in [false, true] {
        let mut o = Opening::asked();
        if opened {
            o.works();
            assert!(o.open);
        }
        assert!(o.mic.stops(), "the lock wasn't told");
        let mute = o.next();
        o.works();
        o.mutes(mute);
        o.works();
        assert!(!o.open, "open behind the lock, opened before it: {opened}");
    }
    does(
        include_str!("backend.rs"),
        "\npub fn machine_lock_changed(",
        "\n}\n",
        &[
            "if prejoin_consent::AGREED_MIC.stops() {",
            "this.as_mut().mute_as_asked(true);",
            "this.as_mut().nothing_opens_by_itself();",
            "!= \"connected\" {",
        ],
    );
}

/// Your own mute, whichever button: its turn is the newest, so it shuts what
/// has opened and what comes late opens nothing.
#[test]
fn your_own_mute_shuts_the_mic_that_is_opening_by_itself() {
    for opened in [false, true] {
        let mut o = Opening::asked();
        if opened {
            o.works();
        }
        o.mic.stops();
        let mute = o.next();
        o.mutes(mute);
        o.works();
        assert!(!o.open, "open after your mute, opened before it: {opened}");
    }
    does(
        CALLING,
        "    pub(super) fn mute_as_asked(",
        "\n    }\n",
        &[
            "self.as_mut().agreed_mic_over();",
            "self.mute_to(muted, true);",
        ],
    );
}

/// What ends the wait without a mute of its own (`step` in `start`): only
/// the work that comes late finds out, by itself. `ends` is what takes its
/// way from it.
fn ended_without_a_mute(start: &str, step: &str, ends: &str) {
    let mut o = Opening::asked();
    o.mic.stops();
    o.works();
    assert!(!o.open, "opened after its wait was ended");
    let end = "\n    }\n";
    does(CALLING, start, end, &[step]);
    does(
        CALLING,
        ends,
        end,
        &["prejoin_consent::AGREED_MIC.stops();"],
    );
}

/// By a hold, the call's end: the mic and the lobby's camera.
fn ended_with_the_camera(start: &str) {
    let all = "self.as_mut().nothing_opens_by_itself();";
    ended_without_a_mute(start, all, "    pub(super) fn end_agreed_join(");
    let steps = ["lobby_camera = false;", "self.end_agreed_join();"];
    in_order(of("    pub(super) fn nothing_opens_by_itself("), &steps);
}

/// Hold: nothing opens during it, nor with Resume.
#[test]
fn a_hold_stops_the_mic_that_is_opening_by_itself() {
    ended_with_the_camera("    pub fn toggle_hold(");
}

/// Leaving, by you or the other side, and the next call's start.
#[test]
fn leaving_stops_the_mic_that_is_opening_by_itself() {
    for start in [
        "    pub(super) fn end_call_ui(",
        "    pub(super) fn reset_recording_consent(",
    ] {
        ended_with_the_camera(start);
    }
}

const MIC_OVER: &str = "    fn agreed_mic_over(";

/// The meeting mutes us: open again only by a press, which asks it.
#[test]
fn the_meetings_mute_stops_the_mic_that_is_opening_by_itself() {
    let start = "    fn muted_by_meeting(";
    ended_without_a_mute(start, "self.agreed_mic_over();", MIC_OVER);
}

/// Without the computer's audio.
#[test]
fn no_audio_stops_the_mic_that_is_opening_by_itself() {
    let start = "    pub fn use_no_audio(";
    ended_without_a_mute(start, "self.as_mut().agreed_mic_over();", MIC_OVER);
}

/// Nothing ended it: it opens. After that a lock finds nothing on its way
/// (the window shows the mic on by then, which it mutes as always), and an
/// older turn's end isn't a newer one's.
#[test]
fn a_mic_nobody_stopped_opens_and_its_way_is_over() {
    let mut o = Opening::asked();
    o.mic.is_over(3);
    o.works();
    assert!(o.open, "stopped by an older turn's end");
    o.mic.is_over(o.turn);
    assert!(!o.mic.stops(), "still on its way");
    assert!(!o.mic.may(o.turn));
    // Its turn is noted before the work waits for the slot, and looked at
    // under the slot's lock before any mic is touched.
    in_order(
        of("    fn mute_to("),
        &[
            "let turn = MUTE_TURNS.fetch_add(1, Ordering::SeqCst) + 1;",
            "prejoin_consent::AGREED_MIC.begins(turn);",
            "let slot = call_slot().lock().await;",
            "if !mute_turn_stands(turn, MUTE_TURNS.load(Ordering::SeqCst)) {",
            "if opens.is_some() && !prejoin_consent::AGREED_MIC.may(turn) {",
            "return;",
            "let route = mute_route(",
            "set_muted(",
        ],
    );
    in_order(
        of("    fn agreed_mic_tried("),
        &[
            "prejoin_consent::AGREED_MIC.is_over(turn);",
            "if self.rust().agreed_join.is_some() {",
        ],
    );
}

/// The camera chosen in the pre-join, or asked for in the lobby, is no press:
/// the mic chosen with it still opens. A press on the camera ends that.
#[test]
fn the_camera_that_was_chosen_leaves_the_mic_its_way() {
    for start in [
        "    fn agreed_join_step(",
        "    pub fn camera_as_joined(",
        "    fn lobby_camera_agreed(",
    ] {
        let f = of(start);
        assert!(f.contains(".turn_camera();"), "{start}");
        assert!(!f.contains("toggle_camera()"), "{start}");
    }
    let turn = of("    fn turn_camera(");
    for ends in ["end_agreed_join", "nothing_opens_by_itself", "AGREED_MIC"] {
        assert!(!turn.contains(ends), "{ends}");
    }
    in_order(
        of("    pub fn toggle_camera("),
        &["self.as_mut().end_agreed_join();", "self.turn_camera();"],
    );
}

/// A Yes in the lobby to the camera's question holds for that press, also
/// when we're let in before the meeting has our answer; still in the lobby,
/// its switch goes on instead (PreJoin.qml). A lock, a hold, a No, an answer
/// that didn't go or the camera's own turn meanwhile end it; a press that
/// only asks again, or one on the mic, doesn't (Codex on #1294).
#[test]
fn the_lobbys_yes_for_the_camera_holds_once_were_let_in() {
    let opens = super::super::calling_logic::lobby_camera_opens;
    assert!(opens(true, "connected", false), "the Yes was lost");
    assert!(!opens(true, "lobby", false), "the lobby's switch does that");
    assert!(!opens(true, "ended", false));
    assert!(
        !opens(true, "connected", true),
        "it's on: that turns it off"
    );
    assert!(!opens(false, "connected", false), "nothing asked for it");
    in_order(
        of("    pub fn recording_consent("),
        &[
            "let Some(asked) = consent_answer_call(",
            "if !agree || action == \"lobbyCamera\" {",
            "lobby_camera = agree;",
            "runtime().spawn(async move {",
            "Err(e) => {",
            "if action == \"lobbyCamera\" {",
            "lobby_camera = false;",
            "recording_consent_failed(",
            "if !shown(&this) {",
            "return;",
            "this.as_mut().show_recording_consent(state);",
            "if !agree {",
            "return;",
            "\"lobbyCamera\" => this.as_mut().lobby_camera_agreed(),",
        ],
    );
    in_order(
        of("    fn lobby_camera_agreed("),
        &[
            "std::mem::take(&mut self.as_mut().rust_mut().lobby_camera);",
            "calling_logic::lobby_camera_opens(waits, &state, calling::call_camera_on())",
            "self.turn_camera();",
        ],
    );
    in_order(
        of("    fn turn_camera("),
        &[
            "self.as_mut().ask_recording_consent(\"camera\");",
            "return;",
            "self.as_mut().rust_mut().lobby_camera = false;",
            "runtime().spawn(async move {",
        ],
    );
    for mic in ["    pub(super) fn mute_as_asked(", "    fn mute_to("] {
        let f = of(mic);
        assert!(
            !f.contains("lobby_camera") && !f.contains("nothing_opens"),
            "{mic}"
        );
    }
}
