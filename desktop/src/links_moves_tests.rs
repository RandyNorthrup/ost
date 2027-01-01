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

/// `test` on a runtime of its own, with the one call slot to itself.
fn with_the_slot(test: impl std::future::Future<Output = ()>) {
    let _serial = CALL_SLOT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.unwrap().block_on(test);
}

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
#[test]
fn a_new_push_address_reaches_the_calls_of_the_slot() {
    with_the_slot(new_push_addresses());
}

async fn new_push_addresses() {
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

/// A conversation's answer whose roster has live captions running.
fn with_captions() -> serde_json::Value {
    let captions = json!({ "closedCaptions": { "state": "Active", "userId": "u" } });
    json!({ "roster": { "participants": {
        "28:bdd75849-e0a6-4cce-8fc1-d7c0d4da43e5": { "endpoints": { "e": {
            "endpointMetadata": { "processingModes": captions }
        } } }
    } } })
}

/// Who was asked to catch up: the call's id, and whether captions run when
/// its recorder's state changed.
type CaughtUp = std::sync::Arc<std::sync::Mutex<Vec<(String, Option<bool>)>>>;

fn catching_up(
    all: &CaughtUp,
) -> impl Fn(String, Option<teams_cli::calling::roster::Processing>) -> std::future::Ready<()> + use<>
{
    let all = all.clone();
    move |id, processing| {
        all.lock()
            .unwrap()
            .push((id, processing.map(|p| p.captions)));
        std::future::ready(())
    }
}

/// The conversations with these callback tags made a missed move good, in
/// turn: who catches up.
async fn made_good_by(tags: &[&str]) -> Vec<(String, Option<bool>)> {
    let (tx, rx) = tokio::sync::broadcast::channel(8);
    for tag in tags {
        let made_good = teams_cli::calling::call_links::MadeGood {
            tag: tag.to_string(),
            answer: with_captions(),
        };
        tx.send(made_good).unwrap();
    }
    drop(tx);
    let all = CaughtUp::default();
    follow_made_good(rx, catching_up(&all)).await;
    let all = all.lock().unwrap();
    all.clone()
}

/// The call shown catches up as its conversation takes a new push address,
/// once: with the move, or with the keep-alive that made a missed one good
/// (TASK-1326). A meeting held under a breakout room only keeps its
/// recorder's state: its list is read as the room is left.
#[test]
fn the_call_shown_catches_up_once_its_conversation_moved() {
    with_the_slot(moves_of_the_shown_and_a_held_call());
}

async fn moves_of_the_shown_and_a_held_call() {
    let server = MockServer::start();
    server.sign_in();
    server.json("POST", test_call::LEG, 200, json!({}));
    let link = test_call::l("notificationLinks");
    server.json("POST", &link, 200, with_captions());
    let _live = Live::at(SESSION, EP);
    let call = test_call::call();
    let (id, tag) = (call.call_id().to_string(), call.call_tag().to_string());
    let changed = || (id.clone(), Some(true));

    call_slot().lock().await.outgoing = Some(test_call::call());
    let all = CaughtUp::default();
    move_call_links(SESSION.into(), EP.into(), catching_up(&all)).await;
    let moved = all.lock().unwrap().clone();

    call_slot().lock().await.outgoing = Some(test_call::call());
    let made_good = made_good_by(&["no such call", &tag, &tag]).await;

    {
        let mut slot = call_slot().lock().await;
        slot.outgoing = None;
        slot.held_main = Some((call, QString::default(), QString::default()));
    }
    let of_held = made_good_by(&[&tag]).await;
    let held = call_slot().lock().await.held_main.take();

    // (Looked at once the slot is empty again.)
    assert_eq!(moved, [changed()], "after the move");
    assert_eq!(server.requests_to(&link).len(), 1);
    // The state that hasn't changed isn't shown again; the list is read.
    assert_eq!(made_good, [changed(), (id.clone(), None)]);
    assert!(of_held.is_empty(), "a held meeting: {of_held:?}");
    assert!(held.unwrap().0.processing().captions, "its state is lost");
}

/// Updates were lost and the move to the new push address failed too: the
/// question on how the meeting stands (TASK-1221) is what the conversation
/// answers there first. The missed move is made good with it, once.
#[test]
fn a_question_after_a_loss_makes_a_missed_move_good() {
    with_the_slot(made_good_once(|id| async move {
        let went = teams_cli::calling::after_loss::Went::default();
        let _ = meeting_state(&id, &went).await;
    }));
}

/// So with the callbacks registered again as no roster push came.
#[test]
fn the_callbacks_registered_again_make_a_missed_move_good() {
    with_the_slot(made_good_once(resend_call_links));
}

/// Neither try of a move got there, and `ask` (with the call's id) is
/// answered at the new address, twice: the app is told the first time only.
async fn made_good_once<F: std::future::Future<Output = ()>>(ask: impl Fn(String) -> F) {
    let server = MockServer::start();
    server.sign_in();
    let link = test_call::l("notificationLinks");
    let answer = json!({ "roster": { "sequence": 1221 } });
    server.json("POST", &link, 200, answer.clone());
    let _live = Live::at(SESSION, EP);
    let mut call = test_call::call();
    let (id, tag) = (call.call_id().to_string(), call.call_tag().to_string());
    // (The process's: other tests' calls may be told of there too.)
    let mut made_good = teams_cli::calling::call_links::made_good();
    let mut told = || {
        std::iter::from_fn(|| made_good.try_recv().ok())
            .filter(|m| m.answer == answer)
            .map(|m| m.tag)
            .collect::<Vec<_>>()
    };
    let moves = call.links_update_for(SESSION, EP).is_some();
    let before = call.relinks();
    call_slot().lock().await.outgoing = Some(call);
    ask(id.clone()).await;
    let first = told();
    ask(id).await;
    let second = told();
    let call = call_slot().lock().await.outgoing.take();

    // (Looked at once the slot is empty again.)
    assert!(moves);
    assert_eq!(server.requests_to(&link).len(), 2);
    assert_eq!((before, call.unwrap().relinks()), (0, 1));
    assert_eq!(first, [tag], "nobody hears that it was made good");
    assert!(second.is_empty(), "made good twice");
}

/// The app listens for both from its start.
#[test]
fn the_app_follows_moves_and_those_made_good() {
    let source = include_str!("backend.rs");
    let start = source.split_once("fn start_links_update(").unwrap().1;
    let start = start.split_once("\n}\n").unwrap().0;
    for follows in [
        "spawn(follow_made_good(made_good, catch_up.clone()))",
        "spawn(follow_links(catch_up))",
    ] {
        assert!(start.contains(follows), "{follows}");
    }
}
