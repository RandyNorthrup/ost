// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The org app catalog's request against the local test server
//! (test_support).

use serde_json::json;

use super::*;
use crate::test_support::MockServer;

const APPS: &str = "https://graph.microsoft.com/beta/appCatalogs/teamsApps";

#[tokio::test]
async fn the_catalog_is_read_by_name_with_safe_icons() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        APPS,
        200,
        json!({"value": [
            {"id": "c2", "displayName": "zeta", "distributionMethod": "store",
             "appDefinitions": [{"shortDescription": "Short.", "description": "Long",
                "colorIcon": {"webUrl": "https://res.cdn.office.net/z.png"}}]},
            {"id": "c1", "externalId": "manifest-1", "displayName": "Alpha", "distributionMethod": "organization",
             "appDefinitions": [{"description": "# Title\n**Does** things. And more.",
                "colorIcon": {"webUrl": "https://evil.example/a.png"}}]},
            {"id": "", "displayName": "No id"},
            {"id": "c3"}
        ]}),
    );
    let got = apps(&client).await.unwrap();
    assert_eq!(
        got,
        [
            App {
                id: "c1".into(),
                teams_id: "manifest-1".into(),
                name: "Alpha".into(),
                short: "Does things.".into(),
                description: "# Title\n**Does** things. And more.".into(),
                distribution: "organization".into(),
                icon: String::new(),
            },
            App {
                id: "c2".into(),
                teams_id: "c2".into(),
                name: "zeta".into(),
                short: "Short.".into(),
                description: "Long".into(),
                distribution: "store".into(),
                icon: "https://res.cdn.office.net/z.png".into(),
            },
        ]
    );
    let sent = server.requests_to(APPS);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
    assert_eq!(
        sent[0].query("$expand").as_deref(),
        Some(
            "appDefinitions($select=displayName,shortDescription,description;$expand=colorIcon($select=webUrl))"
        )
    );
}

#[tokio::test]
async fn an_empty_or_refused_catalog() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", APPS, 200, json!({}));
    assert!(apps(&client).await.unwrap().is_empty());
    server.json("GET", APPS, 403, json!({"error": {"code": "Forbidden"}}));
    assert!(apps(&client).await.is_err());
}
