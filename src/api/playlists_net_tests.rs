// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Playlists' SharePoint and Graph requests against the local test server.

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply};

const SP: &str = "https://t-my.sharepoint.com";
const ME: &str = "https://t-my.sharepoint.com/personal/u_t_com";

fn bearer() -> String {
    format!("Bearer {MINTED_TOKEN}")
}

fn server() -> MockServer {
    let s = MockServer::start();
    s.sign_in();
    s.mint_tokens();
    s
}

fn playlist() -> Playlist {
    Playlist {
        title: "OST TEST list".into(),
        id: "{52f54550-1720-4b90-8487-02cbfaa22e36}".into(),
        url: format!("{ME}/Lists/OST TEST list"),
        web: String::new(),
        when: String::new(),
    }
}

fn clip() -> Video {
    Video {
        drive_id: "b!d".into(),
        item_id: "01AB".into(),
        name: "clip.mp4".into(),
        etag: "e".into(),
        duration_ms: 1500,
        owner_email: "o@t.com".into(),
        owner_name: "O".into(),
        web: ME.into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn my_and_recent_lists_ask_the_proxies() {
    let server = server();
    let mine = format!("{SP}/_api/SP.PersonalListsProxy.GetPersonalListsProxy");
    let recent = format!("{SP}/_api/sp.RecentListProxy.GetRecentListsProxy");
    server.json(
        "GET",
        &mine,
        200,
        json!({"d": {"results": [{"Title": "Mine", "Id": "{A}", "Url": format!("{ME}/Lists/Mine"), "Modified": "2026-11-20"}]}}),
    );
    server.json(
        "GET",
        &recent,
        200,
        json!([{"name": "Recent", "id": "B", "AbsoluteUrl": format!("{ME}/Lists/Recent"), "WebUrl": ME}, {"id": "untitled"}]),
    );
    let got = my_lists(&format!("{ME}/Documents")).await.unwrap();
    assert_eq!(
        got,
        [Playlist {
            title: "Mine".into(),
            id: "A".into(),
            url: format!("{ME}/Lists/Mine"),
            web: ME.into(),
            when: "2026-11-20".into(),
        }]
    );
    let got = recent_lists(ME).await.unwrap();
    assert_eq!(got.len(), 1, "an untitled list is left out");
    assert_eq!(got[0].title, "Recent");
    assert_eq!(got[0].web, ME);

    for url in [&mine, &recent] {
        let sent = &server.requests_to(url)[0];
        assert_eq!(
            sent.query("templateTypeId").as_deref(),
            Some(format!("'{TEMPLATE}'").as_str())
        );
        assert_eq!(sent.header("accept"), Some("application/json"));
        assert_eq!(sent.header("authorization"), Some(bearer().as_str()));
    }
    server.on("GET", &mine, |_| Reply::text(500, "down"));
    let e = my_lists(ME).await.unwrap_err();
    assert!(format!("{e:#}").contains("down"));
    // Not a SharePoint address: nothing sent.
    assert!(recent_lists("https://example.com/x").await.is_err());
}

#[test]
fn every_answer_shape_reads() {
    for v in [
        json!({"Lists": [{"ListTitle": "A"}]}),
        json!({"lists": [{"title": "A"}]}),
        json!({"d": {"GetPersonalListsProxy": {"results": [{"Name": "A"}]}}}),
        json!({"d": {"GetRecentListsProxy": {"results": [{"listTitle": "A"}]}}}),
    ] {
        assert_eq!(parse_lists(&v)[0].title, "A", "{v}");
    }
    assert!(parse_lists(&json!({})).is_empty());
    assert_eq!(duration_text(0), "");
    assert_eq!(quoted("O'Brien list"), "%27O%27%27Brien+list%27");
    assert_eq!(
        server_relative(&format!("{ME}/Lists/x")),
        "/personal/u_t_com/Lists/x"
    );
}

#[tokio::test]
async fn create_applies_the_list_design_then_reads_the_list() {
    let server = server();
    let apply = format!(
        "{ME}/_api/Microsoft.Sharepoint.Utilities.WebTemplateExtensions.SiteScriptUtility.ApplyListDesign()"
    );
    let get_list = format!("{ME}/_api/web/GetList(@a1)");
    server.json("POST", &apply, 200, json!({"d": {}}));
    server.json(
        "GET",
        &get_list,
        200,
        json!({"d": {"Title": "New", "Id": "L1", "LastItemModifiedDate": "2026-11-20T00:00:00Z"}}),
    );
    let got = create(&format!("{ME}/"), "New", "About").await.unwrap();
    assert_eq!(
        got,
        Playlist {
            title: "New".into(),
            id: "L1".into(),
            url: format!("{ME}/Lists/New"),
            web: ME.into(),
            when: "2026-11-20T00:00:00Z".into(),
        }
    );
    let sent = &server.requests_to(&apply)[0];
    assert_eq!(sent.json(), design_body("New", "About"));
    assert_eq!(
        sent.header("content-type"),
        Some("application/json;odata=verbose")
    );
    let read = &server.requests_to(&get_list)[0];
    assert_eq!(
        read.query("@a1").as_deref(),
        Some("'/personal/u_t_com/Lists/New'")
    );
    assert_eq!(
        read.query("$select").as_deref(),
        Some("Id,Title,LastItemModifiedDate")
    );

    server.on("POST", &apply, |_| {
        Reply::json(
            403,
            json!({"error": {"message": {"value": "Access denied"}}}),
        )
    });
    let e = create(ME, "New", "").await.unwrap_err();
    let e = format!("{e:#}");
    assert!(e.contains("The playlist wasn't made"), "{e}");
    assert!(e.contains("Access denied"), "{e}");
}

#[tokio::test]
async fn video_facts_come_from_graph() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/drives/b!d/items/01AB",
        200,
        json!({
            "id": "01AB", "name": "OST clip.mp4", "eTag": "\"{X},2\"",
            "webUrl": format!("{ME}/Documents/OST%20clip.mp4"),
            "video": {"duration": 6000},
            "createdBy": {"user": {"email": "o@t.com", "displayName": "Owner"}},
            "sharepointIds": {"listItemUniqueId": "u-1", "listItemId": "135", "siteUrl": ME},
        }),
    );
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/drives/b!d?",
        200,
        json!({"webUrl": format!("{ME}/Shared%20Documents")}),
    );
    let v = video(&client, "b!d", "01AB").await.unwrap();
    assert_eq!(
        v,
        Video {
            drive_id: "b!d".into(),
            item_id: "01AB".into(),
            name: "OST clip.mp4".into(),
            etag: "\"{X},2\"".into(),
            duration_ms: 6000,
            owner_email: "o@t.com".into(),
            owner_name: "Owner".into(),
            unique_id: "u-1".into(),
            list_item_id: "135".into(),
            web: ME.into(),
            list_url: format!("{ME}/Shared Documents"),
            file_url: format!("{ME}/Documents/OST clip.mp4"),
        }
    );
    let sent = server.requests_to("https://graph.microsoft.com/v1.0/drives/b!d/items/01AB");
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
    assert!(sent[0].query("$select").unwrap().contains("sharepointIds"));
    server.on(
        "GET",
        "https://graph.microsoft.com/v1.0/drives/b!d?",
        |_| Reply::status(404),
    );
    assert!(video(&client, "b!d", "01AB").await.is_err());
}

#[tokio::test]
async fn add_posts_the_item_and_retries_without_the_owner() {
    let server = server();
    let url = format!("{ME}/_api/web/GetList(@a1)/AddValidateUpdateItemUsingPath()");
    server.sequence(
        "POST",
        &url,
        vec![
            Reply::json(
                200,
                json!({"d": {"AddValidateUpdateItemUsingPath": {"results": [
                    {"FieldName": "Owner", "HasException": true, "ErrorCode": -2130575276, "ErrorMessage": "bad user"}
                ]}}}),
            ),
            Reply::json(200, json!({"value": [{"FieldName": "Title", "HasException": false}]})),
        ],
    );
    add(&playlist(), &clip()).await.unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    let rel = "/personal/u_t_com/Lists/OST TEST list";
    assert_eq!(
        sent[0].query("@a1").as_deref(),
        Some(format!("'{rel}'").as_str())
    );
    assert_eq!(sent[0].json(), item_body(rel, &clip(), true));
    assert_eq!(sent[1].json(), item_body(rel, &clip(), false));

    // Another field's error is reported.
    server.json(
        "POST",
        &url,
        200,
        json!({"value": [{"FieldName": "Duration", "HasException": true, "ErrorMessage": "Too long"}]}),
    );
    let e = add(&playlist(), &clip()).await.unwrap_err();
    assert_eq!(format!("{e:#}"), "Duration: Too long");
    // An explicit web is used as it is.
    let mut elsewhere = playlist();
    elsewhere.web = format!("{SP}/personal/other/");
    server.json("POST", SP, 200, json!({}));
    add(&elsewhere, &clip()).await.unwrap();
    assert!(
        server
            .requests()
            .last()
            .unwrap()
            .url
            .starts_with(&format!("{SP}/personal/other/_api/web/GetList(@a1)/"))
    );
}

#[tokio::test]
async fn delete_sends_sharepoints_delete() {
    let server = server();
    let url = format!("{ME}/_api/web/lists(guid'52f54550-1720-4b90-8487-02cbfaa22e36')");
    server.on("POST", &url, |_| Reply::status(200));
    delete(&playlist()).await.unwrap();
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.header("if-match"), Some("*"));
    assert_eq!(sent.header("x-http-method"), Some("DELETE"));
    assert_eq!(sent.json(), json!({}));
    server.on("POST", &url, |_| Reply::text(404, "gone"));
    assert!(delete(&playlist()).await.is_err());
}
