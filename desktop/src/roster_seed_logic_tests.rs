// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A joined call's first roster (roster_seed_logic.rs, TASK-0943.10).

use super::*;
use serde_json::{Value, json};
use teams_cli::calling::outgoing::{OutgoingCall, test_call};
use teams_cli::calling::roster::{apply, roster_delta};
use teams_cli::test_support::MockServer;

const ME: &str = "8:orgid:me";
const ANN: &str = "8:orgid:ann";
const BO: &str = "8:orgid:bo";

/// The people a roster update names.
fn update(participants: Value) -> Vec<Participant> {
    let ev = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": participants } });
    roster_delta(&ev.to_string()).unwrap()
}

/// One endpoint of a person, muted by the meeting or not.
fn endpoint(muted: bool) -> Value {
    json!({ "call": { "mediaStreams": [
        { "label": "main-audio", "serverMuted": muted, "sourceId": 1, "type": "audio" }] } })
}

/// Us in a roster update, in the meeting role `role`.
fn me(role: &str) -> Vec<Participant> {
    update(
        json!({ ME: { "state": "active", "meetingRole": role, "details": { "displayName": "Me" } } }),
    )
}

/// `(id, name)`s as the service's participant list gives them.
fn listed(people: &[(&str, &str)]) -> Vec<Participant> {
    let people: Vec<Value> = people
        .iter()
        .map(|(id, name)| json!({ "id": id, "displayName": name }))
        .collect();
    OutgoingCall::participants_from(&json!({ "response": { "participants": people } }))
}

/// Ann as a list gives her to someone who may see her real name.
fn ann_named() -> Participant {
    let mut ann = listed(&[(ANN, "Attendee")]).remove(0);
    ann.unmasked_name = Some("Ann Lee".into());
    ann
}

fn ids(people: &[Participant]) -> Vec<&str> {
    people.iter().map(|p| p.id.as_str()).collect()
}

fn named(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|i| i.to_string()).collect()
}

#[test]
fn our_own_mute_is_our_own_endpoints() {
    let joined = update(json!({
        ANN: { "state": "active", "endpoints": { "ep-ann": endpoint(true) } },
        ME: { "state": "active", "endpoints": { "ep-1": endpoint(false) } },
    }));
    assert_eq!(own_server_muted(&joined, Some("ep-1")), Some(false));
    assert_eq!(own_server_muted(&joined, Some("ep-ann")), Some(true));
    // Us not in it yet, no roster at all, or no endpoint of ours known.
    assert_eq!(own_server_muted(&joined, Some("ep-2")), None);
    assert_eq!(own_server_muted(&[], Some("ep-1")), None);
    assert_eq!(own_server_muted(&joined, None), None);
    // Us in it twice (another device's entry first): this device's counts.
    let mut twice = update(json!({
        ME: { "state": "active", "endpoints": { "ep-other": endpoint(true) } } }));
    twice.extend(joined);
    assert_eq!(own_server_muted(&twice, Some("ep-1")), Some(false));
}

/// The answer to the list asked for last takes the people named since; an
/// answer that arrives twice finds nothing the second time.
#[test]
fn an_answer_takes_the_people_named_since_it_was_asked_for() {
    let mut since = Some((2, named(&[ANN])));
    assert_eq!(take_named_since(&mut since, 2), Some(named(&[ANN])));
    assert_eq!(since, None, "nothing is noted for it any more");
    assert_eq!(take_named_since(&mut since, 2), None, "a second answer");
    // Nobody named meanwhile is still that list's answer.
    let mut since = Some((3, HashSet::new()));
    assert_eq!(take_named_since(&mut since, 3), Some(HashSet::new()));
}

/// The call was replaced and the new one's list asked for: the older
/// answer is stale, and the new list's notes stay for its own.
#[test]
fn an_older_calls_answer_leaves_the_newer_ones_notes() {
    let mut since = Some((2, named(&[ANN])));
    assert_eq!(take_named_since(&mut since, 1), None);
    assert_eq!(since, Some((2, named(&[ANN]))));
    assert_eq!(take_named_since(&mut since, 2), Some(named(&[ANN])));
}

#[test]
fn only_the_placed_calls_own_list_counts() {
    let _server = MockServer::start();
    // The call ended: nothing is placed.
    assert!(!is_placed(&CallIds::default(), test_call::CALL_ID));
    let mut slot = CallSlot {
        outgoing: Some(test_call::call()),
        ..Default::default()
    };
    assert!(is_placed(&CallIds::of(&slot), test_call::CALL_ID));
    assert!(!is_placed(&CallIds::of(&slot), "another call"), "replaced");
    // An answered call's list isn't asked for here: its id doesn't count.
    slot.outgoing = None;
    slot.active = Some(ActiveCall::answered_for_tests(json!({})));
    assert!(!is_placed(&CallIds::of(&slot), test_call::CALL_ID));
    let answered = CallIds {
        answered: Some(test_call::CALL_ID.into()),
        ..Default::default()
    };
    assert!(!is_placed(&answered, test_call::CALL_ID));
}

#[test]
fn an_answer_counts_for_the_newest_list_of_the_same_call() {
    assert_eq!(still_counts(Some(named(&[BO])), true), Some(named(&[BO])));
    assert_eq!(still_counts(Some(HashSet::new()), true), Some(named(&[])));
    assert_eq!(still_counts(Some(named(&[BO])), false), None, "it ended");
    assert_eq!(still_counts(None, true), None, "a later list is out");
    assert_eq!(still_counts(None, false), None);
}

/// The list adds whom the roster hasn't; it is older than the updates, so
/// someone who left meanwhile stays gone.
#[test]
fn the_list_adds_whom_the_roster_lacks_and_undoes_no_update() {
    let mut roster = me("presenter");
    let left = update(json!({ BO: { "state": "inactive" } }));
    let since = named(&ids(&left));
    apply(&mut roster, left);
    let list = || listed(&[(ME, "Me"), (ANN, "Ann"), (BO, "Bo")]);
    assert_eq!(ids(&missing(&roster, ME, &since, list())), [ANN]);
    // Everyone is there already, or the list is empty: nothing to add.
    apply(&mut roster, listed(&[(ANN, "Ann")]));
    assert!(missing(&roster, ME, &since, list()).is_empty());
    assert!(missing(&roster, ME, &since, Vec::new()).is_empty());
}

/// Us not in the roster yet: the list adds us. Us listed twice is one
/// person in the roster. Someone the list has no name for is added too:
/// they are in the call.
#[test]
fn the_list_adds_us_once_and_people_without_a_name() {
    let list = listed(&[(ME, "Me"), ("8:orgid:ME", "Me"), (BO, "")]);
    let added = missing(&[], ME, &HashSet::new(), list);
    let bo = added.iter().find(|p| p.id == BO).expect("Bo is added");
    assert!(bo.name.is_empty() || !bo.roster_named, "{bo:?}");
    let mut roster = Vec::new();
    apply(&mut roster, added);
    let mut there = ids(&roster);
    there.sort_unstable();
    assert_eq!(there, [BO, ME]);
    // The list without us: only the others.
    let added = missing(&[], ME, &HashSet::new(), listed(&[(ANN, "Ann")]));
    assert_eq!(ids(&added), [ANN]);
}

/// A meeting that hides names: the real ones a list asked for as a
/// presenter gives are taken out once we're an attendee, or our role isn't
/// known; as a presenter they stay.
#[test]
fn the_lists_real_names_go_unless_we_present() {
    let real = |roster: &[Participant]| {
        let added = missing(roster, ME, &HashSet::new(), vec![ann_named()]);
        assert_eq!(ids(&added), [ANN], "she is added either way");
        added[0].unmasked_name.clone()
    };
    assert_eq!(real(&me("presenter")).as_deref(), Some("Ann Lee"));
    assert_eq!(real(&me("attendee")), None);
    assert_eq!(real(&[]), None, "our role isn't known");
}
