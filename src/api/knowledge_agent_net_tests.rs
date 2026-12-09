// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The OneDrive knowledge agent's primitives, against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

const G: &str = "https://graph.microsoft.com/v1.0";
const SP: &str = "https://contoso-my.sharepoint.com";
const LIBRARY: &str = "https://contoso-my.sharepoint.com/personal/me_contoso_com/Documents";
const ROOT: &str = "/personal/me_contoso_com/Documents";
const DRIVE: &str = "b!drive-1";
const GUID: &str = "0a1b2c3d-1111-2222-3333-444455556666";

fn drive() -> Value {
    json!({
        "id": DRIVE, "webUrl": LIBRARY,
        "sharePointIds": {"siteId": "site-1", "webId": "web-1", "listId": "list-1"},
        "quota": {"total": 100, "used": 40, "remaining": 60, "state": "normal"},
        "owner": {"user": {"displayName": "Test User"}},
    })
}

fn scope() -> Scope {
    Scope::from_graph(&drive(), &json!({"displayName": "Documents"}))
}

fn mock_drive(server: &MockServer) {
    server.json("GET", &format!("{G}/me/drive?"), 200, drive());
    server.json(
        "GET",
        &format!("{G}/me/drive/list"),
        200,
        json!({"id": "list-1", "displayName": "Documents",
               "createdDateTime": "2025-01-01T00:00:00Z", "lastModifiedDateTime": "2026-11-01T00:00:00Z"}),
    );
}

#[tokio::test]
async fn setup_reads_your_onedrive_and_announces_the_read_only_primitives() {
    let server = MockServer::start();
    let client = server.sign_in();
    mock_drive(&server);
    let got = setup(&client).await.unwrap();
    assert_eq!(got["available"], true);
    let state = &got["state"];
    assert_eq!(
        state["webUrl"],
        "https://contoso-my.sharepoint.com/personal/me_contoso_com"
    );
    assert_eq!(state["currentFolderPath"], LIBRARY);
    assert_eq!(state["sharePointIds"]["listId"], "list-1");
    assert_eq!(state["webTitle"], "Test User");
    assert_eq!(state["eligibleCodeModePrimitives"], json!(eligible_paths()));
    assert_eq!(got["tools"][0], execute_plan_definition());
    let sent = server.requests_to(&format!("{G}/me/drive?"));
    assert_eq!(
        sent[0].query("$select").as_deref(),
        Some("id,webUrl,sharePointIds,quota,owner")
    );
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));
}

#[tokio::test]
async fn a_drive_outside_sharepoint_is_refused() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{G}/me/drive?"),
        200,
        json!({"id": "d", "webUrl": "https://onedrive.live.com/x"}),
    );
    // (an unreadable list only loses its title)
    server.on("GET", &format!("{G}/me/drive/list"), |_| {
        Reply::text(200, "not json")
    });
    assert!(Scope::load(&client).await.is_err());
    server.json("GET", &format!("{G}/me/drive?"), 200, drive());
    let s = Scope::load(&client).await.unwrap();
    assert_eq!(s.list_title, "Documents");
    assert_eq!(s.root, ROOT);
    assert_eq!(s.list_created, "");
}

#[tokio::test]
async fn a_refused_drive_request_is_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", &format!("{G}/me/drive?"), 403, json!({}));
    assert!(setup(&client).await.is_err());
}

#[tokio::test]
async fn find_searches_your_library_page_by_page() {
    let server = MockServer::start();
    let client = server.sign_in();
    let search = format!("{G}/me/drive/root/search");
    server.on("GET", &search, |req| {
        let item = |id: &str, name: &str| {
            json!({"id": id, "name": name, "size": 10, "lastModifiedDateTime": "2026-11-01T00:00:00Z",
                   "webUrl": format!("{LIBRARY}/Plans/{name}"),
                   "sharepointIds": {"listItemUniqueId": GUID}, "file": {}})
        };
        match req.query("$skiptoken").as_deref() {
            None => Reply::json(
                200,
                json!({"value": [item("I1", "budget.xlsx"), {"id": "F1", "name": "Plans", "folder": {}}],
                       "@odata.nextLink": format!("{G}/me/drive/root/search(q='budget')?$skiptoken=p2")}),
            ),
            Some(_) => Reply::json(200, json!({"value": [item("I2", "budget 2.docx"), item("I1", "budget.xlsx")]})),
        }
    });
    let (v, sources) = call_with_sources(
        &client,
        &scope(),
        "files.find",
        r#"{"query": "budget's", "itemType": "files", "top": 1}"#,
    )
    .await
    .unwrap();
    let sent = server.requests_to(&search);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].path(), "/v1.0/me/drive/root/search(q='budget''s')");
    assert_eq!(sent[0].query("$top").as_deref(), Some("200"));
    assert!(
        sent[0]
            .query("$select")
            .unwrap()
            .contains("parentReference")
    );
    assert_eq!(sent[1].query("$skiptoken").as_deref(), Some("p2"));
    // Files only, each once, the first `top`.
    assert_eq!(v["totalMatched"], 3);
    assert_eq!(v["count"], 1);
    assert_eq!(v["truncated"], true);
    assert!(v["scopeHint"].as_str().unwrap().contains("raise top"));
    let row = &v["items"][0];
    assert_eq!(row["name"], "budget.xlsx");
    assert_eq!(row["path"], format!("{ROOT}/Plans/budget.xlsx"));
    assert_eq!(row["relevanceRank"], 1);
    assert_eq!(row["uniqueId"], format!("{{{}}}", GUID.to_uppercase()));
    assert_eq!(
        row["spItemUrl"],
        format!("{SP}/_api/v2.0/drives/{DRIVE}/items/I1")
    );
    assert!(!sources.is_empty());
}

#[tokio::test]
async fn find_without_words_lists_a_folder_and_its_subfolders() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{G}/me/drive/root:/Plans:/children"),
        200,
        json!({"value": [
            {"id": "SUB1", "name": "Sub", "folder": {}, "parentReference": {"path": "/drive/root:/Plans"}},
            {"id": "A1", "name": "a.txt", "parentReference": {"path": "/drive/root:/Plans"}},
        ]}),
    );
    server.json(
        "GET",
        &format!("{G}/me/drive/items/SUB1/children"),
        200,
        json!({"value": [{"id": "B1", "name": "b.txt", "parentReference": {"path": "/drive/root:/Plans/Sub"}}]}),
    );
    let v = call(
        &client,
        &scope(),
        "files.find",
        &json!({"folderPath": format!("{ROOT}/Plans"), "itemType": "folders", "countOnly": true})
            .to_string(),
    )
    .await
    .unwrap();
    assert_eq!(
        v,
        json!({"items": [], "count": 1, "totalMatched": 1, "truncated": false})
    );
    let v = call(
        &client,
        &scope(),
        "files.find",
        &json!({"folderPath": format!("{ROOT}/Plans")}).to_string(),
    )
    .await
    .unwrap();
    let paths: Vec<&str> = v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            format!("{ROOT}/Plans/Sub"),
            format!("{ROOT}/Plans/a.txt"),
            format!("{ROOT}/Plans/Sub/b.txt"),
        ]
    );
    assert_eq!(v["truncated"], false);
}

#[tokio::test]
async fn find_maps_onedrives_errors_for_the_plan() {
    let server = MockServer::start();
    let client = server.sign_in();
    let children = format!("{G}/me/drive/root/children");
    for (status, code, retriable) in [
        (404, "NOT_FOUND", false),
        (429, "THROTTLED", true),
        (503, "THROTTLED", true),
        (403, "ACCESS_DENIED", false),
        (401, "ACCESS_DENIED", false),
        (500, "INTERNAL", true),
    ] {
        server.json("GET", &children, status, json!({}));
        let e = call(&client, &scope(), "files.find", "{}")
            .await
            .unwrap_err();
        assert_eq!(e.code, code, "{status}");
        assert_eq!(e.retriable, retriable, "{status}");
    }
    server.on("GET", &children, |_| Reply::text(200, "not json"));
    let e = call(&client, &scope(), "files.find", "{}")
        .await
        .unwrap_err();
    assert_eq!(e.code, "INTERNAL");
    assert_eq!(e.message, "Unreadable reply from OneDrive.");
}

#[tokio::test]
async fn read_gives_text_files_and_onedrives_extracted_text() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "GET",
        &format!("{G}/me/drive/root:/Notes/a.txt:"),
        200,
        json!({"id": "T1", "name": "a.txt", "size": 5, "file": {"mimeType": "text/plain"},
               "parentReference": {"path": "/drive/root:/Notes"}, "eTag": format!("\"{{{GUID}}},3\"")}),
    );
    server.on("GET", &format!("{G}/me/drive/items/T1/content"), |_| {
        Reply::text(200, "hello")
    });
    server.json(
        "GET",
        &format!("{G}/me/drive/items/W1?"),
        200,
        json!({"id": "W1", "name": "plan.docx", "size": 500,
               "parentReference": {"path": "/drive/root:"}, "eTag": format!("\"{{{GUID}}},1\"")}),
    );
    let botspeak = format!("{SP}/_api/v2.0/drives/{DRIVE}/items/W1/content");
    server.on("GET", &botspeak, |_| Reply::text(200, "The plan's text"));

    let (v, sources) = call_with_sources(
        &client,
        &scope(),
        "files.read",
        &json!({"paths": [
            format!("{ROOT}/Notes/a.txt"),
            {"spItemUrl": format!("{SP}/_api/v2.0/drives/{DRIVE}/items/W1")},
            "/personal/someone_else/Documents/x.txt",
        ]})
        .to_string(),
    )
    .await
    .unwrap();
    let files = v["files"].as_array().unwrap();
    assert_eq!(files.len(), 3);
    assert_eq!(files[0]["content"], "hello");
    assert_eq!(files[0]["contentFormat"], "text");
    assert_eq!(files[0]["path"], format!("{ROOT}/Notes/a.txt"));
    assert_eq!(files[1]["content"], "The plan's text");
    assert_eq!(files[1]["contentFormat"], "botspeak");
    assert_eq!(files[1]["path"], format!("{ROOT}/plan.docx"));
    assert_eq!(files[2]["fileName"], "x.txt");
    assert!(
        files[2]["error"]
            .as_str()
            .unwrap()
            .contains("your own OneDrive")
    );
    // The two files read are cited.
    assert_eq!(sources.len(), 2);

    let sp = server.requests_to(&botspeak);
    assert_eq!(sp[0].query("format").as_deref(), Some("botspeak"));
    assert_eq!(sp[0].header("accept"), Some("*/*"));
    assert!(
        sp[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    let meta = server.requests_to(&format!("{G}/me/drive/root:/Notes/a.txt:"));
    assert!(meta[0].query("$select").is_some());
}

#[tokio::test]
async fn read_reports_each_file_it_cant_give() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let item = |id: &str, body: Value| {
        server.json("GET", &format!("{G}/me/drive/items/{id}?"), 200, body);
    };
    item(
        "FOLD",
        json!({"id": "FOLD", "name": "Folder", "folder": {}}),
    );
    item(
        "BIG",
        json!({"id": "BIG", "name": "big.txt", "size": 30 * 1024 * 1024}),
    );
    item("ODD", json!({"id": "a/b", "name": "odd.txt"}));
    item("EMPTY", json!({"id": "EMPTY", "name": "empty.pdf"}));
    item("BROKEN", json!({"id": "BROKEN", "name": "broken.pptx"}));
    item("GONE", json!({"id": "GONE", "name": "gone.txt"}));
    server.json(
        "GET",
        &format!("{G}/me/drive/items/MISSING?"),
        404,
        json!({}),
    );
    server.on(
        "GET",
        &format!("{SP}/_api/v2.0/drives/{DRIVE}/items/EMPTY/content"),
        |_| Reply::text(200, "  "),
    );
    server.on(
        "GET",
        &format!("{SP}/_api/v2.0/drives/{DRIVE}/items/BROKEN/content"),
        |_| Reply::status(500),
    );
    server.json(
        "GET",
        &format!("{G}/me/drive/items/GONE/content"),
        404,
        json!({}),
    );
    let at = |id: &str| json!({"spItemUrl": format!("{SP}/_api/v2.0/drives/{DRIVE}/items/{id}")});
    let v = call(
        &client,
        &scope(),
        "files.read",
        &json!({"paths": [at("FOLD"), at("BIG"), at("ODD"), at("EMPTY"), at("BROKEN"), at("GONE"), at("MISSING")]})
            .to_string(),
    )
    .await
    .unwrap();
    let errors: Vec<&str> = v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["error"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        errors,
        [
            "This is a folder; use files.find to list it.",
            "The file is too large to read here.",
            "Unknown item.",
            "No text could be extracted from this file.",
            "This file's text could not be extracted.",
            "Not found in your OneDrive.",
            "Not found in your OneDrive.",
        ]
    );
}

#[tokio::test]
async fn primitives_check_their_input_and_path() {
    let server = MockServer::start();
    let client = server.sign_in();
    let s = scope();
    assert_eq!(
        call(&client, &s, "files.find", "not json")
            .await
            .unwrap_err()
            .code,
        "INVALID_INPUT"
    );
    assert_eq!(
        call(&client, &s, "files.find", "[1]")
            .await
            .unwrap_err()
            .code,
        "INVALID_INPUT"
    );
    assert_eq!(
        call(&client, &s, "mail.send", "{}").await.unwrap_err().code,
        "TOOL_NOT_ALLOWED"
    );
    assert_eq!(
        call(
            &client,
            &s,
            "files.read",
            r#"{"webUrl": "https://evil.sharepoint.com/sites/x"}"#
        )
        .await
        .unwrap_err()
        .code,
        "TOOL_NOT_ALLOWED"
    );
    assert_eq!(
        call(&client, &s, "files.read", "{}")
            .await
            .unwrap_err()
            .code,
        "INVALID_INPUT"
    );
    // The context primitives answer without a request.
    let od = call(&client, &s, "context.onedrive", "{}").await.unwrap();
    assert_eq!(od["quota"]["usedBytes"], 40);
    let list = call(&client, &s, "context.currentList", "{}")
        .await
        .unwrap();
    assert_eq!(list["list"]["url"], ROOT);
    let now = call(&client, &s, "context.now", "{}").await.unwrap();
    assert!(now.is_object());
    assert!(
        call(&client, &s, "context.getDateTimeInfo", "{}")
            .await
            .is_ok()
    );
    assert!(server.requests().is_empty());
}
