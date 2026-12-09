// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Discover's requests against the local test server (test_support).

use serde_json::json;

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};

const BASE: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/discover";

fn page_reply(token: &str) -> serde_json::Value {
    json!({
        "continuationToken": token,
        "instrumentationDetails": {"traceId": "t1", "logicalId": "l1"},
        "feedResults": [
            {"feedType": "TeamsChannelMessage", "feedbackId": "fb", "feedId": "f1",
             "inclusionReasons": [{"reasonCode": "channelYouEngageWith"}],
             "channelMessageInfo": {"channel": {"channelId": "19:c@thread.tacv2", "displayName": "General",
                 "team": {"displayName": "Team", "groupId": "g", "teamId": "19:t@thread.tacv2"}},
                 "post": {"postId": "171"}, "author": {"id": "8:orgid:a", "displayName": "A"}, "createdDateTime": "2026-12-01T00:00:00Z"}},
            {"feedType": "TeamsChannelMessage", "channelMessageInfo": {"channel": {"channelId": "x"}}},
            {"feedType": "Other"}
        ]
    })
}

fn sign_in(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.sign_in()
}

#[tokio::test]
async fn the_feed_asks_csa_for_a_page_and_scrolls_with_its_token() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json("GET", BASE, 200, page_reply("next one"));
    let first = feed(&client, "").await.unwrap();
    assert_eq!(first.items.len(), 1);
    let item = &first.items[0];
    assert_eq!(
        (
            item.reason.as_str(),
            item.post_id.as_str(),
            item.team_thread.as_str()
        ),
        ("CHANNEL_YOU_ENGAGE_WITH", "171", "19:t@thread.tacv2")
    );
    assert_eq!(
        (
            first.continuation.as_str(),
            first.trace_id.as_str(),
            first.logical_id.as_str()
        ),
        ("next one", "t1", "l1")
    );
    feed(&client, "next one").await.unwrap();
    server.json("GET", BASE, 200, page_reply("null"));
    let polled = feed_poll(&client).await.unwrap();
    assert_eq!(polled.continuation, "");

    let sent = server.requests_to(BASE);
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("10"));
    assert_eq!(sent[0].query("continuationToken").as_deref(), Some(""));
    assert_eq!(
        sent[0].header("x-ms-client-scenario"),
        Some("TeamsFeed_Switch")
    );
    assert_eq!(
        sent[1].query("continuationToken").as_deref(),
        Some("next one")
    );
    assert_eq!(
        sent[1].header("x-ms-client-scenario"),
        Some("TeamsFeed_Scroll")
    );
    assert_eq!(sent[2].query("pageSize").as_deref(), Some("7"));
    assert_eq!(sent[2].query("continuationToken").as_deref(), Some("null"));
    assert_eq!(
        sent[2].header("x-ms-client-scenario"),
        Some("TeamsFeed_Reload")
    );
    for r in &sent {
        assert_eq!(r.header("x-ms-application"), Some("TeamsActivity_Web"));
        assert_eq!(r.header("x-ms-client-type"), Some("Web"));
        assert_eq!(r.header("accept"), Some("application/json"));
        assert!(
            r.header("x-ms-application-ring")
                .is_some_and(|v| !v.is_empty())
        );
        assert!(uuid::Uuid::parse_str(r.header("x-ms-request-id").unwrap()).is_ok());
        assert!(
            r.header("authorization")
                .is_some_and(|a| a.starts_with("Bearer "))
        );
    }

    server.on("GET", BASE, |_| {
        Reply::status(429).header("retry-after", "0")
    });
    assert_eq!(
        feed(&client, "").await.unwrap_err().to_string(),
        "Discover feed"
    );
}

#[tokio::test]
async fn the_region_comes_from_the_chat_service() {
    let server = MockServer::start();
    server.mint_tokens();
    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({"chatService": "https://emea.ng.msg.teams.microsoft.com"}));
    let client = server.sign_in_with(cfg);
    let emea = "https://teams.microsoft.com/api/csa/emea/api/v1/teams/users/me/discover";
    server.json("GET", emea, 200, json!({}));
    let page = feed_poll(&client).await.unwrap();
    assert!(page.items.is_empty() && page.continuation.is_empty());
    assert_eq!(server.requests_to(emea).len(), 1);
}

#[tokio::test]
async fn feedback_and_preferences_go_to_their_own_paths() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json("POST", &format!("{BASE}/feedback"), 200, json!({}));
    server.json(
        "GET",
        &format!("{BASE}/preferences"),
        200,
        json!({"userPreferences": [
            {"entityKind": "author", "id": "8:orgid:a", "author": {"displayName": "A"}},
            {"entityKind": "CHANNEL", "id": "uri://channel/g/c"},
            {"entityKind": "POST"}
        ]}),
    );
    server.json("POST", &format!("{BASE}/preferences"), 200, json!({}));
    server.json("DELETE", &format!("{BASE}/preferences"), 200, json!({}));

    let page = page_from(&page_reply("x"));
    let body = feedback_body(&page.items[0], &page, false, 3, "2026-12-03T00:00:00Z");
    feedback(&client, &body).await.unwrap();
    let sent = server.requests_to(&format!("{BASE}/feedback"));
    assert_eq!(sent[0].json(), body);
    assert_eq!(sent[0].json()["feedbackType"], "NOT_USEFUL");
    assert_eq!(sent[0].json()["feed"]["feedLocationFromTop"], 3);
    assert_eq!(
        sent[0].header("x-ms-client-scenario"),
        Some("TeamsFeed_Background")
    );

    let ex = excluded(&client).await.unwrap();
    assert_eq!(
        ex,
        [
            Excluded {
                kind: "AUTHOR".into(),
                id: "8:orgid:a".into(),
                name: "A".into()
            },
            Excluded {
                kind: "CHANNEL".into(),
                id: "uri://channel/g/c".into(),
                name: String::new()
            },
        ]
    );

    let pref = preference_body("AUTHOR", "8:orgid:a", "A", "");
    set_excluded(&client, &pref, true).await.unwrap();
    let chan = preference_body("CHANNEL", &channel_uri("g", "c"), "", "");
    set_excluded(&client, &chan, false).await.unwrap();
    let prefs = server.requests_to(&format!("{BASE}/preferences"));
    let methods: Vec<&str> = prefs.iter().map(|r| r.method.as_str()).collect();
    assert_eq!(methods, ["GET", "POST", "DELETE"]);
    assert_eq!(prefs[1].json()["author"]["displayName"], "A");
    assert_eq!(
        prefs[2].json(),
        json!({"entityKind": "CHANNEL", "id": "uri://channel/g/c"})
    );
    assert_eq!(
        preference_body("POST", "p", "", "fb"),
        json!({"entityKind": "POST", "id": "p", "feedbackId": "fb"})
    );

    server.json("POST", &format!("{BASE}/feedback"), 500, json!({}));
    server.json("GET", &format!("{BASE}/preferences"), 403, json!({}));
    server.json("DELETE", &format!("{BASE}/preferences"), 404, json!({}));
    assert_eq!(
        feedback(&client, &body).await.unwrap_err().to_string(),
        "Discover feedback"
    );
    assert_eq!(
        excluded(&client).await.unwrap_err().to_string(),
        "Discover preferences"
    );
    assert_eq!(
        set_excluded(&client, &chan, false)
            .await
            .unwrap_err()
            .to_string(),
        "Discover preferences"
    );
}

#[test]
fn unknown_reasons_and_useful_feedback() {
    assert_eq!(reason_of("Something new"), "UNKNOWN");
    assert_eq!(reason_of("post-popularity"), "POST_POPULARITY");
    let page = DiscoverPage::default();
    let b = feedback_body(&DiscoverItem::default(), &page, true, 0, "now");
    assert_eq!(b["feedbackType"], "USEFUL");
    assert_eq!(b["instrumentationDetails"][0]["traceId"], "");
}
