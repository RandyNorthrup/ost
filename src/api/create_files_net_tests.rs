// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Create or upload's new files against the local test server
//! (docs/testing/coverage.md).

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn folder(host: &str, unique: &str, path: &str) -> Folder {
    Folder {
        site: format!("https://{host}/sites/T"),
        list: "1725e7c5".into(),
        unique_id: unique.into(),
        path: path.into(),
    }
}

#[tokio::test]
async fn office_files_are_made_as_teams_makes_them() {
    let host = "ostd-create-doc.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let make = format!(
        "https://{host}/sites/T/_api/web/lists(guid'1725e7c5')/CreateDocumentAndGetEditLink(fileName=@a2,folderPath=@a3,documentTemplateType=@a4,templateUrl=@a5)"
    );
    let edit = format!(
        "https://{host}/sites/T/_layouts/15/Doc.aspx?action=editNew&sourcedoc=%7B93d28948-6963%7D&web=1"
    );
    server.json(
        "POST",
        &make,
        200,
        json!({"d": {"CreateDocumentAndGetEditLink": edit}}),
    );
    let lookup = format!(
        "https://{host}/sites/T/_api/web/lists(guid'1725e7c5')/GetItemByUniqueId('93d28948-6963')"
    );
    server.json(
        "GET",
        &lookup,
        200,
        json!({"d": {"FileLeafRef": "Bob's plan.docx"}}),
    );

    // OneDrive: the name typed, with its extension.
    let made = create_document(&folder(host, "", "A/B"), "word", "Bob's plan")
        .await
        .unwrap();
    assert_eq!(
        made,
        Created {
            url: edit.clone(),
            name: "Bob's plan.docx".into()
        }
    );
    let r = &server.requests_to(&make)[0];
    assert_eq!(r.query("@a2").as_deref(), Some("'Bob''s plan.docx'"));
    assert_eq!(r.query("@a3").as_deref(), Some("'A/B'"));
    assert_eq!(r.query("@a4").as_deref(), Some("1"));
    assert_eq!(r.query("@a5").as_deref(), Some("''"));
    assert_eq!(r.header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        server.requests_to(&lookup)[0].query("$select").as_deref(),
        Some("FileLeafRef")
    );

    // A channel's library: no name; SharePoint's comes back.
    server.json(
        "GET",
        &lookup,
        200,
        json!({"d": {"FileLeafRef": "Book.xlsx"}}),
    );
    let made = create_document(&folder(host, "U", "OST test channel"), "excel", "")
        .await
        .unwrap();
    assert_eq!(made.name, "Book.xlsx");
    let r = server.requests_to(&make).pop().unwrap();
    assert_eq!(r.query("@a2").as_deref(), Some("''"));
    assert_eq!(r.query("@a4").as_deref(), Some("2"));

    // A taken name: SharePoint's own words, as Teams shows them.
    server.json(
        "POST",
        &make,
        400,
        json!({"error": {"message": {"value": "A file with the name Documents/x.docx already exists."}}}),
    );
    let e = create_document(&folder(host, "", ""), "word", "x")
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "A file with the name Documents/x.docx already exists."
    );

    // Not a type SharePoint makes, and names it refuses.
    assert!(
        create_document(&folder(host, "", ""), "text", "x")
            .await
            .is_err()
    );
    assert!(
        create_document(&folder(host, "", ""), "word", "a/b")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn text_files_and_links_are_added_to_the_folder() {
    let host = "ostd-create-add.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let top = format!(
        "https://{host}/sites/T/_api/web/lists(guid'1725e7c5')/RootFolder/Files/AddUsingPath(DecodedUrl=@a1,overwrite=@a2)"
    );
    server.json(
        "POST",
        &top,
        200,
        json!({"d": {"ServerRelativeUrl": "/sites/T/Shared Documents/notes.txt"}}),
    );
    let url = add_file(&folder(host, "", ""), "notes.txt", Vec::new())
        .await
        .unwrap();
    assert_eq!(
        url,
        format!("https://{host}/sites/T/Shared Documents/notes.txt")
    );
    let r = &server.requests_to(&top)[0];
    assert_eq!(r.query("@a1").as_deref(), Some("'notes.txt'"));
    assert_eq!(r.query("@a2").as_deref(), Some("false"));
    assert_eq!(r.text(), "");

    let sub = format!(
        "https://{host}/sites/T/_api/web/GetFolderById('U1')/Files/AddUsingPath(DecodedUrl=@a1,overwrite=@a2)"
    );
    server.on("POST", &sub, |_| {
        Reply::json(
            200,
            json!({"d": {"ServerRelativeUrl": "/sites/T/Shared Documents/C/site.url"}}),
        )
    });
    add_file(
        &folder(host, "U1", "C"),
        "site.url",
        internet_shortcut("https://example.com").into_bytes(),
    )
    .await
    .unwrap();
    let r = &server.requests_to(&sub)[0];
    assert_eq!(
        r.text(),
        "[InternetShortcut]\r\nURL=https://example.com/\r\n"
    );
    assert_eq!(r.header("content-type"), Some("application/octet-stream"));

    server.json(
        "POST",
        &sub,
        400,
        json!({"error": {"message": {"value": "A file with the name site.url already exists."}}}),
    );
    let e = add_file(&folder(host, "U1", "C"), "site.url", Vec::new())
        .await
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "A file with the name site.url already exists."
    );
    assert!(
        add_file(&folder(host, "U1", "C"), "a:b.txt", Vec::new())
            .await
            .is_err()
    );
}

/// What SharePoint says about a name names the file. Whoever typed it reads
/// that; the log gets the status and error code.
#[tokio::test]
async fn a_new_file_that_is_refused_is_logged_without_its_name() {
    const WORDS: &str = "Avery Example made Quarter plan.docx already.";
    let host = "ostd-create-words.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        &format!("https://{host}/"),
        400,
        json!({"error": {"code": "-2130575257, Microsoft.SharePoint.SPException",
            "message": {"lang": "en-US", "value": WORDS}}}),
    );
    let at = folder(host, "U1", "C");
    let made = create_document(&at, "word", "Quarter plan").await;
    let added = add_file(&at, "Quarter plan.txt", Vec::new()).await;
    for e in [made.unwrap_err(), added.unwrap_err()] {
        assert_eq!(e.to_string(), WORDS);
        let logged = "SharePoint 400 Bad Request: -2130575257, Microsoft.SharePoint.SPException";
        assert_eq!(crate::api::client::log_error(&e, 400), logged);
        assert_eq!(crate::api::client::error_detail(&e, 400), logged);
    }
    // An answer without words of its own.
    server.json("POST", &format!("https://{host}/"), 502, json!({}));
    let e = add_file(&at, "x.txt", Vec::new()).await.unwrap_err();
    assert_eq!(e.to_string(), "The file wasn't created (HTTP 502)");
}
