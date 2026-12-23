// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The re-registration at a new push address (links_update.rs).

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn addr(n: u32) -> Option<(String, String)> {
    Some((format!("https://t/{n}/"), format!("ep-{n}")))
}

/// Each address is handled once, in turn: the next waits for the one being
/// handled (never two at once), and of those published meanwhile only the
/// newest is handled.
#[tokio::test(start_paused = true)]
async fn each_new_address_is_handled_once_and_never_two_at_once() {
    let (tx, rx) = tokio::sync::watch::channel(None);
    let handled = Rc::new(RefCell::new(Vec::new()));
    let busy = Rc::new(Cell::new(0u32));
    let most = Rc::new(Cell::new(0u32));
    let (h, b, m) = (handled.clone(), busy.clone(), most.clone());
    let local = tokio::task::LocalSet::new();
    let nudge: &'static tokio::sync::Notify = Box::leak(Box::default());
    local.spawn_local(follow(rx, nudge, move |surl, _epid| {
        let (h, b, m) = (h.clone(), b.clone(), m.clone());
        async move {
            b.set(b.get() + 1);
            m.set(m.get().max(b.get()));
            // Each takes 5 s (a slow answer).
            tokio::time::sleep(Duration::from_secs(5)).await;
            h.borrow_mut().push(surl);
            b.set(b.get() - 1);
        }
    }));
    local
        .run_until(async {
            tokio::task::yield_now().await;
            tx.send_replace(addr(1));
            tokio::time::sleep(Duration::from_secs(1)).await;
            // Two more while the first is out: only the newest follows.
            tx.send_replace(addr(2));
            tx.send_replace(addr(3));
            tokio::time::sleep(Duration::from_secs(20)).await;
            // The same address again (a session publishing once more):
            // handed over again; the call side asks only once per address
            // (OutgoingCall::links_update_for).
            tx.send_replace(addr(4));
            tokio::time::sleep(Duration::from_secs(20)).await;
        })
        .await;
    assert_eq!(
        *handled.borrow(),
        ["https://t/1/", "https://t/3/", "https://t/4/"]
    );
    assert_eq!(most.get(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failure_is_sent_once_more_after_the_wait() {
    let tries = Cell::new(0u32);
    let t0 = tokio::time::Instant::now();
    let at = RefCell::new(Vec::new());
    let r: anyhow::Result<u32> = send_retried(
        || {
            tries.set(tries.get() + 1);
            at.borrow_mut().push(t0.elapsed());
            let n = tries.get();
            async move {
                if n == 1 {
                    anyhow::bail!("UpdateConversationLinks failed: HTTP 503")
                }
                Ok(n)
            }
        },
        || true,
    )
    .await;
    assert_eq!(r.unwrap(), 2);
    assert_eq!(*at.borrow(), [Duration::ZERO, RETRY_AFTER]);
}

#[tokio::test(start_paused = true)]
async fn only_one_retry() {
    let tries = Cell::new(0u32);
    let r: anyhow::Result<()> = send_retried(
        || {
            tries.set(tries.get() + 1);
            async { anyhow::bail!("UpdateConversationLinks failed: HTTP 503") }
        },
        || true,
    )
    .await;
    assert!(format!("{:#}", r.unwrap_err()).contains("HTTP 503"));
    assert_eq!(tries.get(), 2);
}

#[tokio::test(start_paused = true)]
async fn no_retry_once_the_address_changed_again() {
    let tries = Cell::new(0u32);
    let r: anyhow::Result<()> = send_retried(
        || {
            tries.set(tries.get() + 1);
            async { anyhow::bail!("UpdateConversationLinks failed: HTTP 503") }
        },
        || false,
    )
    .await;
    assert!(format!("{:#}", r.unwrap_err()).contains("push address changed"));
    assert_eq!(tries.get(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_success_is_sent_once() {
    let tries = Cell::new(0u32);
    let r = send_retried(
        || {
            tries.set(tries.get() + 1);
            async { anyhow::Ok(7) }
        },
        || true,
    )
    .await;
    assert_eq!(r.unwrap(), 7);
    assert_eq!(tries.get(), 1);
}

#[test]
fn the_answers_roster_is_read_where_a_conversation_response_has_it() {
    let participants = serde_json::json!({ "28:bot": { "state": "active" } });
    let top = serde_json::json!({ "roster": { "participants": participants } });
    assert_eq!(
        answer_roster(&top),
        Some(serde_json::json!({ "roster": { "participants": participants } }))
    );
    let nested = serde_json::json!({ "conversationResponse": { "roster": { "participants": participants } } });
    assert_eq!(answer_roster(&nested), answer_roster(&top));
    assert_eq!(answer_roster(&serde_json::json!({})), None);
    assert_eq!(answer_roster(&serde_json::Value::Null), None);
    assert_eq!(
        answer_roster(&serde_json::json!({ "roster": { "type": "Delta" } })),
        None
    );
}

/// A call that lands after its session's address was handled (it was being
/// joined then) has the live address handed over again.
#[tokio::test(start_paused = true)]
async fn a_nudge_hands_the_live_address_over_again() {
    let (tx, rx) = tokio::sync::watch::channel(None);
    let nudge: &'static tokio::sync::Notify = Box::leak(Box::default());
    let handled = Rc::new(RefCell::new(Vec::new()));
    let h = handled.clone();
    let local = tokio::task::LocalSet::new();
    local.spawn_local(follow(rx, nudge, move |surl, _epid| {
        let h = h.clone();
        async move { h.borrow_mut().push(surl) }
    }));
    local
        .run_until(async {
            tokio::task::yield_now().await;
            tx.send_replace(addr(1));
            tokio::time::sleep(Duration::from_secs(1)).await;
            nudge.notify_one();
            tokio::time::sleep(Duration::from_secs(1)).await;
        })
        .await;
    assert_eq!(*handled.borrow(), ["https://t/1/", "https://t/1/"]);
}
