// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The app bar asks for its bots' chats while the start's chat list is still
//! on its way (TASK-0893): they wait for it instead of asking the chat
//! service for both ids each bot's chat could have.

use super::*;
use crate::test_support::{MockServer, Reply, TENANT, signed_in_config};
use serde_json::json;
use std::sync::Mutex;

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const BOT: &str = "893b0700-0000-0000-0000-000000000001";
/// Longer than anything here takes: a wait for a request that never comes
/// fails its test instead of holding up the whole run.
const TOO_LONG: std::time::Duration = std::time::Duration::from_secs(30);

/// [`signed_in_config`] for an account of its own. The chats of a list read
/// are kept for the process by account (`OLDER`), so two tests with the same
/// account read each other's; that only one account's are kept is what
/// `chat_list_turn` is for.
fn own_account() -> crate::config::Config {
    let mut config = signed_in_config();
    config.set_identity(crate::identity::AccountIdentity::work(
        &uuid::Uuid::new_v4().to_string(),
        Some(TENANT.into()),
        None,
        None,
    ));
    config
}

#[tokio::test]
async fn a_bots_chat_waits_for_the_starts_list() {
    let _sync = net_tests::chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in_with(own_account());
    let me = client.object_id().unwrap();
    let chat = format!("19:{me}_{BOT}@unq.gbl.spaces");
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    let listed = chat.clone();
    server.on(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations?view=mychats"),
        move |_| {
            entered_tx.lock().unwrap().send(()).unwrap();
            released.lock().unwrap().recv().unwrap();
            Reply::json(
                200,
                json!({"conversations": [{"id": listed, "lastMessage": {
                    "id": "1", "messagetype": "Text", "content": "hi", "from": "x/28:bot",
                    "imdisplayname": "Bot", "originalarrivaltime": "2026-12-14T10:00:00.000Z"}}],
                    "_metadata": {}}),
            )
        },
    );
    let threads = format!("{CHAT_SVC}/v1/threads/");
    let thread = chat.clone();
    server.on("GET", &threads, move |_| {
        Reply::json(200, json!({"id": thread, "properties": {}}))
    });
    let list = async { list_chats_data(&client, 50).await.unwrap() };
    let bots = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        let other = "893b0700-0000-0000-0000-000000000002";
        let asked = futures::future::join(bot_chat(&client, BOT), bot_chat(&client, other));
        tokio::pin!(asked);
        // (Asked while the list is on its way: nothing goes out for them.)
        assert!(futures::poll!(&mut asked).is_pending());
        assert!(server.requests_to(&threads).is_empty());
        release.send(()).unwrap();
        asked.await
    };
    let both = async { tokio::join!(list, bots) };
    let (_, (found, none)) = tokio::time::timeout(TOO_LONG, both).await.unwrap();
    assert_eq!(found, Some((chat, false)));
    assert_eq!(none, None);
    let sent: Vec<String> = server
        .requests_to(&threads)
        .into_iter()
        .map(|r| r.url)
        .collect();
    assert_eq!(sent.len(), 1, "the listed chat's thread alone: {sent:?}");
}

/// They wait for the list itself, not for the names read after it: a group
/// chat with no title is named from its thread, and that read can be slow or
/// held (the app bar's own apps would show no sooner).
#[tokio::test]
async fn a_bots_chat_doesnt_wait_for_the_lists_names() {
    let _sync = net_tests::chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in_with(own_account());
    let me = client.object_id().unwrap();
    let chat = format!("19:{me}_{BOT}@unq.gbl.spaces");
    let group = "19:first-list-untitled-893@thread.v2";
    server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/users/ME/conversations?view=mychats"),
        200,
        json!({"conversations": [
            {"id": chat, "lastMessage": {"id": "1", "messagetype": "Text", "content": "hi",
                "from": "x/28:bot", "imdisplayname": "Bot",
                "originalarrivaltime": "2026-12-14T10:00:00.000Z"}},
            {"id": group, "threadProperties": {"threadType": "chat", "rosterVersion": 1}}],
            "_metadata": {}}),
    );
    let threads = format!("{CHAT_SVC}/v1/threads/");
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    let thread = chat.clone();
    server.on("GET", &threads, move |r| {
        if r.url.contains("first-list-untitled-893") {
            entered_tx.lock().unwrap().send(()).unwrap();
            // (Until let go, or the test is over.)
            let _ = released.lock().unwrap().recv();
            return Reply::json(200, json!({"id": group, "members": []}));
        }
        Reply::json(200, json!({"id": thread, "properties": {}}))
    });
    let list = async { list_chats_data(&client, 50).await.unwrap() };
    let bots = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        let found = tokio::time::timeout(FIRST_LIST_WAIT / 2, bot_chat(&client, BOT)).await;
        drop(release);
        found
    };
    let both = async { tokio::join!(list, bots) };
    let (_, found) = tokio::time::timeout(TOO_LONG, both).await.unwrap();
    assert_eq!(found.ok().flatten(), Some((chat, false)));
}
