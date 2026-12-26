// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Manage your apps against the local test server: the list from its
//! sources, Remove and Submit an app.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn sign_in(server: &MockServer) -> TeamsClient {
    server.mint_tokens();
    server.sign_in()
}

fn bearer(req: &crate::test_support::Request) -> bool {
    req.header("authorization")
        .is_some_and(|h| h.starts_with("Bearer ") && h.len() > 7)
}

const TEAM_A: &str = "11111111-aaaa-4000-8000-000000000001";
const TEAM_B: &str = "11111111-aaaa-4000-8000-000000000002";

/// Your apps, the shared ones, your teams and their apps.
fn your_apps(server: &MockServer) {
    server.on(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        |req| {
            let body = req.json();
            if body == json!([]) {
                Reply::json(
                    200,
                    json!({"value": {
                        "userEntitlements": {"a": [
                            {"id": "mine-1", "state": "Installed"},
                            {"id": "org-1", "state": "AdminPreInstalled"},
                            {"id": "built-1", "state": "InstalledAndFavorited"},
                            {"id": "perm-1", "state": "InstalledAndPermanent"},
                            {"id": "nodef", "state": "Installed"},
                            {"state": "Installed"},
                        ]},
                        "definitions": {
                            "mine-1": {"id": "mine-1", "name": "Mango", "developerName": "Contoso",
                                "largeImageUrl": "https://res.cdn.office.net/m.png"},
                            "org-1": {"id": "org-1", "name": "Orchard", "largeImageUrl": "file:///o.png"},
                            "built-1": {"id": "built-1", "name": "Builder", "tenantId": "t", "externalId": "x"},
                            "perm-1": {"id": "perm-1", "name": "Permanent"},
                        },
                    }}),
                )
            } else if body == json!(["19:general-a@thread.tacv2", "19:general-b@thread.tacv2"]) {
                Reply::json(
                    200,
                    json!({"value": {
                        "teamsEntitlements": {
                            "19:general-a@thread.tacv2": [{"id": "mine-1", "state": "Installed"}, {"id": "team-1", "state": "Installed"}],
                            "19:general-b@thread.tacv2": [{"id": "team-1", "state": "AdminPreInstalled"}, {"id": "gone", "state": "Uninstalled"}],
                        },
                        "definitions": {"team-1": {"id": "team-1", "name": "Teamwork"}},
                    }}),
                )
            } else {
                Reply::text(400, &format!("unexpected body {body}"))
            }
        },
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/entitlements"),
        200,
        json!([
            {"id": "shared-1", "name": "Sharing", "state": "Installed"},
            {"id": "shared-2", "name": "Not yet", "state": "Pending"},
        ]),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/joinedTeams"),
        200,
        json!({"value": [
            {"id": TEAM_A, "displayName": "Alpha team", "internalId": "19:general-a@thread.tacv2"},
            {"id": TEAM_B, "displayName": "Beta team", "internalId": ""},
            {"id": "11111111-aaaa-4000-8000-000000000003", "displayName": "Archived", "isArchived": true},
            {"id": "not-a-group", "displayName": "Odd"},
            {"id": "11111111-aaaa-4000-8000-000000000004", "displayName": "Bad thread", "internalId": "nope"},
        ]}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/teams/{TEAM_B}/primaryChannel"),
        200,
        json!({"id": "19:general-b@thread.tacv2"}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({}),
    );
}

#[tokio::test]
async fn your_apps_come_from_your_entitlements_shared_apps_and_teams() {
    let server = MockServer::start();
    let client = sign_in(&server);
    your_apps(&server);
    let apps = installed(&client, "az").await.unwrap();
    let rows: Vec<(&str, &str, bool, &str)> = apps
        .iter()
        .map(|a| {
            (
                a.id.as_str(),
                a.name.as_str(),
                a.personal,
                a.source.as_str(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("built-1", "Builder", true, "built"),
            ("mine-1", "Mango", true, "you"),
            ("org-1", "Orchard", true, "org"),
            ("shared-1", "Sharing", true, "shared"),
            ("team-1", "Teamwork", false, "team"),
        ]
    );
    let mango = &apps[1];
    assert_eq!(mango.icon, "https://res.cdn.office.net/m.png");
    assert_eq!(mango.developer, "Contoso");
    assert_eq!(
        mango.teams,
        [AppPlace {
            thread: "19:general-a@thread.tacv2".into(),
            name: "Alpha team".into(),
            group_id: TEAM_A.into(),
        }]
    );
    assert_eq!(apps[2].icon, "");
    assert!(apps[3].shared);
    let team_names: Vec<&str> = apps[4].teams.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(team_names, ["Alpha team", "Beta team"]);

    // What was asked: your apps, then your teams' apps by their threads.
    let agg = server.requests_to(&format!("{MT}/beta/users/apps/aggregatedEntitlements"));
    assert_eq!(agg.len(), 2);
    assert_eq!(agg[0].query("appbarview").as_deref(), Some("userpinned"));
    assert!(bearer(&agg[0]));
    let joined = &server.requests_to(&format!("{GRAPH}/me/joinedTeams"))[0];
    assert_eq!(
        joined.query("$select").as_deref(),
        Some("id,displayName,internalId,isArchived")
    );
    assert_eq!(joined.header("authorization"), Some("Bearer test-graph"));
    // Only the team without an internal id was looked up.
    assert_eq!(server.requests_to(&format!("{GRAPH}/teams/")).len(), 1);

    let za = installed(&client, "za").await.unwrap();
    assert_eq!(za[0].name, "Teamwork");
}

#[tokio::test]
async fn recently_used_apps_come_first() {
    let server = MockServer::start();
    let client = sign_in(&server);
    your_apps(&server);
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({"appsMru": [{"appId": "team-1"}, {"appId": "org-1"}]}),
    );
    let apps = installed(&client, "recent").await.unwrap();
    let mru = super::super::tab_add::apps_usage(&client).await;
    let mut ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    // Apps in the usage list lead, in its order.
    let used: Vec<&str> = mru
        .iter()
        .map(String::as_str)
        .filter(|m| ids.contains(m))
        .collect();
    assert_eq!(&ids[..used.len()], used.as_slice());
    ids.sort();
    assert_eq!(ids, ["built-1", "mine-1", "org-1", "shared-1", "team-1"]);
}

#[tokio::test]
async fn failing_side_lists_leave_your_own_apps() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {
            "userEntitlements": {"a": [{"id": "only-1", "state": "Installed"}]},
            "definitions": {"only-1": {"id": "only-1", "name": "Only"}},
        }}),
    );
    // Shared apps fail; no teams; the usage list fails.
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/entitlements"),
        500,
        json!({}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/joinedTeams"),
        200,
        json!({"value": []}),
    );
    let apps = installed(&client, "recent").await.unwrap();
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].name, "Only");
    assert!(apps[0].teams.is_empty());
    // No teams: their apps aren't asked for.
    assert_eq!(
        server
            .requests_to(&format!("{MT}/beta/users/apps/aggregatedEntitlements"))
            .len(),
        1
    );
}

#[tokio::test]
async fn the_list_fails_when_its_main_sources_fail() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        503,
        json!({}),
    );
    let e = installed(&client, "az").await.unwrap_err();
    assert!(format!("{e:#}").contains("Your apps"), "{e:#}");
    // Your teams failing on Graph fails the list too.
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {}}),
    );
    server.json("GET", &format!("{GRAPH}/me/joinedTeams"), 403, json!({}));
    assert!(installed(&client, "az").await.is_err());
    // And the teams' apps failing.
    server.json(
        "GET",
        &format!("{GRAPH}/me/joinedTeams"),
        200,
        json!({"value": [{"id": TEAM_A, "displayName": "A", "internalId": "19:a@thread.tacv2"}]}),
    );
    server.on(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        |req| {
            if req.json() == json!([]) {
                Reply::json(200, json!({"value": {}}))
            } else {
                Reply::status(500)
            }
        },
    );
    let e = installed(&client, "az").await.unwrap_err();
    assert!(format!("{e:#}").contains("Your teams' apps"), "{e:#}");
}

#[tokio::test]
async fn remove_deletes_the_personal_or_team_entitlement() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.on("DELETE", MT, |_| Reply::status(204));
    uninstall(&client, "app 1", "").await.unwrap();
    uninstall(&client, "app-2", "19:team@thread.tacv2")
        .await
        .unwrap();
    let sent = server.requests_to(MT);
    assert_eq!(
        sent[0].url,
        format!("{MT}/beta/users/apps/entitlements/app%201")
    );
    assert_eq!(
        sent[1].url,
        format!("{MT}/beta/teams/19%3Ateam%40thread.tacv2/apps/entitlements/app-2")
    );
    assert!(sent.iter().all(|r| r.method == "DELETE" && bearer(r)));
    // Not an app, or not a team: refused before asking.
    for (app, thread) in [("", ""), ("a/b", ""), ("a?b", ""), ("ok", "8:orgid:x")] {
        assert!(
            uninstall(&client, app, thread).await.is_err(),
            "{app} {thread}"
        );
    }
    assert!(uninstall(&client, &"x".repeat(200), "").await.is_err());
    assert_eq!(server.requests_to(MT).len(), 2);
    server.on("DELETE", MT, |_| Reply::status(403));
    let e = uninstall(&client, "app-3", "").await.unwrap_err();
    assert!(format!("{e:#}").contains("Remove app"));
}

#[tokio::test]
async fn submit_sends_the_package_for_approval() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let dir = std::env::temp_dir().join(format!("ost-submit-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let zip = dir.join("app.ZIP");
    std::fs::write(&zip, b"PK\x03\x04 package").unwrap();
    let url = format!("{MT}/beta/users/tenantapps/definitions/appPackage");
    server.json("POST", &url, 201, json!({"id": "staged-1"}));
    assert_eq!(submit_app(&client, &zip).await.unwrap(), "staged-1");
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].body, b"PK\x03\x04 package");
    assert_eq!(sent[0].header("content-type"), Some("application/zip"));
    assert!(bearer(&sent[0]));
    // An answer without an id (or no JSON): an empty id.
    server.on("POST", &url, |_| Reply::text(200, "accepted"));
    assert_eq!(submit_app(&client, &zip).await.unwrap(), "");
    server.on("POST", &url, |_| Reply::status(400));
    let e = submit_app(&client, &zip).await.unwrap_err();
    assert!(format!("{e:#}").contains("Submit app"));
    // Not a zip, or no file: refused before asking.
    let txt = dir.join("app.txt");
    std::fs::write(&txt, b"x").unwrap();
    let e = submit_app(&client, &txt).await.unwrap_err();
    assert_eq!(e.to_string(), "Choose an app package (.zip)");
    assert!(submit_app(&client, &dir.join("missing.zip")).await.is_err());
    assert_eq!(server.requests_to(&url).len(), 3);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hidden_apps_and_bots_are_left_out() {
    let defs = json!({
        "bot-app": {"id": "bot-app", "name": "Bot app", "bots": [{"botId": "BOT-1"}]},
        "plain": {"id": "plain", "name": "Plain"},
    });
    let personal = vec![
        ("bot-app".to_string(), "Installed".to_string()),
        ("plain".to_string(), "Installed".to_string()),
    ];
    let shared = vec![json!({"id": "s-bot", "name": "Shared bot", "bots": [{"id": "bot-2"}]})];
    let apps = merge(&personal, &defs, &shared, &[], &["28:bot-1".into()]);
    let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["s-bot", "plain"]);
    let apps = merge(
        &personal,
        &defs,
        &shared,
        &[],
        &["28:BOT-2".into(), "PLAIN".into()],
    );
    let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["bot-app"]);
    assert_eq!(
        copy_link("a b"),
        "https://teams.microsoft.com/l/app/a%20b?source=manage-apps-copy-link"
    );
}

#[tokio::test]
async fn installed_sorts_apps_with_updates_first() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {
            "userEntitlements": {"a": [
                {"id": "alpha-1", "state": "Installed", "installedVersion": "2.0"},
                {"id": "zeta-1", "state": "Installed", "installedVersion": "1.0"},
                {"id": "auto-1", "state": "Installed", "installedVersion": "1.0"}
            ]},
            "definitions": {
                "alpha-1": {"id": "alpha-1", "name": "Alpha", "version": "2.0"},
                "zeta-1": {"id": "zeta-1", "name": "Zeta", "version": "2.0"},
                "auto-1": {"id": "auto-1", "name": "Auto", "version": "2.0"}
            },
            "installedDefinitions": {
                "alpha-1_2.0": {"version": "2.0"},
                "zeta-1_1.0": {"version": "1.0"},
                "auto-1_1.0": {"version": "1.0", "appUpgradeInfo": {"canBeContextlessAutoUpgraded": true}}
            }
        }}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/entitlements"),
        200,
        json!([]),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/joinedTeams"),
        200,
        json!({"value": []}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({}),
    );
    let apps = installed(&client, "az").await.unwrap();
    let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["zeta-1", "alpha-1", "auto-1"]);
    assert!(apps[0].update);
    assert_eq!(apps[0].update_version, "2.0");
    assert!(!apps[1].update && apps[1].update_version.is_empty());
    assert!(!apps[2].update && apps[2].update_version.is_empty());
}

#[tokio::test]
async fn available_updates_reads_entitlements_and_fails_cleanly() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/users/apps/aggregatedEntitlements");
    let mut payload = json!({"value": {
        "userEntitlements": {"a": [
            {"id": "App-B", "state": "Installed", "installedVersion": "1.0"},
            {"id": "App-A", "state": "InstalledAndFavorited", "installedVersion": "1.2"},
            {"id": "Gone", "state": "Uninstalled", "installedVersion": "1.0"},
            {"id": "Auto", "state": "Installed", "installedVersion": "1.0"},
            {"id": MULTIMODAL_AI_BOT, "state": "Installed", "installedVersion": "1.0"}
        ]},
        "definitions": {
            "App-B": {"version": "2.0"},
            "App-A": {"version": "1.3"},
            "Gone": {"version": "2.0"},
            "Auto": {"version": "2.0"}
        },
        "installedDefinitions": {
            "app-b_1.0": {},
            "app-a_1.2": {},
            "gone_1.0": {},
            "auto_1.0": {"appUpgradeInfo": {"canBeContextlessAutoUpgraded": true}}
        }
    }});
    payload["value"]["definitions"][MULTIMODAL_AI_BOT] = json!({"version": "2.0"});
    payload["value"]["installedDefinitions"][format!("{MULTIMODAL_AI_BOT}_1.0")] = json!({});
    server.json("POST", &url, 200, payload);
    let got = available_updates(&client).await.unwrap();
    assert_eq!(
        got,
        vec![
            AppUpdate {
                id: "app-a".into(),
                version: "1.3".into(),
            },
            AppUpdate {
                id: "app-b".into(),
                version: "2.0".into(),
            },
        ]
    );

    // Failed read returns Err instead of a fake zero or panic.
    server.json("POST", &url, 503, json!({}));
    let e = available_updates(&client).await.unwrap_err();
    assert!(format!("{e:#}").contains("Your apps"), "{e:#}");
}
