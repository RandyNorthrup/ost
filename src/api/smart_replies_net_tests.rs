// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Suggested replies against the local test server: the conversation's
//! `quickReplyAugmentation` property, and the feedback categories.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const CONV: &str =
    "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19%3Aone%40unq.gbl.spaces";

#[tokio::test]
async fn the_open_chats_suggestions_come_from_its_property() {
    let server = MockServer::start();
    let client = server.sign_in();
    let prop = json!({"suggestedActivities": [{
    "id": "s1", "timestamp": "2026-11-13T10:00:00Z", "replyToId": "1700",
    "suggestedActions": {"actions": [
        {"type": "imBack", "title": "Sounds good", "value": "Sounds good",
         "channelData": {"type": "reply", "utcTime": "2026-11-13T10:00:00Z"}}
    ]}}]})
    .to_string();
    server.json(
        "GET",
        CONV,
        200,
        json!({"id": "19:one@unq.gbl.spaces", "properties": {"quickReplyAugmentation": prop}}),
    );
    let set = for_chat(&client, "19:one@unq.gbl.spaces")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(set.target, "1700");
    assert_eq!(set.replies[0].title, "Sounds good");
    let sent = server.requests_to(CONV);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );

    // No property, or one that isn't JSON: none.
    server.json("GET", CONV, 200, json!({"properties": {}}));
    assert_eq!(
        for_chat(&client, "19:one@unq.gbl.spaces").await.unwrap(),
        None
    );
    server.json(
        "GET",
        CONV,
        200,
        json!({"properties": {"quickReplyAugmentation": "{"}}),
    );
    assert_eq!(
        for_chat(&client, "19:one@unq.gbl.spaces").await.unwrap(),
        None
    );
    server.on("GET", CONV, |_| Reply::status(500));
    assert!(for_chat(&client, "19:one@unq.gbl.spaces").await.is_err());
}

#[test]
fn suggestions_without_a_title_or_value_take_the_other() {
    let prop = json!({"suggestedActivities": [
        {"timestamp": "1", "replyToId": "9", "suggestedActions": {"actions": [
            {"value": "Only value", "channelData": {"utcTime": "t", "targetMessageId": "10"}},
            {"title": "Only title", "channelData": {"utcTime": "t"}},
            {"title": "No time"},
            {"title": "Unknown", "channelData": {"utcTime": "t", "type": "poll"}}
        ]}},
        {"timestamp": "0", "suggestedActions": {"actions": []}}
    ]})
    .to_string();
    let set = parse_with(&prop, Features::default()).unwrap();
    assert_eq!(set.replies.len(), 2);
    assert_eq!(
        (set.replies[0].title.as_str(), set.replies[0].value.as_str()),
        ("Only value", "Only value")
    );
    assert_eq!(set.replies[1].value, "Only title");
    // The first suggestion's target names the set.
    assert_eq!(set.target, "10");
    assert_eq!(set.replies[1].target, "9");
    assert!(parse_with("{}", Features::default()).is_none());
    assert!(!Features::default().shows("poll"));
}

#[test]
fn feedback_categories_follow_the_kinds_shown() {
    let k = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let text = feedback_categories(&k(&["reply"]));
    assert_eq!(text.len(), 6);
    assert_eq!(text[3], "The choices are repetitive");
    let meeting_text = feedback_categories(&k(&["reply", "meeting"]));
    assert_eq!(meeting_text[4], "I don't need to schedule a meeting");
    assert_eq!(meeting_text.len(), 7);
    let files = feedback_categories(&k(&["file_sharing"]));
    assert_eq!(files[0], "The suggestion is great!");
    assert_eq!(files.len(), 6);
    assert!(feedback_categories(&k(&["workflow"])).is_empty());
    // Only praise is a compliment; without a comment the categories are
    // the text.
    let r = feedback_report(
        &["The suggestion is great!".to_string()],
        "  ",
        &k(&["file_sharing"]),
        None,
    );
    assert_eq!(r.kind, "compliment");
    assert_eq!(r.text, "The suggestion is great!");
    assert!(r.context.contains("Suggestion types: file_sharing"));
    let r = feedback_report(&[], "", &k(&["reply"]), None);
    assert_eq!(r.kind, "problem");
}

/// A sign-in's end takes the kept suggestions from memory, and those whose
/// conversation's read was on its way aren't kept after it (TASK-1099).
#[tokio::test]
async fn kept_suggestions_dont_outlive_the_sign_in() {
    let server = MockServer::start();
    let client = server.sign_in();
    let (me, chat) = (
        client.self_mri().unwrap(),
        "19:signed-out-net1099@thread.v2",
    );
    let conversation = json!({ "properties": { "quickReplyAugmentation": "{}" } });
    note_read(&client, chat, pushes(&client, chat), &conversation);
    assert!(kept(&me, chat).is_some());
    crate::auth::oauth::forget_opened_chats();
    assert!(kept(&me, chat).is_none());
    let before = pushes(&client, chat);
    crate::auth::oauth::forget_opened_chats();
    note_read(&client, chat, before, &conversation);
    assert!(kept(&me, chat).is_none());
}
