// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Network tests for Quick access (pinned and recent libraries).

use super::*;
use crate::test_support::{ME_OID, MockServer, TENANT};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const HOST: &str = "https://ostcovb-my.sharepoint.com";
const SITE_ID: &str = "86beb970-8c88-4ae2-acce-d51c851ec061";
const WEB_ID: &str = "a3305c60-5edd-4721-8f56-1352f4b64bcf";

/// A work account whose sign-in name is its own (your OneDrive's address
/// is kept by it), with SharePoint tokens from the mock.
fn sign_in(server: &MockServer, who: &str) -> (TeamsClient, String) {
    let mut c = crate::test_support::signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        ME_OID,
        Some(TENANT.into()),
        Some("Test User".into()),
        Some(format!("{who}@example.test")),
    ));
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600 }),
    );
    let personal = format!("{HOST}/personal/{who}_example_test");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?$select=webUrl"),
        200,
        json!({ "webUrl": format!("{personal}/Documents") }),
    );
    (server.sign_in_with(c), personal)
}

fn recent(list: &str, title: &str, url: &str) -> Value {
    json!({ "siteId": SITE_ID, "webId": WEB_ID, "listId": list, "title": title, "accessUrl": url,
            "containerTitle": "OST Test Team", "webUrl": "https://ostcovb.sharepoint.com/sites/T" })
}

fn quick(libs: &[Value]) -> Value {
    json!({ "d": { "GetQuickAccessItems": json!({
        "RecentDocumentLibraries": serde_json::to_string(libs).unwrap() }).to_string() } })
}

#[tokio::test]
async fn quick_access_lists_pins_then_recent_libraries_with_their_drives() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "quick-items");
    let list_a = "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d";
    let list_b = "d400f6d2-5ee5-4f38-a11c-6a78cbe2bf1e";
    server.json(
        "POST",
        &format!("{personal}/_api/SP.PinnedItems.GetItemsBy"),
        200,
        json!({ "d": { "GetItemsBy": { "results": [
            { "siteId": SITE_ID, "webId": WEB_ID, "listId": list_b, "title": "Documents", "siteTitle": "Pinned Site",
              "listUrl": "https://ostcovb.sharepoint.com/sites/P/Shared Documents", "order": 2.0 },
            // Not an id Graph can be asked about.
            { "siteId": "not-hex!", "webId": WEB_ID, "listId": "ee", "title": "Odd", "siteTitle": "Odd Site",
              "listUrl": "https://ostcovb.sharepoint.com/sites/O/Odd", "siteUrl": "https://ostcovb.sharepoint.com/sites/O", "order": "1" } ] } } }),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.QuickAccessItemCollection.GetQuickAccessItems"),
        200,
        quick(&[
            recent(
                list_a,
                "Documents",
                "https://ostcovb.sharepoint.com/sites/T/Shared%20Documents",
            ),
            // Already pinned: not listed twice.
            recent(
                list_b,
                "Documents",
                "https://ostcovb.sharepoint.com/sites/P/Shared%20Documents",
            ),
        ]),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/sites/"),
        200,
        json!({ "id": "b!drive" }),
    );
    let libs = items(&client).await.unwrap();
    assert_eq!(
        libs.iter()
            .map(|l| (l.label.as_str(), l.pinned, l.drive_id.as_str()))
            .collect::<Vec<_>>(),
        [
            ("Odd Site - Odd", true, ""),
            ("Pinned Site", true, "b!drive"),
            ("OST Test Team", false, "b!drive")
        ]
    );
    // A pin without its site's address takes it from the library's.
    assert_eq!(libs[1].site_url, "https://ostcovb.sharepoint.com/sites/P");
    assert_eq!(libs[1].acronym, "PS");
    let pins = server.requests_to(&format!("{personal}/_api/SP.PinnedItems.GetItemsBy"));
    assert_eq!(pins[0].json(), json!({}));
    assert_eq!(pins[0].header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        pins[0].header("content-type"),
        Some("application/json;odata=verbose")
    );
    let quick_asked = server.requests_to(&format!("{personal}/_api/sp.QuickAccessItemCollection"));
    assert_eq!(
        quick_asked[0].header("accept"),
        Some("application/json;odata=verbose")
    );
    let mut drives: Vec<String> = server
        .requests_to(&format!("{GRAPH}/sites/"))
        .iter()
        .map(|r| r.path())
        .collect();
    drives.sort();
    assert_eq!(
        drives,
        [
            format!("/v1.0/sites/ostcovb.sharepoint.com,{SITE_ID},{WEB_ID}/lists/{list_a}/drive"),
            format!("/v1.0/sites/ostcovb.sharepoint.com,{SITE_ID},{WEB_ID}/lists/{list_b}/drive"),
        ]
    );
    assert_eq!(
        server.requests_to(&format!("{GRAPH}/sites/"))[0]
            .query("$select")
            .as_deref(),
        Some("id")
    );
}

#[tokio::test]
async fn recent_libraries_stay_when_pins_fail_but_not_the_other_way() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "quick-partial");
    server.json(
        "POST",
        &format!("{personal}/_api/SP.PinnedItems.GetItemsBy"),
        500,
        json!({ "error": { "message": { "value": "boom" } } }),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.QuickAccessItemCollection.GetQuickAccessItems"),
        200,
        quick(&[recent(
            "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d",
            "Site Assets",
            "https://ostcovb.sharepoint.com/sites/T/SiteAssets",
        )]),
    );
    // Graph has no drive for it.
    server.json("GET", &format!("{GRAPH}/sites/"), 404, json!({}));
    let libs = items(&client).await.unwrap();
    assert_eq!(libs.len(), 1);
    assert_eq!(libs[0].label, "OST Test Team - Site Assets");
    assert_eq!(libs[0].drive_id, "");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.QuickAccessItemCollection.GetQuickAccessItems"),
        503,
        json!({}),
    );
    let e = items(&client).await.unwrap_err();
    assert!(e.to_string().contains("SharePoint 503"));
}

#[tokio::test]
async fn pinning_and_unpinning_post_onedrives_bodies() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "quick-pin");
    server.json(
        "POST",
        &format!("{personal}/_api/SP.PinnedItems."),
        200,
        json!({ "d": {} }),
    );
    let lib = parse(
        &Value::Null,
        &quick(&[recent(
            "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d",
            "Documents",
            "https://ostcovb.sharepoint.com/sites/T/Shared%20Documents",
        )]),
    )
    .remove(0);
    set_pinned(&client, &lib, true).await.unwrap();
    set_pinned(&client, &lib, false).await.unwrap();
    let add = server.requests_to(&format!("{personal}/_api/SP.PinnedItems.AddItem"));
    assert_eq!(add[0].json(), pin_body(&lib, &personal));
    assert_eq!(
        add[0].json()["pinnedItem"]["listUrl"],
        "https://ostcovb.sharepoint.com/sites/T/Shared Documents"
    );
    let remove = server.requests_to(&format!("{personal}/_api/SP.PinnedItems.RemoveItem"));
    assert_eq!(
        remove[0].json(),
        json!({ "listId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "siteId": SITE_ID, "webId": WEB_ID })
    );
    // SharePoint refusing it is an error.
    server.json(
        "POST",
        &format!("{personal}/_api/SP.PinnedItems."),
        403,
        json!({ "error": { "message": { "value": "Access denied" } } }),
    );
    let e = set_pinned(&client, &lib, true).await.unwrap_err();
    assert_eq!(e.to_string(), "SharePoint 403 Forbidden: Access denied");
}

#[tokio::test]
async fn without_a_onedrive_address_nothing_is_asked_of_sharepoint() {
    let server = MockServer::start();
    let (client, _) = sign_in(&server, "quick-noaddress");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?$select=webUrl"),
        200,
        json!({ "webUrl": "not a url" }),
    );
    assert!(items(&client).await.is_err());
    let lib = QuickLibrary::default();
    assert!(set_pinned(&client, &lib, true).await.is_err());
    assert!(server.requests_to(HOST).is_empty());
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?$select=webUrl"),
        401,
        json!({}),
    );
    assert!(personal_site(&client).await.is_err());
}

#[test]
fn libraries_need_an_address_and_an_id() {
    let pins = json!({ "d": { "GetItemsBy": { "results": [
        { "listId": "1", "title": "No address" },
        { "listUrl": "https://x/sites/A/Lib", "title": "No id" },
        { "listUrl": "https://x/sites/A/Lib", "listId": "2", "title": "", "siteTitle": "one",
          "siteLogoUrl": "https://x/logo.png" } ] } } });
    let libs = parse(&pins, &Value::Null);
    assert_eq!(libs.len(), 1);
    // No title: the site's name alone; one word, one letter.
    assert_eq!(libs[0].label, "one");
    assert_eq!(libs[0].acronym, "O");
    assert_eq!(libs[0].site_url, "https://x/sites/A");
    assert_eq!(libs[0].logo_url, "https://x/logo.png");
    assert!(!libs[0].is_default);
    assert!(guid("").is_err());
    assert_eq!(guid("ab-12").unwrap(), "ab-12");
}
