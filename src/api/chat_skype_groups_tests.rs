// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Group chats made in Skype, whose ids end as a team's old channels' do
//! (TASK-1317).

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

/// A group chat with an old `@thread.skype` id is listed with the chats, by
/// its topic; a team's old thread and channel aren't. From then on its id
/// counts as a chat's wherever only the id is at hand: what its page asks
/// for and keeps, and what a push of it brings.
#[tokio::test]
async fn a_skype_group_is_a_chat_and_an_old_channel_is_not() {
    let _sync = net_tests::chat_list_turn().await;
    const GROUP: &str = "19:1317group@thread.skype";
    const UNTYPED: &str = "19:1317untyped@thread.skype";
    const TEAM: &str = "19:1317team@thread.skype";
    const CHANNEL: &str = "19:1317channel@thread.skype";
    for id in [GROUP, UNTYPED, TEAM, CHANNEL] {
        assert!(is_channel_thread(id), "{id}: nothing known yet");
    }
    let server = MockServer::start();
    let client = server.sign_in();
    let row = |id: &str, thread: serde_json::Value| {
        json!({ "id": id, "threadProperties": thread, "lastMessage": {
            "id": "1790000000001", "composetime": "2026-11-19T09:00:00.000Z",
            "from": "https://example.test/contacts/8:live:ann", "imdisplayname": "Ann",
            "messagetype": "Text", "content": "Hello",
        } })
    };
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations?view=mychats",
        200,
        json!({ "conversations": [
            row(GROUP, json!({ "threadType": "chat", "topic": "Old friends" })),
            row(UNTYPED, json!({ "topic": "Older friends" })),
            row(TEAM, json!({ "threadType": "space", "topic": "A team" })),
            row(CHANNEL, json!({ "threadType": "topic", "topic": "A channel" })),
        ] }),
    );
    let chats = list_chats_data(&client, 10).await.unwrap();
    let listed: Vec<(String, String, bool)> = listed_chats(chats, "Test User")
        .into_iter()
        .filter(|c| c.id != "48:notes")
        .map(|c| (c.id, c.name, c.is_group))
        .collect();
    assert_eq!(
        listed,
        [
            (GROUP.to_string(), "Old friends".to_string(), true),
            (UNTYPED.to_string(), "Older friends".to_string(), true),
        ]
    );

    let page = |id: &str| crate::api::messages::messages_url("https://chat.test", id, 20, None);
    let pushed = |id: &str| {
        crate::event_hub::ChatPush::parse(
            &json!({ "resourceType": "NewMessage", "resource": {
                "id": "1790000000002", "type": "Message", "messagetype": "Text",
                "conversationLink": format!("https://chat.test/v1/users/ME/conversations/{id}"),
                "from": "https://chat.test/v1/users/ME/contacts/8:live:ann",
                "composetime": "2026-11-19T09:01:00.000Z",
                "originalarrivaltime": "2026-11-19T09:01:00.000Z", "content": "Hi",
            } })
            .to_string(),
        )
        .whole_messages()
        .iter()
        .any(|w| w.complete)
    };
    for (id, channel) in [
        (GROUP, false),
        (UNTYPED, false),
        (TEAM, true),
        (CHANNEL, true),
    ] {
        assert_eq!(is_channel_thread(id), channel, "{id}");
        assert_eq!(
            page(id).contains("supportsMessageProperties"),
            !channel,
            "{id}: its page"
        );
        assert_eq!(
            crate::api::messages::keeps_tombstones(id),
            channel,
            "{id}: others' deleted messages"
        );
        assert_eq!(pushed(id), !channel, "{id}: a push shown at once");
    }
}
