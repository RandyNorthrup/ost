// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The update check through the local test server (GitHub's API).

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const LATEST: &str = "https://api.github.com/repos/RandyNorthrup/ost/releases/latest";
const LIST: &str = "https://api.github.com/repos/RandyNorthrup/ost/releases?per_page=10";

#[tokio::test]
async fn the_latest_release_is_read_from_github() {
    let server = MockServer::start();
    let http = crate::auth::token_hosts::plain_client();
    server.json(
        "GET",
        LATEST,
        200,
        json!({ "tag_name": "v1.2.3", "html_url": "https://github.com/RandyNorthrup/ost/releases/tag/v1.2.3" }),
    );
    let r = latest_release(&http).await.unwrap().unwrap();
    assert_eq!(r.version, "1.2.3");
    assert_eq!(
        r.url,
        "https://github.com/RandyNorthrup/ost/releases/tag/v1.2.3"
    );
    let sent = &server.requests_to(LATEST)[0];
    assert_eq!(sent.header("accept"), Some("application/vnd.github+json"));
    assert_eq!(
        sent.header("user-agent"),
        Some(concat!("ost/", env!("CARGO_PKG_VERSION")))
    );
    assert!(sent.header("authorization").is_none());
    // The check is noted as diagnostic data, with its status.
    assert!(super::super::ddv::events().iter().any(|e| {
        e["name"] == "Ost.UpdateCheck" && e["data"]["url"] == LATEST && e["data"]["status"] == 200
    }));

    // No release yet; a failure is an error.
    server.on("GET", LATEST, |_| Reply::status(404));
    assert_eq!(latest_release(&http).await.unwrap(), None);
    server.on("GET", LATEST, |_| Reply::status(500));
    assert!(latest_release(&http).await.is_err());
}

#[tokio::test]
async fn preview_takes_the_newest_published_release_and_policy_can_stop_the_check() {
    let server = MockServer::start();
    let http = crate::auth::token_hosts::plain_client();
    server.json(
        "GET",
        LIST,
        200,
        json!([
            { "tag_name": "v2.0.0-rc.2", "html_url": "u-draft", "draft": true },
            { "tag_name": "V2.0.0-rc.1", "html_url": "u-rc1", "draft": false, "prerelease": true },
            { "tag_name": "v1.9.0", "html_url": "u-190" },
        ]),
    );
    server.json(
        "GET",
        LATEST,
        200,
        json!({ "tag_name": "v1.9.0", "html_url": "u-190" }),
    );
    let allowed = crate::policy::Policy::default();
    assert!(allowed.update_check_allowed());
    let preview = check(&allowed, &http, true)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        preview,
        Release {
            version: "2.0.0-rc.1".into(),
            url: "u-rc1".into()
        }
    );
    assert_eq!(
        server.requests_to(LIST)[0].query("per_page").as_deref(),
        Some("10")
    );
    let stable = check(&allowed, &http, false)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(stable.version, "1.9.0");
    // The organization turned the check off: GitHub isn't asked.
    let before = server.requests().len();
    let off = crate::policy::Policy {
        update_check: Some(false),
        ..Default::default()
    };
    assert!(check(&off, &http, true).await.is_none());
    assert!(check(&off, &http, false).await.is_none());
    assert_eq!(server.requests().len(), before);

    server.on("GET", LIST, |_| Reply::status(404));
    assert_eq!(latest_preview_release(&http).await.unwrap(), None);
    server.on("GET", LIST, |_| Reply::status(502));
    assert!(latest_preview_release(&http).await.is_err());
    server.json("GET", LIST, 200, json!({ "message": "not a list" }));
    assert_eq!(latest_preview_release(&http).await.unwrap(), None);
}

#[test]
fn versions_and_the_preview_policy() {
    assert!(is_newer("1.10.0", "1.9.9"));
    assert!(!is_newer("1.9.9", "1.10.0"));
    assert!(is_newer("1.0", "1.0.0-rc.1"));
    assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
    assert!(!is_newer("1.0.0", "1.0"));
    assert!(is_newer("1.0.1", "1.0"));
    assert!(public_preview_allowed(
        &json!({ "teamsUpdateManagementPolicy": { "value": { "allowPublicPreview": "FollowOfficePreview" } } })
    ));
    assert!(!public_preview_allowed(
        &json!({ "teamsUpdateManagementPolicy": { "value": { "allowPublicPreview": "Disabled" } } })
    ));
    assert!(!public_preview_allowed(&json!({})));
    assert_eq!(newest_published(&json!([{ "draft": true }])), None);
}
