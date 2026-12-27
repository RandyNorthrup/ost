// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The app bar asks for its bots' chats while the start's chat list is still
//! on its way (TASK-0893): they wait for it instead of asking the chat
//! service for both ids each bot's chat could have.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;
use std::sync::Mutex;

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const BOT: &str = "893b0700-0000-0000-0000-000000000001";

#[tokio::test]
async fn a_bots_chat_waits_for_the_starts_list() {
    let server = MockServer::start();
    let client = server.sign_in();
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
    let (_, (found, none)) = tokio::join!(list, bots);
    assert_eq!(found, Some((chat, false)));
    assert_eq!(none, None);
    assert_eq!(
        server.requests_to(&threads).len(),
        1,
        "the listed chat's thread alone"
    );
}
