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

/// Teams' go-to search matches a group chat on its members' names as well,
/// and shows them under its topic; a group made in Skype is no different. A
/// team's old channel, opened too, isn't kept as one.
#[tokio::test]
async fn a_skype_groups_members_are_known_once_read() {
    let _sync = net_tests::chat_list_turn().await;
    const NAMED: &str = "19:1317named@thread.skype";
    const UNNAMED: &str = "19:1317unnamed@thread.skype";
    const CHANNEL: &str = "19:1317oldchannel@thread.skype";
    const ANN: &str = "8:orgid:00000000-0000-0000-1317-0000000000a1";
    const BEN: &str = "8:orgid:00000000-0000-0000-1317-0000000000b1";
    let server = MockServer::start();
    let client = server.sign_in();
    net_tests::mock_aad(&server, "test-mt");
    let row = |id: &str, thread: serde_json::Value| {
        json!({ "id": id, "threadProperties": thread, "lastMessage": {
            "id": "1790000000001", "composetime": "2026-11-19T09:00:00.000Z",
            "from": format!("https://example.test/contacts/{ANN}"), "imdisplayname": "Ann",
            "messagetype": "Text", "content": "Hello",
        } })
    };
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations?view=mychats",
        200,
        json!({ "conversations": [
            row(NAMED, json!({ "threadType": "chat", "topic": "Old friends" })),
            row(UNNAMED, json!({ "threadType": "chat" })),
            row(CHANNEL, json!({ "threadType": "topic", "topic": "A channel" })),
        ] }),
    );
    let me = net_tests::me_mri();
    for id in [NAMED, UNNAMED, CHANNEL] {
        server.json(
            "GET",
            &net_tests::thread_url(id),
            200,
            json!({ "members": [{ "id": me }, { "id": ANN }, { "id": BEN }] }),
        );
    }
    let profile = |mri: &str, given: &str, surname: &str| {
        json!({ "mri": mri, "displayName": format!("{given} {surname}"),
            "givenName": given, "surname": surname })
    };
    net_tests::mock_short_profiles(
        &server,
        net_tests::SHORT_PROFILE,
        vec![
            profile(&me, "Test", "User"),
            profile(ANN, "Ann", "Alpha"),
            profile(BEN, "Ben", "Beta"),
        ],
    );
    // (The two others' names and how many members there are. Your own name is
    // whatever a test before this one left for you, or none: the names are
    // the process's.)
    let names = ["Ann Alpha", "Ben Beta"].map(String::from);
    let members = |c: &ChatInfo| -> (Vec<String>, usize) {
        let all = c.member_names.iter().cloned();
        let (others, yours): (Vec<_>, Vec<_>) = all.partition(|n| names.contains(n));
        assert!(yours.len() <= 1, "{yours:?}");
        (others, c.member_count)
    };

    // One without a name is named after its members: they are read at once.
    let chats = list_chats_data(&client, 10).await.unwrap();
    let c = net_tests::find(&chats, UNNAMED);
    assert_eq!(c.name, "Ann and Ben");
    assert_eq!(members(c), (names.to_vec(), 3));
    // One with a name has them once it's opened.
    let c = net_tests::find(&chats, NAMED);
    assert_eq!((c.member_names.len(), c.member_count), (0, 0));

    for id in [NAMED, CHANNEL] {
        thread_member_ids(&client, id).await.unwrap();
    }
    let read = [me, ANN.to_string(), BEN.to_string()];
    assert_eq!(known_title_members(NAMED), read);
    assert!(known_title_members(CHANNEL).is_empty(), "an old channel's");

    let chats = list_chats_data(&client, 10).await.unwrap();
    let c = net_tests::find(&chats, NAMED);
    assert_eq!(members(c), (names.to_vec(), 3));
    assert_eq!(
        (c.name.as_str(), &c.member_title[..]),
        ("Old friends", "Ann and Ben")
    );
}
