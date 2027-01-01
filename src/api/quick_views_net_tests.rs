// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Quick views against the local test server: the `48:` streams they read,
//! mention read states and the paged reminders stream.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const CONVS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";

fn stream(conv: &str) -> String {
    format!("{CONVS}{conv}/messages?view=msnp24Equivalent&pageSize=100")
}

fn record(id: &str, thread: &str, message: &str, at: &str, isread: &str) -> serde_json::Value {
    json!({"id": id, "originalarrivaltime": at,
           "properties": {"isread": isread, "activity": {
               "sourceThreadId": thread, "sourceMessageId": message,
               "sourceReplyChainId": message, "messagePreview": "hello",
               "activitySubtype": "saved"}}})
}

#[tokio::test]
async fn saved_followed_and_mentions_read_their_streams() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &stream("48:saved"),
        200,
        json!({"messages": [record("1", "19:a@thread.v2", "100", "2026-11-01T00:00:00Z", "true")]}),
    );
    // Never followed anything: the service has no such stream.
    server.json("GET", &stream("48:threads"), 404, json!({}));
    server.json(
        "GET",
        &stream("48:mentions"),
        200,
        json!({"messages": [record("2", "19:b@thread.tacv2", "200", "2026-11-02T00:00:00Z", "false")]}),
    );
    let s = saved(&client).await.unwrap();
    assert_eq!(s.len(), 1);
    assert_eq!(
        (s[0].thread_id.as_str(), s[0].message_id.as_str()),
        ("19:a@thread.v2", "100")
    );
    assert!(followed(&client).await.unwrap().is_empty());
    let m = mentions(&client).await.unwrap();
    assert_eq!(m.len(), 1);
    assert!(m[0].item.unread && m[0].item.channel);
    assert_eq!(m[0].record_id, "2");
    let sent = server.requests_to(CONVS);
    assert_eq!(sent.len(), 3);
    assert!(
        sent.iter()
            .all(|r| r.header("authentication") == Some("skypetoken=test-skype"))
    );

    // Any other refusal is an error.
    server.json("GET", &stream("48:saved"), 500, json!({}));
    assert!(saved(&client).await.is_err());
}

#[tokio::test]
async fn opening_a_mention_marks_its_record_read_once() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &stream("48:mentions"),
        200,
        json!({"messages": [
            record("11", "19:b@thread.v2", "200", "2026-11-02T00:00:00Z", "false"),
            record("12", "19:b@thread.v2", "300", "2026-11-03T00:00:00Z", "true")
        ]}),
    );
    server.on("PUT", CONVS, |_| Reply::status(200));
    assert!(
        mark_mention_read_for(&client, "19:b@thread.v2", "200")
            .await
            .unwrap()
    );
    let puts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PUT")
        .collect();
    assert_eq!(puts.len(), 1);
    assert_eq!(
        puts[0].path(),
        "/v1/users/ME/conversations/48%3Amentions/messages/11/properties"
    );
    assert_eq!(puts[0].query("name").as_deref(), Some("isread"));
    assert_eq!(puts[0].json(), json!({"isread": "true"}));
    // Already read, or not a mention: nothing is written.
    assert!(
        !mark_mention_read_for(&client, "19:b@thread.v2", "300")
            .await
            .unwrap()
    );
    assert!(
        !mark_mention_read_for(&client, "19:other@thread.v2", "1")
            .await
            .unwrap()
    );
    assert_eq!(
        server
            .requests()
            .iter()
            .filter(|r| r.method == "PUT")
            .count(),
        1
    );
}

#[tokio::test]
async fn mark_as_unread_writes_the_mention_and_its_activity() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("PUT", CONVS, |_| Reply::status(200));
    set_mention_read(&client, "11", "1700", false)
        .await
        .unwrap();
    let puts = server.requests_to(CONVS);
    assert_eq!(
        puts.iter().map(|r| r.path()).collect::<Vec<_>>(),
        [
            "/v1/users/ME/conversations/48%3Amentions/messages/11/properties",
            "/v1/users/ME/conversations/48%3Anotifications/messages/1700/properties"
        ]
    );
    assert!(puts.iter().all(|r| r.json() == json!({"isread": "false"})));

    // Ids that aren't message ids are refused before anything is sent.
    for (record, activity) in [("", ""), ("1a", ""), ("1", "x")] {
        assert!(
            set_mention_read(&client, record, activity, true)
                .await
                .is_err()
        );
    }
    assert_eq!(server.requests().len(), 2);

    server.on("PUT", CONVS, |_| Reply::status(500));
    assert!(set_mention_read(&client, "11", "", true).await.is_err());
}

fn reminder(i: usize, thread: &str) -> serde_json::Value {
    json!({"id": format!("{i}"), "originalarrivaltime": format!("2026-11-01T00:{:02}:{:02}Z", i / 60, i % 60),
           "properties": {"duedate": 1_800_000_000_000_i64 + i as i64, "activity": {
               "sourceThreadId": thread, "sourceMessageId": format!("{}", 1000 + i),
               "sourceReplyChainId": format!("{}", 1000 + i), "messagePreview": format!("r{i}")}}})
}

#[tokio::test]
async fn the_reminders_stream_is_read_page_by_page() {
    let server = MockServer::start();
    let client = server.sign_in();
    let back = format!("{CONVS}48%3Areminders/messages?startTime=1&syncState=abc");
    let first: Vec<_> = (0..100).map(|i| reminder(i, "19:r@thread.v2")).collect();
    server.json(
        "GET",
        &stream("48:reminders"),
        200,
        json!({"messages": first, "_metadata": {"backwardLink": back}}),
    );
    server.json(
        "GET",
        &back,
        200,
        json!({"messages": [reminder(100, "19:s@thread.v2")], "_metadata": {"backwardLink": ""}}),
    );
    let (all, whole) = reminder_records(&client).await.unwrap();
    assert_eq!(all.len(), 101);
    assert!(whole);
    let sent = server.requests_to(&back);
    assert_eq!(sent.len(), 1);
    // The page size is added when the link has none.
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("100"));
    assert_eq!(sent[0].query("syncState").as_deref(), Some("abc"));

    // A link that keeps going past ten pages: not the whole stream.
    let looping = format!("{CONVS}48%3Areminders/messages?pageSize=100&loop=1");
    let full: Vec<_> = (0..100).map(|i| reminder(i, "19:r@thread.v2")).collect();
    server.json(
        "GET",
        &stream("48:reminders"),
        200,
        json!({"messages": full.clone(), "_metadata": {"backwardLink": looping}}),
    );
    server.json(
        "GET",
        &looping,
        200,
        json!({"messages": full, "_metadata": {"backwardLink": looping}}),
    );
    let (all, whole) = reminder_records(&client).await.unwrap();
    assert!(!whole);
    assert_eq!(all.len(), 1100);
    assert_eq!(server.requests_to(&looping).len(), 10);
}

#[tokio::test]
async fn reminders_say_which_messages_you_saved() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &stream("48:reminders"),
        200,
        json!({"messages": [reminder(1, "19:r@thread.v2"), reminder(2, "19:s@thread.v2")]}),
    );
    server.json(
        "GET",
        &format!("{CONVS}19%3Ar%40thread.v2/rcmetadata"),
        200,
        json!({"rcMetadataList": [{"rootMessageId": 1001, "rcMetadata": {"s": 1}}]}),
    );
    // The other conversation's read fails: its reminder stays unsaved.
    server.json(
        "GET",
        &format!("{CONVS}19%3As%40thread.v2/rcmetadata"),
        500,
        json!({}),
    );
    let (items, whole) = reminders(&client, 1_700_000_000_000).await.unwrap();
    assert!(whole);
    assert_eq!(items.len(), 2);
    let r = items
        .iter()
        .find(|r| r.item.thread_id == "19:r@thread.v2")
        .unwrap();
    assert!(r.saved);
    assert!(!r.is_due);
    let s = items
        .iter()
        .find(|r| r.item.thread_id == "19:s@thread.v2")
        .unwrap();
    assert!(!s.saved);

    server.json("GET", &stream("48:reminders"), 500, json!({}));
    assert!(reminders(&client, 0).await.is_err());
}

/// TASK-0893: a stream that answered 404 (none yet) is empty for the rest
/// of the session with no further request; a push naming it, or saving,
/// following or a reminder here, reads it again.
#[tokio::test]
async fn a_missing_stream_is_asked_once_until_it_may_exist() {
    // (Its push names 48:saved for every test of the process: not while one
    // counts on none, chat_listed_stream_tests.rs.)
    let _turn = crate::api::chat_sync::net_tests::turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", &stream("48:saved"), 404, json!({}));
    server.json("GET", &stream("48:threads"), 404, json!({}));
    let reads = |conv: &str| server.requests_to(&stream(conv)).len();
    assert!(saved(&client).await.unwrap().is_empty());
    assert!(saved(&client).await.unwrap().is_empty());
    assert!(followed(&client).await.unwrap().is_empty());
    assert!(followed(&client).await.unwrap().is_empty());
    assert_eq!((reads("48:saved"), reads("48:threads")), (1, 1));
    // A push names 48:saved: it alone is read again.
    stream_changed("48:saved");
    saved(&client).await.unwrap();
    followed(&client).await.unwrap();
    assert_eq!((reads("48:saved"), reads("48:threads")), (2, 1));
    // Something saved, followed or reminded here: every stream again, and
    // a 404 just after isn't kept (the service writes the stream a moment
    // later: Codex on #764, a first reminder's retry).
    streams_may_exist(&client);
    saved(&client).await.unwrap();
    followed(&client).await.unwrap();
    assert_eq!((reads("48:saved"), reads("48:threads")), (3, 2));
    saved(&client).await.unwrap();
    assert_eq!(reads("48:saved"), 4);
    // A follow's metadata written (Codex on #764: set_following writes its
    // own): the followed threads are asked again.
    let conv = format!("{CONVS}19%3Afollow-net0893%40thread.v2");
    server.json("PUT", &format!("{conv}/rcmetadata/100"), 200, json!({}));
    server.json(
        "PUT",
        &format!("{conv}/messages/100/properties"),
        200,
        json!({}),
    );
    crate::api::msgactions::set_following(&client, "19:follow-net0893@thread.v2", "100", true)
        .await
        .unwrap();
    followed(&client).await.unwrap();
    assert_eq!(reads("48:threads"), 3);
}

/// Codex on #764: a push naming a stream while its first read is on its
/// way (made by another client meanwhile) outdates that read's 404, which
/// isn't kept: the next read asks the service.
#[tokio::test]
async fn a_404_older_than_a_push_naming_the_stream_isnt_kept() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", &stream("48:mentions"), |_| {
        // The push arrives before the answer does.
        stream_changed("48:mentions");
        Reply::json(404, json!({}))
    });
    assert!(mentions(&client).await.unwrap().is_empty());
    assert!(mentions(&client).await.unwrap().is_empty());
    assert_eq!(server.requests_to(&stream("48:mentions")).len(), 2);
}
