// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A channel's file upload against the local test server
//! (docs/testing/coverage.md).

use super::*;
use crate::test_support::{MockServer, Reply};

fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600}),
    );
}

const ID: &str = "36491915-1657-4dfd-a287-93966547014c";

fn target_on(host: &str) -> Target {
    Target {
        site_url: format!("https://{host}/sites/T"),
        folder: "/sites/T/Shared Documents/C".into(),
    }
}

fn made(name: &str) -> Value {
    json!({"UniqueId": format!("{{{}}}", ID.to_uppercase()), "Name": name,
        "ServerRelativeUrl": format!("/sites/T/Shared Documents/C/{name}")})
}

/// The upload's routes on `host`: the stub answers `stub`, the steps
/// succeed (FinishUpload with the file).
fn routes(server: &MockServer, host: &str, stub: Vec<Reply>) -> (String, String) {
    let web = format!("https://{host}/sites/T/_api/web/");
    let add = format!("{web}GetFolderByServerRelativeUrl(@v)/Files/addStub(@fn)");
    server.sequence("POST", &add, stub);
    let file = format!("{web}GetFileById('{ID}')/");
    server.json(
        "POST",
        &format!("{file}StartUpload"),
        200,
        json!({"StartUpload": "0"}),
    );
    server.json("POST", &format!("{file}ContinueUpload"), 200, json!({}));
    server.json("POST", &format!("{file}FinishUpload"), 200, made("a.txt"));
    (add, file)
}

/// The upload id in a step's address.
fn upload_id(url: &str) -> String {
    url.split("uploadId=guid'")
        .nth(1)
        .and_then(|r| r.split('\'').next())
        .unwrap_or_default()
        .to_string()
}

#[tokio::test]
async fn a_small_file_is_stubbed_started_and_finished() {
    let host = "ostd-chan-small.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let (add, file) = routes(&server, host, vec![Reply::json(201, made("a.txt"))]);
    let got = upload(&target_on(host), "a.txt", b"hello").await.unwrap();
    assert_eq!(
        got,
        Uploaded {
            unique_id: ID.into(),
            name: "a.txt".into(),
            server_relative_url: "/sites/T/Shared Documents/C/a.txt".into(),
        }
    );
    let stub = &server.requests_to(&add)[0];
    assert_eq!(stub.query("@fn").as_deref(), Some("'a.txt'"));
    assert_eq!(
        stub.query("@v").as_deref(),
        Some("'/sites/T/Shared Documents/C'")
    );
    assert_eq!(stub.header("prefer"), Some("manualRedirect"));
    assert_eq!(stub.header("scenario"), Some("ShareUploadFile"));
    assert_eq!(stub.header("scenariotype"), Some("AUO"));
    assert_eq!(stub.header("accept"), Some("application/json"));
    assert_eq!(stub.header("authorization"), Some("Bearer test-sp"));
    assert_eq!(stub.header("content-type"), None);
    let steps = server.requests_to(&file);
    assert_eq!(steps.len(), 2);
    assert!(steps[0].path().contains("/StartUpload(uploadId=guid'"));
    assert_eq!(steps[0].body, b"hello");
    assert_eq!(
        steps[0].header("content-type"),
        Some("application/octet-stream")
    );
    assert_eq!(steps[0].query("@file").as_deref(), Some("'a.txt'"));
    assert!(steps[1].path().ends_with(",fileOffset=5)"));
    assert!(steps[1].path().contains("/FinishUpload("));
    assert!(steps[1].body.is_empty());
    let id = upload_id(&steps[0].url);
    assert_eq!(id.len(), 36);
    assert_eq!(upload_id(&steps[1].url), id);
}

#[tokio::test]
async fn a_big_file_goes_in_chunks() {
    let host = "ostd-chan-big.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let (_, file) = routes(&server, host, vec![Reply::json(201, made("big.bin"))]);
    // FinishUpload names no file: the stub's stands.
    server.json("POST", &format!("{file}FinishUpload"), 200, json!({}));
    let bytes: Vec<u8> = (0..CHUNK + 10).map(|i| (i % 251) as u8).collect();
    let got = upload(&target_on(host), "big.bin", &bytes).await.unwrap();
    assert_eq!(got.name, "big.bin");
    let steps = server.requests_to(&file);
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0].body.len(), CHUNK);
    assert_eq!(steps[0].body[..], bytes[..CHUNK]);
    assert!(steps[1].path().ends_with(&format!(
        "/ContinueUpload(uploadId=guid'{}',fileOffset={CHUNK})",
        upload_id(&steps[0].url)
    )));
    assert_eq!(steps[1].body, &bytes[CHUNK..]);
    assert!(
        steps[2]
            .path()
            .ends_with(&format!(",fileOffset={})", CHUNK + 10))
    );
}

#[tokio::test]
async fn taken_names_are_numbered_until_one_is_free() {
    let host = "ostd-chan-taken.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let taken = Reply::json(
        400,
        json!({"odata.error": {"code": "-2130575257, Microsoft.SharePoint.SPException", "message": {"value": "A file with the name a.txt already exists."}}}),
    );
    let (add, _) = routes(
        &server,
        host,
        vec![taken.clone(), taken, Reply::json(201, made("a 2.txt"))],
    );
    let got = upload(&target_on(host), "a.txt", b"x").await.unwrap();
    // (FinishUpload's answer names the file.)
    assert_eq!(got.name, "a.txt");
    assert_eq!(
        server
            .requests_to(&add)
            .iter()
            .map(|r| r.query("@fn").unwrap())
            .collect::<Vec<_>>(),
        ["'a.txt'", "'a 1.txt'", "'a 2.txt'"]
    );
}

#[tokio::test]
async fn a_missing_folder_is_made_once() {
    let host = "ostd-chan-folder.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let folder = format!("https://{host}/sites/T/_api/web/folders/AddUsingPath");
    server.json("POST", &folder, 201, json!({}));
    let gone = Reply::json(
        500,
        json!({"odata.error": {"code": "-2147024894, System.IO.DirectoryNotFoundException", "message": {"value": "Not found"}}}),
    );
    let (add, _) = routes(&server, host, vec![gone, Reply::json(201, made("a.txt"))]);
    upload(&target_on(host), "a.txt", b"x").await.unwrap();
    assert_eq!(server.requests_to(&add).len(), 2);
    let f = server.requests_to(&folder);
    assert_eq!(f.len(), 1);
    assert_eq!(
        f[0].query("@a1").as_deref(),
        Some("'/sites/T/Shared Documents/C'")
    );
    assert_eq!(f[0].query("@a2").as_deref(), Some("false"));

    // Still missing after making it: the stub's error.
    let (add, _) = routes(&server, host, vec![Reply::status(404)]);
    assert_eq!(
        upload(&target_on(host), "a.txt", b"x")
            .await
            .unwrap_err()
            .to_string(),
        "Making the file: SharePoint 404"
    );
    assert_eq!(server.requests_to(&add).len(), 4);

    // The folder can't be made.
    server.json(
        "POST",
        &folder,
        403,
        json!({"error": {"code": "x", "message": {"value": "Access denied."}}}),
    );
    assert_eq!(
        upload(&target_on(host), "a.txt", b"x")
            .await
            .unwrap_err()
            .to_string(),
        "Making the channel's folder: SharePoint 403: Access denied."
    );
}

#[tokio::test]
async fn a_failed_upload_deletes_its_stub() {
    let host = "ostd-chan-fail.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let (_, file) = routes(&server, host, vec![Reply::json(201, made("a.txt"))]);
    server.json(
        "POST",
        &format!("{file}StartUpload"),
        500,
        json!({"odata.error": {"message": {"value": "Disk full"}}}),
    );
    let gone = format!("https://{host}/sites/T/_api/web/GetFileById('{ID}')");
    server.on("DELETE", &gone, |_| Reply::status(200));
    assert_eq!(
        upload(&target_on(host), "a.txt", b"x")
            .await
            .unwrap_err()
            .to_string(),
        "Uploading: SharePoint 500: Disk full"
    );
    let d = server
        .requests_to(&gone)
        .into_iter()
        .filter(|r| r.method == "DELETE")
        .collect::<Vec<_>>();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].header("if-match"), Some("*"));
    assert_eq!(
        d[0].path(),
        format!("/sites/T/_api/web/GetFileById('{ID}')")
    );

    // A stub SharePoint doesn't name: no upload at all.
    let (_, file) = routes(
        &server,
        host,
        vec![Reply::json(201, json!({"Name": "a.txt"}))],
    );
    let before = server.requests_to(&file).len();
    assert_eq!(
        upload(&target_on(host), "a.txt", b"x")
            .await
            .unwrap_err()
            .to_string(),
        "SharePoint didn't name the new file"
    );
    assert_eq!(server.requests_to(&file).len(), before);

    // Not a SharePoint site: refused before any request.
    let n = server.requests().len();
    let elsewhere = Target {
        site_url: "https://example.com/sites/T".into(),
        folder: "/sites/T/x".into(),
    };
    assert!(upload(&elsewhere, "a.txt", b"x").await.is_err());
    assert_eq!(server.requests().len(), n);
}

const CHANNEL: &str = "19:ostdchannel@thread.tacv2";

fn thread_route(server: &MockServer, folder: Value) {
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/threads/19%3Aostdchannel%40thread.tacv2",
        200,
        json!({"properties": {"channelDocsFolderRelativeUrl": folder}}),
    );
}

#[tokio::test]
async fn a_channels_folder_is_its_threads() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/sites/root",
        200,
        json!({"siteCollection": {"hostname": "ostd-tenant.sharepoint.com"}}),
    );
    // (The tenant's host is kept for the session: another test may have
    // set it first.)
    let host = super::super::app_host::sharepoint_host(&client).await;
    thread_route(&server, json!("/sites/OSTTestTeam/Shared Documents/C/"));
    let t = target(&client, CHANNEL).await.unwrap();
    assert_eq!(
        t,
        Target {
            site_url: format!("https://{host}/sites/OSTTestTeam"),
            folder: "/sites/OSTTestTeam/Shared Documents/C".into(),
        }
    );
    let asked = &server.requests_to("https://amer.ng.msg.teams.microsoft.com/v1/threads/")[0];
    assert_eq!(asked.query("view").as_deref(), Some("msnp24Equivalent"));
    assert_eq!(
        asked.header("authentication"),
        Some("skypetoken=test-skype")
    );

    thread_route(&server, Value::Null);
    assert_eq!(
        target(&client, CHANNEL).await.unwrap_err().to_string(),
        "The channel has no files folder yet"
    );
    thread_route(&server, json!("/personal/a/Documents"));
    assert_eq!(
        target(&client, CHANNEL).await.unwrap_err().to_string(),
        "The channel's files folder"
    );
    assert!(target(&client, "not a channel").await.is_err());
}

#[tokio::test]
async fn a_file_sent_in_a_channel_gets_teams_record() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/sites/root",
        200,
        json!({"siteCollection": {"hostname": "ostd-tenant.sharepoint.com"}}),
    );
    let host = super::super::app_host::sharepoint_host(&client).await;
    thread_route(&server, json!("/sites/T/Shared Documents/C"));
    routes(&server, &host, vec![Reply::json(201, made("a.txt"))]);
    let r = upload_for_channel(&client, CHANNEL, "a.txt", b"hi")
        .await
        .unwrap();
    assert_eq!(
        r,
        record(
            &host,
            &format!("https://{host}/sites/T"),
            &Uploaded {
                unique_id: ID.into(),
                name: "a.txt".into(),
                server_relative_url: "/sites/T/Shared Documents/C/a.txt".into(),
            }
        )
    );
    assert_eq!(
        r["fileInfo"]["fileUrl"],
        format!("https://{host}/sites/T/Shared Documents/C/a.txt")
    );

    // The thread can't be read: nothing is uploaded.
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/threads/",
        500,
        json!({}),
    );
    let n = server.requests_to(&format!("https://{host}/")).len();
    assert!(
        upload_for_channel(&client, CHANNEL, "b.txt", b"x")
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(&format!("https://{host}/")).len(), n);
}
