// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which calls of the slot are told of a new push address (links_moves.rs).

use super::call_waiting::Held;
use super::*;
use serde_json::json;
use teams_cli::calling::outgoing::test_call;
use teams_cli::test_support::MockServer;

const SESSION: &str = "https://pub-ent-usea-02-t.trouter.teams.microsoft.com/v4/f/def/";
const EP: &str = "ep-2";
const LEG: &str = "https://cc-uswe-01.cc.skype.com/cc/v1/leg";

/// The live address of this thread, none again afterwards.
struct Live;

impl Live {
    fn at(surl: &str, epid: &str) -> Self {
        teams_cli::trouter::test_endpoint::set(Some((surl.into(), epid.into())));
        Self
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        teams_cli::trouter::test_endpoint::set(None);
    }
}

/// An answered call on a leg of its own.
fn answered() -> ActiveCall {
    let mut call = ActiveCall::answered_for_tests(json!({}));
    let moved = json!({
        "callAgentPath": "call/mediaAcknowledgement/",
        "callTag": call.call_tag(),
        "body": { "links": { "callLeg": LEG } },
    });
    assert!(call.retarget(&moved.to_string()));
    call
}

fn legs(m: &Moves) -> usize {
    m.0.iter().filter(|m| m.leg.is_some()).count()
}

#[tokio::test]
async fn each_call_of_the_slot_is_told_once_wherever_it_is() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", test_call::LEG, 200, json!({}));
    server.json("POST", LEG, 200, json!({}));
    let mut slot = CallSlot::default();
    let _live = Live::at(SESSION, EP);
    assert!(!behind(&slot), "no call");
    slot.active = Some(answered());
    assert!(behind(&slot), "an answered call");
    slot.held_main = Some((test_call::call(), QString::default(), QString::default()));
    slot.consult = Some(test_call::call());
    slot.lobby_return = Some((test_call::call(), QString::default(), QString::default()));
    slot.outgoing = Some(test_call::call());
    // Held for a waiting call, one of each kind, and a preheated one.
    slot.waiting_held = Some(Held::for_tests(Some(answered()), None));
    slot.held_more = vec![Held::for_tests(None, Some(test_call::call()))];
    slot.preheat = Some(Preheat {
        url: String::new(),
        tag: String::new(),
        call: Some(test_call::call()),
        cancel: None,
        stop: Default::default(),
        breakout: None,
        joining: false,
        early: Vec::new(),
    });
    let moves = take(&mut slot, SESSION, EP);
    assert_eq!(legs(&moves), 8);
    assert!(!behind(&slot));
    assert_eq!(legs(&take(&mut slot, SESSION, EP)), 0);
    // Taken with the slot; sent without it.
    let shown = slot.outgoing.as_ref().unwrap().call_tag().to_string();
    let mut moves = moves;
    moves.send_leg(&shown, || true).await;
    assert_eq!(server.requests_to(test_call::LEG).len(), 1);
    moves.send_leg("no such call", || true).await;
    moves.send_rest(|| true).await;
    assert_eq!(server.requests_to(test_call::LEG).len(), 6);
    assert_eq!(server.requests_to(LEG).len(), 2);
}

#[tokio::test]
async fn nothing_goes_to_an_address_that_changed_again() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", LEG, 200, json!({}));
    let mut slot = CallSlot {
        active: Some(answered()),
        ..Default::default()
    };
    let _live = Live::at(SESSION, EP);
    take(&mut slot, SESSION, EP).send_rest(|| false).await;
    assert!(server.requests().is_empty());
    // The newer address is told, once.
    let newer = "https://pub-ent-usea-03-t.trouter.teams.microsoft.com/v4/f/ghi/";
    let _live = Live::at(newer, "ep-3");
    assert!(behind(&slot));
    take(&mut slot, newer, "ep-3").send_rest(|| true).await;
    assert_eq!(ends_at(&server), [newer]);
}

/// The addresses the answered call's leg was told of, in turn: where each
/// request has the call's end sent, under the call's own tag.
fn ends_at(server: &MockServer) -> Vec<String> {
    let end = |r: &teams_cli::test_support::Request| {
        let body = r.json();
        let url = body["callParticipantUpdate"]["links"]["end"].as_str();
        let at = url.and_then(|u| u.split_once("xa1b2c3d4e5f6/callAgent/"));
        at.unwrap_or_else(|| panic!("no address in {body}"))
            .0
            .to_string()
    };
    server.requests_to(LEG).iter().map(end).collect()
}

/// Waits until the answered call's leg was told `n` times.
async fn told(server: &MockServer, n: usize, why: &str) {
    let all = async {
        while server.requests_to(LEG).len() < n {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    let within = std::time::Duration::from_secs(20);
    assert!(tokio::time::timeout(within, all).await.is_ok(), "{why}");
}

/// What `start_links_update` runs, over the real call slot: a call that
/// lands there with its callbacks at an older address is told as the slot is
/// let go, and again at each new address a session publishes.
#[tokio::test]
async fn a_new_push_address_reaches_the_calls_of_the_slot() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", LEG, 200, json!({}));
    let _live = Live::at(SESSION, EP);
    let following = tokio::spawn(follow_links(|_, _| async {}));
    call_slot().lock().await.active = Some(answered());
    told(&server, 1, "not told as the slot was let go").await;
    let newer = "https://pub-ent-usea-03-t.trouter.teams.microsoft.com/v4/f/ghi/";
    let _live = Live::at(newer, "ep-3");
    teams_cli::trouter::announce_endpoint_for_test((newer.into(), "ep-3".into()));
    told(&server, 2, "not told of the published address").await;
    following.abort();
    call_slot().lock().await.active = None;
    assert_eq!(ends_at(&server), [SESSION, newer]);
}
