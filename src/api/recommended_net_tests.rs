// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! For you's requests against the local test server (test_support).

use serde_json::json;

use super::*;
use crate::identity::AccountIdentity;
use crate::test_support::{ME_OID, MockServer, TENANT, signed_in_config};

/// A signed-in account of its own (the personal site is kept per account
/// for the session).
fn sign_in(server: &MockServer, upn: &str) -> TeamsClient {
    let mut cfg = signed_in_config();
    cfg.set_identity(AccountIdentity::work(
        ME_OID,
        Some(TENANT.into()),
        Some("Test User".into()),
        Some(upn.into()),
    ));
    server.mint_tokens();
    server.sign_in_with(cfg)
}

const SITE: &str = "https://contoso-my.sharepoint.com/personal/foryou_example_test";

#[tokio::test]
async fn for_you_asks_your_onedrive_for_its_recommendations() {
    let server = MockServer::start();
    let client = sign_in(&server, "foryou@example.test");
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/drive",
        200,
        json!({"webUrl": format!("{SITE}/Documents")}),
    );
    let reply = json!({"EntitySets": [{"ResultSets": [{"Results": [
        {"Source": {"Title": "Plan", "FileExtension": "DOCX", "WebUrl": "https://w/plan?a=1",
            "LastShared": {"SharedBy": {"EmailAddresses": [{"Address": "other@example.test"}]}}},
         "SubstrateSearchExtendedProperties": {"ReasonMarker": json!({"Badge": {
            "MessageFormat": "{0} and {1} shared this", "Type": 9,
            "Users": [{"DisplayName": "A", "Upn": "a@x"}, {"DisplayName": "B"}],
            "NavigationInfo": {"Id": "n1"}}}).to_string()}},
        {"Source": {"Title": "Recap", "FileExtension": "mp4", "ProgId": "Media.Meeting", "Url": "https://f/r.mp4"},
         "SubstrateSearchExtendedProperties": {"ReasonMarker": json!({"Badge": {"Type": 23, "NavigationInfo": {"Id": "n2"}}}).to_string()}}
    ]}]}]});
    server.json(
        "GET",
        &format!("{SITE}/_api/sp.RecentFileCollection.GetRecommendations"),
        200,
        json!({"d": {"GetRecommendations": reply.to_string()}}),
    );
    let cards = load(&client).await.unwrap();
    assert_eq!(cards.len(), 2);
    let c = &cards[0];
    assert_eq!(
        (
            c.reason.as_str(),
            c.actor.as_str(),
            c.rest.as_str(),
            c.actor_upn.as_str()
        ),
        ("A and B shared this", "A", "and {1} shared this", "a@x")
    );
    assert_eq!(
        (c.kind.as_str(), c.icon.as_str(), c.button.as_str()),
        ("docx", "share", "open")
    );
    assert_eq!(c.nav_url, "https://w/plan?a=1&nav=n1");
    assert!(c.summarize && !c.recap);
    // A meeting's recording: Recap, opened from its file (no web address).
    let r = &cards[1];
    assert_eq!(
        (r.icon.as_str(), r.button.as_str(), r.url.as_str()),
        ("calendar", "open", "https://f/r.mp4")
    );
    assert!(r.recap && !r.summarize && r.nav_url.is_empty());

    let drive = server.requests_to("https://graph.microsoft.com/v1.0/me/drive");
    assert_eq!(drive[0].query("$select").as_deref(), Some("webUrl"));
    assert_eq!(drive[0].header("authorization"), Some("Bearer test-graph"));
    let rec = server.requests_to(SITE);
    assert_eq!(rec.len(), 1);
    assert_eq!(
        rec[0].header("accept"),
        Some("application/json;odata=verbose")
    );
    assert!(
        rec[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );

    // The personal site is kept: a refusal now is OneDrive's.
    server.json(
        "GET",
        &format!("{SITE}/_api/sp.RecentFileCollection.GetRecommendations"),
        403,
        json!({"error": "denied"}),
    );
    let err = load(&client).await.unwrap_err();
    assert_eq!(err.to_string(), "For you");
    assert!(format!("{err:#}").contains("403"));
    assert_eq!(server.requests_to("https://graph.microsoft.com/").len(), 1);
}

#[tokio::test]
async fn without_a_onedrive_there_is_nothing_for_you() {
    let server = MockServer::start();
    let client = sign_in(&server, "nodrive@example.test");
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/drive",
        200,
        json!({"webUrl": "https://contoso.sharepoint.com/sites/x/Documents"}),
    );
    let err = load(&client).await.unwrap_err();
    assert_eq!(err.to_string(), "Your OneDrive's address is unknown");
}

#[test]
fn badges_choose_icons_and_buttons() {
    assert_eq!(
        [2, 16, 7, 13, 10, 26, 22, 30, 99].map(icon),
        [
            "view",
            "edit",
            "comment",
            "reply",
            "attach",
            "accounts",
            "trending12",
            "groupedlist",
            "OfficeCatchUp"
        ]
    );
    assert_eq!(
        [6, 31, 40, 1].map(nav_button),
        ["comment", "task", "recording", "open"]
    );
    assert!(cards(&json!({}), "").is_empty());
}
