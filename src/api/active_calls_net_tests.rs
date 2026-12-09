// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The user call store through the local test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply};
use serde_json::json;

fn store_url() -> String {
    format!("{USER_STORE}/user/8:orgid:{ME_OID}/conversations")
}

#[tokio::test]
async fn the_accounts_calls_come_from_the_user_store_cache_busted() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &store_url(),
        200,
        json!([
            { "correlationId": "call-1", "userJoinTime": "2026-12-03T10:00:00Z",
              "groupContext": { "threadId": "19:m@thread.v2", "messageId": "0" },
              "meetingInfo": { "organizerId": "org", "tenantId": "ten" } },
            { "correlationId": "call-2", "participants": ["8:orgid:a", { "mri": "8:orgid:b" }, 3] },
            { "correlationId": "call-3", "paActiveCallDetails": { "activeCallState": false } },
            { "correlationId": "" },
        ]),
    );
    let calls = user_calls(&client).await.unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].id, "call-1");
    assert_eq!(calls[0].thread.as_deref(), Some("19:m@thread.v2"));
    assert_eq!(calls[0].organizer.as_deref(), Some("org"));
    assert_eq!(calls[0].joined.as_deref(), Some("2026-12-03T10:00:00Z"));
    assert_eq!(calls[1].participants, ["8:orgid:a", "8:orgid:b"]);
    assert_eq!(calls[1].thread, None);

    let sent = &server.requests_to(&store_url())[0];
    assert_eq!(sent.header("x-skypetoken"), Some("test-skype"));
    let nocache: u128 = sent.query("nocache").unwrap().parse().unwrap();
    assert!(nocache > 1_700_000_000_000, "{nocache}");
}

#[tokio::test]
async fn no_stored_calls_is_none_and_other_failures_are_errors() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", &store_url(), |_| Reply::status(404));
    assert!(user_calls(&client).await.unwrap().is_empty());
    server.on("GET", &store_url(), |_| Reply::status(403));
    assert!(user_calls(&client).await.is_err());
}

#[tokio::test]
async fn without_an_account_the_store_isnt_asked() {
    let server = MockServer::start();
    let mut cfg = crate::test_support::signed_in_config();
    cfg.identity = None;
    let client = server.sign_in_with(cfg);
    let err = user_calls(&client).await.unwrap_err();
    assert!(err.to_string().contains("no account identity"), "{err}");
    assert!(server.requests().is_empty());
}

#[test]
fn the_banner_and_a_join_skip_this_devices_own_calls() {
    let call = |id: &str, thread: Option<&str>, message: Option<&str>| UserCall {
        id: id.into(),
        thread: thread.map(str::to_string),
        message: message.map(str::to_string),
        participants: vec![],
        organizer: None,
        tenant: None,
        joined: None,
    };
    let calls = vec![
        call("A", Some("19:a"), None),
        call("B", Some("19:b"), Some("")),
        call("C", None, None),
    ];
    let mut dismissed = HashSet::new();
    assert_eq!(banner_call(&calls, &[], &[], &dismissed).unwrap().id, "A");
    assert_eq!(
        banner_call(&calls, &["a"], &[], &dismissed).unwrap().id,
        "B"
    );
    assert_eq!(
        banner_call(&calls, &[], &["19:a", "19:b"], &dismissed)
            .unwrap()
            .id,
        "C"
    );
    dismissed.insert("A".to_string());
    dismissed.insert("C".to_string());
    assert_eq!(banner_call(&calls, &[], &[], &dismissed).unwrap().id, "B");
    assert!(banner_call(&calls, &["B"], &[], &dismissed).is_none());

    // A meeting without a post is message "0", either way.
    assert_eq!(
        call_elsewhere(&calls, &[], &[], "19:b", "0").unwrap().id,
        "B"
    );
    assert_eq!(
        call_elsewhere(&calls, &[], &[], "19:a", "").unwrap().id,
        "A"
    );
    assert!(call_elsewhere(&calls, &[], &[], "19:a", "123").is_none());
    assert!(call_elsewhere(&calls, &["A"], &[], "19:a", "0").is_none());
    assert!(call_elsewhere(&calls, &[], &["19:a"], "19:a", "0").is_none());
    assert!(call_elsewhere(&calls, &[], &[], "", "0").is_none());

    let events = json!([
        { "join_url": "https://teams.microsoft.com/meet/1?p=x", "chat_id": "19:meet@thread.v2" },
        { "join_url": "https://teams.microsoft.com/meet/2?p=y", "chat_id": "not-a-chat" },
    ]);
    assert_eq!(
        chat_of_link(&events, "https://teams.microsoft.com/meet/1?p=x").as_deref(),
        Some("19:meet@thread.v2")
    );
    assert_eq!(
        chat_of_link(&events, "https://teams.microsoft.com/meet/2?p=y"),
        None
    );
    assert_eq!(chat_of_link(&events, ""), None);
    assert_eq!(chat_of_link(&json!({}), "x"), None);
    assert_eq!(
        calls_url("8:x", 5),
        format!("{USER_STORE}/user/8:x/conversations?nocache=5")
    );
}
