// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The app bar against the local test server (src/test_support.rs): your
//! entitlements from the middle tier, and Pin / Unpin / Move as Teams
//! posts them.

use super::*;
use crate::test_support::{MockServer, Reply};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";

fn entitlements_url() -> String {
    format!("{MT}/beta/users/apps/aggregatedEntitlements")
}

fn pinned_url() -> String {
    format!("{MT}/beta/users/apps/pinned")
}

/// Your apps: A pinned 1, B pinned 2, C not pinned, a hidden one, and a
/// duplicate of A; definitions for each (B a bot, C with a personal tab).
fn serve_apps(server: &MockServer, ids: [&str; 3]) {
    let [a, b, c] = ids;
    server.mint_tokens();
    server.json(
        "POST",
        &entitlements_url(),
        200,
        json!({"value": {
            "userEntitlements": {
                "user": [
                    {"id": a, "state": "Installed", "isAppBarPinned": true, "appBarOrder": 1},
                    {"id": b, "state": "InstalledAndPermanent", "isAppBarPinned": true, "appBarOrder": 2.0},
                    {"id": c, "state": "Installed", "isAppBarPinned": false, "appBarOrder": 7},
                    {"id": "bar-hidden-app-5e", "state": "InstalledAndHidden"},
                    {"state": "Installed"},
                    {"id": a.to_uppercase(), "state": "Installed"},
                ],
            },
            "definitions": {
                a: {"name": "Alpha", "largeImageUrl": "https://res.cdn.office.net/a.png", "smallImageUrl": "ftp://insecure.example.test/a.png"},
                b: {"name": "Beta", "bots": [{"id": "28:beta-bot", "scopes": ["personal"]}]},
                c.to_uppercase(): {"name": "Gamma", "staticTabs": [{"scopes": ["Personal"]}]},
            },
        }}),
    );
    // Gamma was used most recently.
    server.json(
        "GET",
        &format!("{MT}/beta/users/apps/usage"),
        200,
        json!({"appIds": [c]}),
    );
    server.on("POST", &pinned_url(), |_| Reply::status(200));
}

#[tokio::test]
async fn your_apps_are_your_entitlements_with_their_definitions() {
    let server = MockServer::start();
    let client = server.sign_in();
    let ids = ["bar-a-5e01", "bar-b-5e01", "bar-c-5e01"];
    serve_apps(&server, ids);
    let apps = load(&client).await.unwrap();
    let got: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
    // By use first (Gamma), then as listed; hidden ones and repeats left out.
    assert_eq!(got, ["bar-c-5e01", "bar-a-5e01", "bar-b-5e01"]);
    let (c, a, b) = (&apps[0], &apps[1], &apps[2]);
    assert_eq!(a.name, "Alpha");
    assert_eq!(a.order, Some(1));
    assert_eq!(a.icon, "https://res.cdn.office.net/a.png");
    assert_eq!(a.outline, "", "https icons only");
    assert!(a.can_uninstall);
    assert_eq!(b.order, Some(2));
    assert!(b.bot);
    assert_eq!(b.bot_id, "28:beta-bot");
    assert!(!b.can_uninstall, "permanent apps stay");
    // A personal bot that's permanent isn't in View more apps.
    assert!(!b.flyout);
    // Not pinned: no place, whatever the order says. Its definition is
    // found whatever the case of its id.
    assert_eq!(c.order, None);
    assert_eq!(c.name, "Gamma");
    assert!(c.personal_tab && c.flyout);

    let sent = server.requests_to(&entitlements_url());
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].query("appbarview").as_deref(), Some("userpinned"));
    assert_eq!(sent[0].json(), json!([]));
    assert!(
        sent[0]
            .header("authorization")
            .unwrap()
            .starts_with("Bearer ")
    );

    server.on("POST", &entitlements_url(), |_| Reply::text(503, "down"));
    let e = load(&client).await.unwrap_err();
    assert!(format!("{e:#}").contains("Your apps"), "{e:#}");
}

#[tokio::test]
async fn a_personal_account_keeps_the_default_bar() {
    let server = MockServer::start();
    let mut config = crate::test_support::signed_in_config();
    config.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.ca2738c364862c6".into(),
        object_id: "00000000-0000-0000-0ca2-738c364862c6".into(),
        tenant_id: None,
        display_name: Some("Personal".into()),
        upn: None,
    });
    let client = server.sign_in_with(config);
    assert!(load(&client).await.is_err());
    assert!(change(&client, "x", "pin", 0).await.is_err());
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn pin_unpin_and_move_post_teams_changes() {
    let server = MockServer::start();
    let client = server.sign_in();
    let ids = ["bar-a-5e02", "bar-b-5e02", "bar-c-5e02"];
    serve_apps(&server, ids);
    let [a, b, c] = ids;

    // Pin Gamma: last, after Beta's 2.
    let apps = change(&client, c, "pin", 0).await.unwrap();
    assert_eq!(apps.iter().find(|x| x.id == c).unwrap().order, Some(3));
    // Unpin Alpha: Beta moves up.
    change(&client, a, "unpin", 0).await.unwrap();
    // Move Beta to the top.
    let apps = change(&client, b, "move", 1).await.unwrap();
    assert_eq!(apps.iter().find(|x| x.id == b).unwrap().order, Some(1));
    assert_eq!(apps.iter().find(|x| x.id == a).unwrap().order, Some(2));

    let posts: Vec<Value> = server
        .requests_to(&pinned_url())
        .iter()
        .map(|r| r.json())
        .collect();
    assert_eq!(posts.len(), 3);
    assert_eq!(
        posts[0],
        json!({"appBarPinnedApps": [
            {"appId": c, "appBarOrder": 3},
            {"appId": a, "appBarOrder": 1},
            {"appId": b, "appBarOrder": 2},
        ]})
    );
    assert_eq!(
        posts[1],
        json!({"appBarPinnedApps": [{"appId": b, "appBarOrder": 1}]})
    );
    assert_eq!(
        posts[2],
        json!({"appBarPinnedApps": [
            {"appId": b, "appBarOrder": 1},
            {"appId": a, "appBarOrder": 2},
        ]})
    );

    // Refused before anything is posted.
    for (id, op) in [(a, "pin"), (c, "unpin"), (a, "fly"), ("", "pin")] {
        assert!(change(&client, id, op, 0).await.is_err(), "{id} {op}");
    }
    let long = "x".repeat(200);
    assert!(change(&client, &long, "pin", 0).await.is_err());
    assert_eq!(server.requests_to(&pinned_url()).len(), 3);

    // The service refusing it fails the change.
    server.on("POST", &pinned_url(), |_| Reply::text(400, "bad"));
    let e = change(&client, c, "pin", 0).await.unwrap_err();
    assert!(format!("{e:#}").contains("Pin app"), "{e:#}");
}
