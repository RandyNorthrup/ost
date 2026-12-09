// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The find pane's requests, against the local test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};
use serde_json::json;

const CHAT: &str = "19:ef213c7c46cf4036b11608300e96fee4@thread.v2";
const MSGS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";

/// A message's address at the chat service (ids escaped as the client
/// sends them).
fn msg_url(thread: &str, id: &str) -> String {
    format!("{MSGS}{}/messages/{id}", crate::api::path_segment(thread))
}

/// Azure AD mints the search token from the stored sign-in.
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "minted-substrate", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn message_result(id: &str, summary: &str) -> serde_json::Value {
    json!({
        "Type": "Message",
        "HitHighlightedSummary": summary,
        "Source": {
            "InternetMessageId": id,
            "ClientThreadId": CHAT,
            "DateTimeSent": "2026-11-10T10:00:00Z",
            "From": {"EmailAddress": {"Name": "OST Test 2", "Address": "t2@x.com"}},
            "Extensions": {"SkypeSpaces_ConversationPost_Extension_ThreadType": "chat"}
        }
    })
}

fn reply(results: Vec<serde_json::Value>) -> serde_json::Value {
    json!({"EntitySets": [{"SearchTerms": ["bubble"], "ResultSets": [{"Total": 7, "MoreResultsAvailable": true, "Results": results}]}]})
}

fn chat_message(id: &str, html: &str, subject: &str) -> serde_json::Value {
    json!({
        "id": id,
        "messagetype": "RichText/Html",
        "content": html,
        "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:t2",
        "imdisplayname": "OST Test 2",
        "originalarrivaltime": "2026-11-10T10:00:00.000Z",
        "properties": {"subject": subject}
    })
}

#[tokio::test]
async fn a_chat_search_posts_teams_query_and_reads_each_message_whole() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        SEARCH_URL,
        200,
        reply(vec![
            message_result("1", "cut <b>bubble</b>…"),
            message_result("2", "a <b>bubble</b> post…"),
            message_result("3", "gone <b>bubble</b>"),
        ]),
    );
    server.json(
        "GET",
        &msg_url(CHAT, "1"),
        200,
        chat_message("1", "<p>the whole bubble message</p>", ""),
    );
    server.json(
        "GET",
        &msg_url(CHAT, "2"),
        200,
        chat_message("2", "<p>body text</p>", "Weekly bubble"),
    );
    server.json("GET", &msg_url(CHAT, "3"), 404, json!({"message": "gone"}));

    let f = Filters::default();
    let found = search(&client, CHAT, "bubble", &f, 0, "UTC", ME_OID, TENANT)
        .await
        .unwrap();

    let sent = server.requests_to(SEARCH_URL);
    assert_eq!(sent.len(), 1);
    let r = &sent[0];
    assert!(r.header("authorization").unwrap().starts_with("Bearer "));
    assert_eq!(r.header("x-client-flights"), Some(FLIGHTS));
    assert_eq!(r.header("x-client-version"), Some("T2.1"));
    let anchor = format!("OID:{ME_OID}@{TENANT}");
    assert_eq!(r.header("x-anchormailbox"), Some(anchor.as_str()));
    assert_eq!(
        r.header("x-routingparameter-sessionkey"),
        Some(anchor.as_str())
    );
    assert_eq!(
        r.header("client-request-id"),
        r.header("x-ms-request-id"),
        "one request id in both headers"
    );
    // Teams' body, but for its fresh ids.
    let mut sent_body = r.json();
    let mut expected = query_body(CHAT, "bubble", &f, 0, "UTC", ME_OID, TENANT);
    for b in [&mut sent_body, &mut expected] {
        let o = b.as_object_mut().unwrap();
        assert!(
            o.remove("cvid")
                .is_some_and(|c| c.as_str().unwrap().len() == 36)
        );
        assert!(o.remove("logicalId").is_some());
    }
    assert_eq!(sent_body, expected);

    assert_eq!((found.total, found.more), (7, true));
    assert_eq!(found.terms, ["bubble"]);
    assert_eq!(found.hits.len(), 3);
    // Read whole from the chat service.
    assert_eq!(found.hits[0].text, "the whole bubble message");
    assert!(found.hits[0].subject.is_empty());
    // A post: its subject, then subject and text.
    assert_eq!(found.hits[1].subject, "Weekly bubble");
    assert_eq!(found.hits[1].text, "Weekly bubble body text");
    // A message that can't be read keeps the service's summary.
    assert_eq!(found.hits[2].text, "gone bubble");
    let reads = server.requests_to(MSGS);
    assert_eq!(reads.len(), 3);
    assert!(
        reads
            .iter()
            .all(|r| r.header("authentication") == Some("skypetoken=test-skype"))
    );
}

#[tokio::test]
async fn a_files_search_reads_no_messages_and_an_unknown_user_sends_no_anchor() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        SEARCH_URL,
        200,
        json!({"EntitySets": [{"ResultSets": [{"Total": 1, "Results": [
            {"Type": "File", "HitHighlightedSummary": "plan", "Source": {"FileName": "Plan.docx", "UniqueId": "u1", "FileType": "docx", "Path": "https://x/Plan.docx"}}
        ]}]}], "SearchTerms": ["plan"]}),
    );
    let f = Filters {
        files: true,
        ..Default::default()
    };
    let found = search(&client, CHAT, "plan", &f, 25, "UTC", "", "")
        .await
        .unwrap();
    assert_eq!(found.hits.len(), 1);
    assert_eq!(found.hits[0].file_name, "Plan.docx");
    // (The reply's own terms when the entity set has none.)
    assert_eq!(found.terms, ["plan"]);
    let sent = server.requests_to(SEARCH_URL);
    assert_eq!(sent[0].header("x-anchormailbox"), None);
    assert_eq!(sent[0].header("x-routingparameter-sessionkey"), None);
    assert!(server.requests_to(MSGS).is_empty());
}

#[tokio::test]
async fn refused_and_garbled_answers_are_errors() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let long = "x".repeat(500);
    server.on("POST", SEARCH_URL, move |_| Reply::text(503, &long));
    let err = search_raw(&json!({}), "").await.unwrap_err().to_string();
    assert!(err.starts_with("Search failed (503"), "{err}");
    // The service's text, cut to 300 characters.
    assert!(err.ends_with(&"x".repeat(300)), "{err}");
    assert!(!err.contains(&"x".repeat(301)), "{err}");

    server.on("POST", SEARCH_URL, |_| Reply::text(200, "not json"));
    let err = format!("{:#}", search_raw(&json!({}), "").await.unwrap_err());
    assert!(err.starts_with("Search reply"), "{err}");
}

#[tokio::test]
async fn post_query_goes_to_the_address_asked_with_the_callers_flights() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let v2 = "https://substrate.office.com/search/api/v2/query";
    server.json("POST", v2, 200, json!({"ok": 1}));
    let got = post_query(v2, &json!({"q": 1}), "OID:a@b", POWERBAR_FLIGHTS)
        .await
        .unwrap();
    assert_eq!(got["ok"], 1);
    let sent = server.requests_to(v2);
    assert_eq!(sent[0].header("x-client-flights"), Some(POWERBAR_FLIGHTS));
    assert_eq!(sent[0].header("x-anchormailbox"), Some("OID:a@b"));
    assert_eq!(sent[0].json()["q"], 1);
}
