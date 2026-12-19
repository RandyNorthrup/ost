// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The immersive collections' requests, against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

const WORLDS: &str = "https://eur.worlds.mesh.cloud.microsoft/v3.0/collections";
const COLLECTION: &str = "0b7c1d1e-1111-4a4a-9b9b-000000000001";
const ALICE: &str = "0b7c1d1e-2222-4a4a-9b9b-000000000002";
const BOB: &str = "0b7c1d1e-3333-4a4a-9b9b-000000000003";

#[tokio::test]
async fn lists_your_immersive_groups_with_eventual_consistency() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/memberOf",
        200,
        json!({"value": [
            {"id": "g1", "displayName": "Atrium", "description": "Lobby",
             "assignedLabels": [{"labelId": "lbl-1"}]},
            {"id": "g2", "displayName": "Bay", "assignedLabels": [{"id": "lbl-2"}]},
        ]}),
    );
    let got = list(&client).await.unwrap();
    assert_eq!(
        got,
        json!([
            {"id": "g1", "displayName": "Atrium", "description": "Lobby", "sensitivityLabelId": "lbl-1"},
            {"id": "g2", "displayName": "Bay", "description": null, "sensitivityLabelId": "lbl-2"},
        ])
    );
    let sent = server.requests_to("https://graph.microsoft.com/v1.0/me/memberOf");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("consistencylevel"), Some("eventual"));
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
    assert_eq!(
        sent[0].query("$filter").as_deref(),
        Some("resourceBehaviorOptions/any(i:i eq 'teams.immersive')")
    );
    assert_eq!(sent[0].query("$orderBy").as_deref(), Some("displayName"));
    assert_eq!(sent[0].query("$count").as_deref(), Some("true"));
}

#[tokio::test]
async fn a_refused_list_is_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/memberOf",
        403,
        json!({"error": {"code": "Forbidden"}}),
    );
    assert!(list(&client).await.is_err());
}

#[tokio::test]
async fn creates_a_collection_on_the_worlds_service() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        WORLDS,
        201,
        json!({"collection": {"id": COLLECTION, "displayName": "Hall"}}),
    );
    let got = create("  Hall ", " Our hall ").await.unwrap();
    assert_eq!(got["collection"]["id"], COLLECTION);
    let sent = server.requests_to(WORLDS);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, "POST");
    assert_eq!(sent[0].path(), "/v3.0/collections");
    assert_eq!(
        sent[0].json(),
        json!({"DisplayName": "Hall", "Description": "Our hall"})
    );
    assert!(
        sent[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    // W3C trace context: version, 32-hex trace id, 16-hex span id, flags.
    let trace = sent[0].header("traceparent").unwrap();
    let parts: Vec<&str> = trace.split('-').collect();
    assert_eq!(parts.len(), 4, "{trace}");
    assert_eq!(parts[0], "00");
    assert_eq!(parts[1].len(), 32);
    assert_eq!(parts[2].len(), 16);
    assert_eq!(parts[3], "01");
    assert!(
        parts[1..3]
            .iter()
            .all(|p| p.bytes().all(|b| b.is_ascii_hexdigit()))
    );
}

#[tokio::test]
async fn a_collection_needs_a_name_before_anything_is_sent() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    assert!(create("   ", "description").await.is_err());
    assert!(server.requests_to(WORLDS).is_empty());
}

#[tokio::test]
async fn reads_renames_and_deletes_a_collection_by_its_id() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let one = format!("{WORLDS}/{COLLECTION}");
    server.json(
        "GET",
        &one,
        200,
        json!({"collection": {"displayName": "Hall"}, "privileges": ["Edit"], "status": "Active"}),
    );
    server.json(
        "PATCH",
        &one,
        200,
        json!({"collection": {"displayName": "Hall 2"}}),
    );
    // The service answers a delete with no body: that's fine.
    server.on("DELETE", &one, |_| Reply::status(204));

    let got = get(COLLECTION).await.unwrap();
    assert_eq!(got["status"], "Active");
    assert_eq!(got["privileges"], json!(["Edit"]));
    let renamed = update(COLLECTION, "Hall 2", "").await.unwrap();
    assert_eq!(renamed["collection"]["displayName"], "Hall 2");
    delete(COLLECTION).await.unwrap();

    let sent = server.requests_to(&one);
    let methods: Vec<&str> = sent.iter().map(|r| r.method.as_str()).collect();
    assert_eq!(methods, ["GET", "PATCH", "DELETE"]);
    assert!(sent[0].body.is_empty());
    assert_eq!(sent[1].json(), json!({"DisplayName": "Hall 2"}));
    assert!(sent[2].body.is_empty());
}

#[tokio::test]
async fn ids_that_are_not_uuids_never_reach_the_service() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let bad = "../../admin";
    assert!(get(bad).await.is_err());
    assert!(update(bad, "x", "").await.is_err());
    assert!(delete(bad).await.is_err());
    assert!(people(&client, bad).await.is_err());
    assert!(add_people(bad, &[], &[ALICE.into()]).await.is_err());
    assert!(change_person(bad, ALICE, "owner").await.is_err());
    assert!(change_person(COLLECTION, bad, "owner").await.is_err());
    assert!(add_people(COLLECTION, &[bad.into()], &[]).await.is_err());
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn service_errors_are_reported_with_the_status() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &format!("{WORLDS}/{COLLECTION}"),
        404,
        json!({"error": "NotFound"}),
    );
    let err = get(COLLECTION).await.unwrap_err();
    assert!(format!("{err:#}").contains("404"), "{err:#}");
    server.on("DELETE", WORLDS, |_| Reply::text(500, "boom"));
    assert!(delete(COLLECTION).await.is_err());
}

#[tokio::test]
async fn people_splits_owners_from_the_other_members() {
    let server = MockServer::start();
    let client = server.sign_in();
    let groups = format!("https://graph.microsoft.com/v1.0/groups/{COLLECTION}");
    server.json(
        "GET",
        &format!("{groups}/owners"),
        200,
        json!({"value": [{"id": ALICE, "displayName": "Alice", "jobTitle": "Lead",
                          "userPrincipalName": "alice@example.test"}]}),
    );
    server.json(
        "GET",
        &format!("{groups}/members"),
        200,
        json!({"value": [
            {"id": ALICE, "displayName": "Alice", "userPrincipalName": "alice@example.test"},
            {"id": BOB, "displayName": "Bob"},
        ]}),
    );
    let got = people(&client, COLLECTION).await.unwrap();
    assert_eq!(
        got,
        json!({
            "owners": [{"id": ALICE, "displayName": "Alice", "jobTitle": "Lead",
                        "userPrincipalName": "alice@example.test"}],
            "members": [{"id": BOB, "displayName": "Bob", "jobTitle": null,
                         "userPrincipalName": null}],
        })
    );
}

#[tokio::test]
async fn people_fails_when_graph_refuses_the_owners() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("https://graph.microsoft.com/v1.0/groups/{COLLECTION}/owners"),
        500,
        json!({}),
    );
    assert!(people(&client, COLLECTION).await.is_err());
}

#[tokio::test]
async fn adding_people_makes_owners_first_then_everyone_members_once() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    server.json("POST", WORLDS, 200, json!({}));
    add_people(
        COLLECTION,
        &[BOB.into()],
        &[ALICE.into(), BOB.into(), ALICE.into()],
    )
    .await
    .unwrap();
    let sent = server.requests_to(WORLDS);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[0].path(),
        format!("/v3.0/collections/{COLLECTION}/owners")
    );
    assert_eq!(sent[0].json(), json!({"userId": BOB}));
    assert_eq!(
        sent[1].path(),
        format!("/v3.0/collections/{COLLECTION}/members")
    );
    assert_eq!(sent[1].json(), json!({"userIds": [ALICE, BOB]}));
}

#[tokio::test]
async fn adding_nobody_sends_nothing() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    add_people(COLLECTION, &[], &[]).await.unwrap();
    assert!(server.requests_to(WORLDS).is_empty());
}

#[tokio::test]
async fn role_changes_go_to_their_own_paths() {
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    server.json("POST", WORLDS, 200, json!({}));
    for what in ["owner", "member", "remove"] {
        change_person(COLLECTION, ALICE, what).await.unwrap();
    }
    assert!(change_person(COLLECTION, ALICE, "promote").await.is_err());
    let paths: Vec<String> = server
        .requests_to(WORLDS)
        .iter()
        .map(|r| r.path())
        .collect();
    let base = format!("/v3.0/collections/{COLLECTION}");
    assert_eq!(
        paths,
        [
            format!("{base}/owners"),
            format!("{base}/owners/remove"),
            format!("{base}/members/remove"),
        ]
    );
    assert!(
        server
            .requests_to(WORLDS)
            .iter()
            .all(|r| r.json() == json!({"userId": ALICE}))
    );
}

#[test]
fn management_reads_a_boolean_policy_too() {
    assert!(management_enabled(Some(&json!(true)), Some(&json!(true))));
    assert!(!management_enabled(Some(&json!(true)), Some(&json!(false))));
    assert!(!management_enabled(Some(&json!(true)), None));
    assert!(management_enabled(
        Some(&json!(true)),
        Some(&json!("enabled"))
    ));
}
