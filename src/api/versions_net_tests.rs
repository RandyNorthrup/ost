// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Version history through the test server: SharePoint's versions list,
//! and RestoreByLabel / RecycleByLabel.

use super::*;
use crate::test_support::{MockServer, Reply, TENANT, signed_in_config};

const SITE: &str = "https://contoso-my.sharepoint.com/personal/u_contoso_com";
const FILE: &str =
    "https://contoso-my.sharepoint.com/personal/u_contoso_com/Documents/it's here.txt";

/// A signed-in account of the test's own, with Azure AD minting `test-sp`.
fn sign_in(server: &MockServer) {
    let oid = uuid::Uuid::new_v4().to_string();
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        &oid,
        Some(TENANT.into()),
        None,
        Some(format!("u-{oid}@contoso.test")),
    ));
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600 }),
    );
    server.sign_in_with(c);
}

#[tokio::test]
async fn versions_are_read_from_the_files_list_item() {
    let server = MockServer::start();
    sign_in(&server);
    let prefix = format!("{SITE}/_api/web/GetListItemUsingPath(decodedUrl=@a1)/versions");
    server.json(
        "GET",
        &prefix,
        200,
        json!({ "d": { "results": [
            { "VersionLabel": "2.0", "IsCurrentVersion": true, "Created": "2026-11-12T06:28:11",
              "CreatedBy": { "Title": "OST Test 1", "Email": "t1@contoso.com" }, "SMTotalFileStreamSize": "2048" },
            { "VersionLabel": "1.0", "Created": "not a time", "CreatedBy": { "Title": "OST Test 2" },
              "FileVersion": { "Url": "_vti_history/512/Documents/x.txt", "Length": 100 } },
        ]}}),
    );
    let v = list(&format!("{SITE}/"), FILE).await.unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(
        (
            v[0].label.as_str(),
            v[0].by_email.as_str(),
            v[0].url.as_str(),
            v[0].current
        ),
        ("2.0", "t1@contoso.com", FILE, true)
    );
    assert_eq!(v[0].size, super::super::list_rows::size_text(2048.0));
    assert!(!v[0].modified.is_empty());
    assert_eq!(v[1].url, format!("{SITE}/_vti_history/512/Documents/x.txt"));
    assert_eq!(v[1].size, super::super::list_rows::size_text(100.0));
    assert_eq!((v[1].modified.as_str(), v[1].by_email.as_str()), ("", ""));
    let sent = server.requests_to(&prefix);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].query("@a1").as_deref(),
        Some("'/personal/u_contoso_com/Documents/it''s here.txt'")
    );
    assert_eq!(sent[0].query("$top").as_deref(), Some("5000"));
    assert!(sent[0].query("$expand").unwrap().contains("FileVersion"));
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        sent[0].header("accept"),
        Some("application/json;odata=verbose")
    );
}

#[tokio::test]
async fn a_version_is_restored_or_recycled_by_its_label() {
    let server = MockServer::start();
    sign_in(&server);
    let file_api = format!("{SITE}/_api/web/GetFileByServerRelativePath(decodedUrl=@a1)/versions/");
    server.json("POST", &file_api, 200, json!({ "d": {} }));
    act(SITE, FILE, "1.0", true).await.unwrap();
    act(SITE, FILE, "3.0", false).await.unwrap();
    let sent = server.requests_to(&file_api);
    assert_eq!(sent.len(), 2);
    assert!(
        sent[0]
            .path()
            .ends_with("/RestoreByLabel(versionLabel=@a2)"),
        "{}",
        sent[0].path()
    );
    assert!(
        sent[1]
            .path()
            .ends_with("/RecycleByLabel(versionLabel=@a2)"),
        "{}",
        sent[1].path()
    );
    assert_eq!(sent[0].query("@a2").as_deref(), Some("'1.0'"));
    assert_eq!(sent[1].query("@a2").as_deref(), Some("'3.0'"));
    assert_eq!(
        sent[0].query("@a1").as_deref(),
        Some("'/personal/u_contoso_com/Documents/it''s here.txt'")
    );
    assert_eq!(sent[0].json(), json!({}));
    // Refused: an error with SharePoint's message.
    server.on("POST", &file_api, |_| {
        Reply::json(
            403,
            json!({ "error": { "message": { "value": "Access denied." } } }),
        )
    });
    let e = act(SITE, FILE, "1.0", true).await.unwrap_err();
    assert!(format!("{e:#}").contains("Access denied."), "{e:#}");
}

#[tokio::test]
async fn only_sharepoint_addresses_are_asked() {
    let server = MockServer::start();
    sign_in(&server);
    assert!(list(SITE, "file:///etc/passwd").await.is_err());
    assert!(act(SITE, "relative/path.txt", "1.0", true).await.is_err());
    assert!(server.requests().is_empty());
    // The site isn't SharePoint: no token goes there.
    let e = list("https://evil.example/x", "https://evil.example/x/a.txt")
        .await
        .unwrap_err();
    assert!(
        format!("{e:#}").contains("Not a SharePoint address"),
        "{e:#}"
    );
    assert!(server.requests().is_empty());
    // A failed list.
    let e = list(SITE, FILE).await.unwrap_err();
    assert!(format!("{e:#}").contains("404"), "{e:#}");
}
