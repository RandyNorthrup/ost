// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A compliance recorder's lookup (compliance_lookup_logic.rs,
//! TASK-0943.10): whom it asks about, whose list, what the answer says, where it goes.

use super::*;
use serde_json::{Value, json};
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

const REC: &str = "28:recorder-a";
const OTHER: &str = "28:recorder-b";
const LIST: &str = "https://cc-uswe-01.cc.skype.com/cc/v1/conv/answeredParticipants";

fn bots(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|b| b.to_string()).collect()
}

/// A recorder's entry in a participant list, saying `state`.
fn entry(id: &str, state: &str) -> Value {
    json!({
        "id": id,
        "endpoints": [{ "endpointMetadata": { "__platform": { "recording": {
            "compliance": { "state": state, "targets": ["8:orgid:ann"] }
        } } } }],
    })
}

/// A participant list naming `people`.
fn list(people: Vec<Value>) -> Value {
    json!({ "response": { "participants": people } })
}

/// `found`'s bots, each with its state.
fn states(found: &[ComplianceRecording]) -> Vec<(&str, &str)> {
    found
        .iter()
        .map(|r| (r.bot.as_str(), r.state.as_str()))
        .collect()
}

#[test]
fn each_recorder_is_asked_about_once_in_a_call() {
    let mut asked = (String::new(), Vec::new());
    keep_asked_of(&mut asked, "call-1");
    assert_eq!(asked, ("call-1".to_string(), Vec::new()));
    assert_eq!(not_asked_yet(&mut asked, bots(&[REC])), [REC]);
    // The same event delivered again asks nothing; one more recorder in it
    // is asked about alone.
    keep_asked_of(&mut asked, "call-1");
    assert!(not_asked_yet(&mut asked, bots(&[REC])).is_empty());
    assert_eq!(not_asked_yet(&mut asked, bots(&[REC, OTHER])), [OTHER]);
    assert_eq!(asked.1, [REC, OTHER], "noted as asked");
    assert!(not_asked_yet(&mut asked, Vec::new()).is_empty());
}

/// The policy's recorder is the same application in every call: that one
/// call asked about it says nothing of the next.
#[test]
fn a_new_call_asks_about_the_same_recorder_again() {
    let mut asked = ("call-1".to_string(), bots(&[REC]));
    keep_asked_of(&mut asked, "call-2");
    assert_eq!(asked, ("call-2".to_string(), Vec::new()));
    assert_eq!(not_asked_yet(&mut asked, bots(&[REC])), [REC]);
}

/// A placed call asks for its own list; an answered one for its own with
/// its call auth, and without it says so rather than asking.
#[tokio::test]
async fn the_list_asked_for_is_the_calls_own() {
    let server = MockServer::start();
    server.sign_in();
    let placed_list = test_call::l("getAllParticipants");
    server.json("POST", &placed_list, 200, json!({ "of": "placed" }));
    server.json("POST", LIST, 200, json!({ "of": "answered" }));
    let answered = || ActiveCall::answered_for_tests(json!({ "getAllParticipants": LIST }));
    let auth = CallAuth::load(answered().key()).await.ok();
    assert!(auth.is_some(), "the test call's own token");

    // (A placed call signs its own requests: none is loaded for it. It is
    // the one asked even beside an answered call.)
    for (slot, auth, of) in [
        (
            CallSlot {
                outgoing: Some(test_call::call()),
                ..Default::default()
            },
            &None,
            "placed",
        ),
        (
            CallSlot {
                outgoing: Some(test_call::call()),
                active: Some(answered()),
                ..Default::default()
            },
            &auth,
            "placed",
        ),
        (
            CallSlot {
                active: Some(answered()),
                ..Default::default()
            },
            &auth,
            "answered",
        ),
    ] {
        let request = list_request(&slot, auth).expect("a request");
        // (Sent without the call: it may have ended or been replaced.)
        drop(slot);
        assert_eq!(request.await.unwrap()["of"], of);
    }
    assert_eq!(server.requests_to(&placed_list).len(), 2);
    assert_eq!(server.requests_to(LIST).len(), 1);
}

#[tokio::test]
async fn a_list_that_cant_be_asked_for_says_why() {
    let server = MockServer::start();
    server.sign_in();
    let why = |slot: &CallSlot, auth: &Option<CallAuth>| {
        list_request(slot, auth)
            .err()
            .expect("nothing to ask")
            .to_string()
    };
    let slot = CallSlot {
        active: Some(ActiveCall::answered_for_tests(json!({}))),
        ..Default::default()
    };
    assert_eq!(why(&slot, &None), "No call auth for the answered call");
    // Its conversation names no participant list.
    let auth = CallAuth::load(slot.active.as_ref().unwrap().key())
        .await
        .ok();
    assert_eq!(why(&slot, &auth), "No participant list for this call");
    assert_eq!(
        why(&CallSlot::default(), &auth),
        "No call auth for the answered call"
    );
}

/// The service refusing the list is the request's failure, which
/// fetch_compliance_of tries again; it isn't read as an answer.
#[tokio::test]
async fn a_refused_list_is_an_error_not_an_answer() {
    let server = MockServer::start();
    server.sign_in();
    let slot = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    let list = test_call::l("getAllParticipants");
    server.json("POST", &list, 403, json!({ "message": "no" }));
    let refused = list_request(&slot, &None).expect("a request").await;
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(server.requests_to(&list).len(), 1);
}

#[test]
fn the_departures_are_noted_for_each_recorder_asked_about() {
    let left = |b: &str| if b == OTHER { 2 } else { 0 };
    assert_eq!(
        departed(&bots(&[REC, OTHER]), left),
        [(REC.to_string(), 0), (OTHER.to_string(), 2)]
    );
}

/// Recording by policy already on, or stopped meanwhile: the state the
/// list gives, as it gives it.
#[test]
fn an_answer_gives_the_recorders_states() {
    let asked = bots(&[REC, OTHER]);
    let was = departed(&asked, |_| 0);
    let a = answer(
        &list(vec![
            json!({ "id": "8:orgid:ann", "displayName": "" }),
            entry(REC, "Active"),
            entry(OTHER, "Inactive"),
        ]),
        &asked,
        &was,
        |_| 0,
    );
    assert_eq!(states(&a.found), [(REC, "Active"), (OTHER, "Inactive")]);
    assert_eq!(a.found[0].targets, ["8:orgid:ann"]);
    assert!(a.missing.is_empty(), "both are known now");
}

/// A recorder nobody asked about that the list names all the same counts:
/// there is no departure it could be older than.
#[test]
fn a_recorder_not_asked_about_counts_too() {
    let asked = bots(&[REC]);
    let a = answer(
        &list(vec![entry(REC, "Active"), entry(OTHER, "Active")]),
        &asked,
        &departed(&asked, |_| 0),
        |_| 0,
    );
    assert_eq!(states(&a.found), [(REC, "Active"), (OTHER, "Active")]);
    let a = answer(
        &list(vec![entry(OTHER, "Active")]),
        &asked,
        &departed(&asked, |_| 0),
        |b| u64::from(b == OTHER),
    );
    assert_eq!(states(&a.found), [(OTHER, "Active")]);
    assert_eq!(a.missing, [REC]);
}

/// A recorder that left while the list was out: the list is older than
/// that, so its "Active" doesn't show a recording that has stopped, and it
/// isn't asked about again. The one beside it isn't touched.
#[test]
fn a_recorder_that_left_meanwhile_is_neither_shown_nor_asked_about_again() {
    let asked = bots(&[REC, OTHER]);
    // (It had left, and come back, once before it was asked about.)
    let was = departed(&asked, |b| u64::from(b == REC));
    let now = |b: &str| if b == REC { 2 } else { 0 };
    let reply = list(vec![entry(REC, "Active"), entry(OTHER, "Active")]);
    let a = answer(&reply, &asked, &was, now);
    assert_eq!(states(&a.found), [(OTHER, "Active")]);
    assert!(a.missing.is_empty(), "gone: not asked about again");
    // Named or not, it's gone.
    let a = answer(&list(Vec::new()), &asked, &was, now);
    assert_eq!(a.missing, [OTHER]);
    // Left and back before it was asked about, and not since: still open.
    let a = answer(&list(Vec::new()), &asked, &was, |b| u64::from(b == REC));
    assert_eq!(a.missing, [REC, OTHER]);
    // An earlier departure alone doesn't count against the answer.
    let a = answer(&reply, &asked, &was, |b| u64::from(b == REC));
    assert_eq!(states(&a.found), [(REC, "Active"), (OTHER, "Active")]);
}

/// An answer that leaves a recorder open (no list, an empty or odd one, or
/// its entry without the recording's details) asks about it again.
#[test]
fn an_empty_or_odd_answer_leaves_the_recorder_to_be_asked_about_again() {
    let asked = bots(&[REC]);
    let was = departed(&asked, |_| 0);
    for reply in [
        Value::Null,
        json!({}),
        json!([]),
        json!("busy"),
        json!({ "participants": { "28:recorder-a": {} } }),
        list(Vec::new()),
        list(vec![json!(null), json!({ "displayName": "Recorder" })]),
        list(vec![json!({ "id": REC })]),
        list(vec![json!({ "id": REC, "endpoints": [{}] })]),
        list(vec![entry(REC, "")]),
    ] {
        let a = answer(&reply, &asked, &was, |_| 0);
        assert_eq!(
            a,
            Answer {
                found: Vec::new(),
                missing: asked.clone()
            },
            "{reply}"
        );
    }
}

/// The tag of a call placed in these tests, and of an answered one.
const PLACED: &str = "1234";
const ANSWERED: &str = "a1b2c3d4e5f6";

fn recorder(bot: &str, state: &str) -> ComplianceRecording {
    ComplianceRecording {
        bot: bot.into(),
        state: state.into(),
        ..Default::default()
    }
}

fn answered() -> ActiveCall {
    ActiveCall::answered_for_tests(json!({}))
}

/// The call shown, placed or answered, takes its own answer, by its
/// callback tag.
#[test]
fn an_answer_for_the_call_shown_goes_into_the_window() {
    let _server = MockServer::start();
    let found = [recorder(REC, "Active")];
    let mut placed = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    assert_eq!(goes_to(&mut placed, PLACED, &found), GoesTo::Shown);
    let mut taken = CallSlot {
        active: Some(answered()),
        ..Default::default()
    };
    assert_eq!(goes_to(&mut taken, ANSWERED, &found), GoesTo::Shown);
}

/// The main meeting held during a breakout room has its answer, not the
/// room shown.
#[test]
fn an_answer_for_the_held_main_meeting_stays_with_it() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        active: Some(answered()),
        held_main: Some((test_call::call(), QString::default(), QString::default())),
        ..Default::default()
    };
    let found = [recorder(REC, "Active")];
    assert_eq!(goes_to(&mut slot, PLACED, &found), GoesTo::HeldMain);
    assert_eq!(goes_to(&mut slot, ANSWERED, &found), GoesTo::Shown);
    // Neither's: the held meeting doesn't take another call's.
    assert_eq!(goes_to(&mut slot, "ended", &found), GoesTo::Gone);
    // (Between the two calls none is shown: the held one is still found.)
    slot.active = None;
    assert_eq!(goes_to(&mut slot, PLACED, &found), GoesTo::HeldMain);
}

/// A call held for a waiting one has its answer at once, to show when it
/// comes back; the call shown has none of it. The same answer again, or a
/// late one, changes nothing the held call knows.
#[test]
fn an_answer_for_a_held_call_is_kept_with_it() {
    let _server = MockServer::start();
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        waiting_held: Some(call_waiting::Held::for_tests(Some(answered()), None)),
        ..Default::default()
    };
    let kept = |slot: &CallSlot| slot.waiting_held.as_ref().unwrap().compliance();
    let found = [recorder(REC, "Active")];
    assert_eq!(goes_to(&mut slot, PLACED, &found), GoesTo::Shown);
    assert_eq!(kept(&slot), "", "the call shown's isn't the held one's");
    assert_eq!(goes_to(&mut slot, ANSWERED, &found), GoesTo::HeldCall);
    let first = kept(&slot);
    assert_eq!(
        states(&compliance::bots_from_window_json(&first)),
        [(REC, "Active")]
    );
    for again in [&found, &[recorder(REC, "Inactive")]] {
        assert_eq!(goes_to(&mut slot, ANSWERED, again), GoesTo::HeldCall);
        assert_eq!(kept(&slot), first);
    }
}

/// Its call ended or was replaced meanwhile: the answer isn't shown in the
/// other call, nor waited for. With no call at all it's looked for again.
#[test]
fn an_answer_for_a_call_no_longer_here_goes_nowhere() {
    let _server = MockServer::start();
    let found = [recorder(REC, "Active")];
    let mut placed = CallSlot {
        outgoing: Some(test_call::call()),
        waiting_held: Some(call_waiting::Held::for_tests(Some(answered()), None)),
        ..Default::default()
    };
    assert_eq!(goes_to(&mut placed, "ended", &found), GoesTo::Gone);
    let held = placed.waiting_held.as_ref().unwrap();
    assert_eq!(held.compliance(), "", "another held call's isn't touched");
    let mut taken = CallSlot {
        active: Some(answered()),
        ..Default::default()
    };
    assert_eq!(goes_to(&mut taken, "ended", &found), GoesTo::Gone);
    assert_eq!(
        goes_to(&mut CallSlot::default(), "ended", &found),
        GoesTo::NotSeen
    );
}

/// The held main meeting's state takes an answer only for a recorder it
/// knows nothing of: what its roster said since, a stop above all, stands.
#[test]
fn an_answer_only_fills_what_the_held_meeting_doesnt_know() {
    let now = filled_window("", &[recorder(REC, "Active")]);
    let bots = compliance::bots_from_window_json(&now);
    assert_eq!(states(&bots), [(REC, "Active")]);
    // Twice: once.
    assert_eq!(filled_window(&now, &[recorder(REC, "Active")]), now);
    // Stopped meanwhile: it stays stopped, and another one is added.
    let stopped = compliance::window_json(&[recorder(REC, "Inactive")]);
    let now = filled_window(
        &stopped,
        &[recorder(REC, "Active"), recorder(OTHER, "Active")],
    );
    let bots = compliance::bots_from_window_json(&now);
    assert_eq!(states(&bots), [(REC, "Inactive"), (OTHER, "Active")]);
    // Nothing found, or a state that isn't one: no recorder.
    assert_eq!(filled_window("", &[]), "");
    assert_eq!(filled_window("odd", &[]), "");
}
