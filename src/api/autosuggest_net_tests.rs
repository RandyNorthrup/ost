// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The search box's suggestion requests, against the local test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};

/// Azure AD mints the suggestions token from the stored sign-in.
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "minted", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn me() -> Me {
    Me {
        oid: ME_OID.into(),
        mri: format!("8:orgid:{ME_OID}"),
        mail: "me@x.com".into(),
        name: "Me".into(),
    }
}

#[tokio::test]
async fn nothing_typed_is_the_zero_query_get_and_typing_posts_teams_body() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json("GET", URL, 200, json!({"Groups": [], "zero": true}));
    server.json("POST", URL, 200, json!({"Groups": [], "typed": true}));

    let zero = fetch("  ", &me(), TENANT).await.unwrap();
    assert_eq!(zero["zero"], true);
    let typed = fetch("ost", &me(), TENANT).await.unwrap();
    assert_eq!(typed["typed"], true);

    let sent = server.requests_to(URL);
    assert_eq!(sent.len(), 2);
    let (get, post) = (&sent[0], &sent[1]);
    assert_eq!(get.method, "GET");
    assert_eq!(get.query("scenario").as_deref(), Some("powerbar"));
    assert_eq!(get.query("query").as_deref(), Some(""));
    assert!(get.query("cvid").is_some_and(|c| c.len() == 36));
    assert!(get.query("logicalId").is_some_and(|c| c.len() == 36));
    assert!(get.body.is_empty());

    assert_eq!(post.method, "POST");
    assert_eq!(post.query("setflight").as_deref(), Some(SET_FLIGHT));
    let body = post.json();
    let expected = typed_body(
        "ost",
        body["Cvid"].as_str().unwrap(),
        body["LogicalId"].as_str().unwrap(),
    );
    assert_eq!(body, expected);

    for r in &sent {
        assert!(r.header("authorization").unwrap().starts_with("Bearer "));
        assert_eq!(
            r.header("user-agent"),
            Some(crate::api::client::TEAMS_WEB_UA)
        );
        assert_eq!(r.header("referer"), Some("https://teams.microsoft.com/"));
        assert_eq!(r.header("x-client-flights"), Some(FLIGHTS));
        assert_eq!(r.header("x-client-version"), Some("T2.1"));
        assert_eq!(r.header("x-cafelatencyheaderenabled"), Some("1"));
        assert!(r.header("x-client-localtime").is_some());
        let id = r.header("client-request-id").unwrap();
        assert_eq!(r.header("clientrequestid"), Some(id));
        assert_eq!(r.header("x-ms-request-id"), Some(id));
        assert_eq!(r.header("content-type"), Some("application/json"));
        let anchor = format!("Oid:{ME_OID}@{TENANT}");
        assert_eq!(r.header("x-anchormailbox"), Some(anchor.as_str()));
    }
}

#[tokio::test]
async fn refusals_and_garbled_replies_are_errors_and_no_tenant_means_no_anchor() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let long = "e".repeat(400);
    server.on("POST", URL, move |_| Reply::text(429, &long));
    let err = fetch("ost", &me(), "").await.unwrap_err().to_string();
    assert!(err.starts_with("Suggestions failed (429"), "{err}");
    assert!(err.ends_with(&"e".repeat(300)) && !err.contains(&"e".repeat(301)));
    assert_eq!(server.requests_to(URL)[0].header("x-anchormailbox"), None);

    server.on("POST", URL, |_| Reply::text(200, "<html>"));
    let err = format!("{:#}", fetch("ost", &me(), TENANT).await.unwrap_err());
    assert!(err.starts_with("Suggestions reply"), "{err}");

    // Nobody signed in to anchor to.
    server.json("POST", URL, 200, json!({}));
    fetch("ost", &Me::default(), TENANT).await.unwrap();
    let last = server.requests_to(URL).pop().unwrap();
    assert_eq!(last.header("x-anchormailbox"), None);
}

#[tokio::test]
async fn app_places_kql_and_affinity_go_where_teams_sends_them() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        URL,
        200,
        json!({"Groups": [{"Type": "Chat", "Suggestions": []}]}),
    );
    let reply = app_places_fetch("plan", &me(), TENANT).await.unwrap();
    assert!(reply["Groups"].is_array());
    let sent = server.requests_to(URL);
    assert_eq!(sent[0].query("setflight").as_deref(), Some(SET_FLIGHT));
    assert_eq!(sent[0].json(), app_places_body("plan"));

    let spec = json!({"goto": true, "words": "ost"});
    fetch_kql(&spec, &me(), TENANT).await.unwrap();
    let sent = server.requests_to(URL);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].query("scenario").as_deref(), Some("powerbar.goto"));
    let body = sent[1].json();
    let (url, expected) = kql_request(
        &spec,
        TENANT,
        body["Cvid"].as_str().unwrap(),
        body["LogicalId"].as_str().unwrap(),
    );
    assert_eq!(sent[1].url, url);
    assert_eq!(body, expected);

    let kb = "https://substrate.office.com/userknowledgebase/v1.0/";
    server.json("GET", kb, 200, json!({"value": [{"UCMean": 0.5}]}));
    let got = fetch_affinity("me+x@x.com", &me(), TENANT).await.unwrap();
    assert_eq!(got["value"][0]["UCMean"], 0.5);
    let sent = server.requests_to(kb);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "GET");
    assert_eq!(
        sent[0].path(),
        "/userknowledgebase/v1.0/me%2Bx%40x.com/teams/affinityscore"
    );
}

#[tokio::test]
async fn the_message_backfill_asks_the_search_service_with_the_powerbars_flights() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let search = "https://substrate.office.com/searchservice/api/v2/query";
    server.json("POST", search, 200, json!({"EntitySets": []}));
    let spec = json!({"words": "budget"});
    let got = fetch_backfill(&spec, ME_OID, TENANT, "UTC").await.unwrap();
    assert_eq!(got["EntitySets"], json!([]));
    fetch_backfill(&spec, "", TENANT, "UTC").await.unwrap();
    let sent = server.requests_to(search);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[0].header("x-client-flights"),
        Some(crate::api::find::POWERBAR_FLIGHTS)
    );
    let anchor = format!("OID:{ME_OID}@{TENANT}");
    assert_eq!(sent[0].header("x-anchormailbox"), Some(anchor.as_str()));
    assert_eq!(sent[1].header("x-anchormailbox"), None);
    let body = sent[0].json();
    let cvid = body["cvid"].as_str().unwrap().to_string();
    let logical = body["logicalId"].as_str().unwrap().to_string();
    assert_eq!(
        body,
        backfill_body(&spec, ME_OID, TENANT, "UTC", &cvid, &logical)
    );
}
