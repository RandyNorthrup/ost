// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Network tests for Shared ▸ With you, By you and People.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const HOST: &str = "https://ostcovb-my.sharepoint.com";
const T2: &str = "9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5";
const T3: &str = "01c4860d-0000-4000-8000-000000000003";

/// A work account whose sign-in name is its own, with SharePoint tokens
/// from the mock; its OneDrive's address.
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
    // Graph's items: one per request, named by its index.
    server.on("POST", &format!("{GRAPH}/$batch"), |req| {
        let answers: Vec<Value> = req.json()["requests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                json!({ "id": r["id"], "status": 200, "body": {
                    "id": format!("G-{}", r["url"].as_str().unwrap().split("/items/").nth(1).unwrap_or_default().split('/').next().unwrap_or_default()),
                    "name": "graph", "file": {}, "webUrl": "https://graph-web/x" } })
            })
            .collect();
        Reply::json(200, json!({ "responses": answers }))
    });
    (server.sign_in_with(c), personal)
}

/// A file shared with you by `by` (`(id, name, smtp)`) at `when`.
fn shared(
    key: &str,
    item: &str,
    name: &str,
    owner: &str,
    by: (&str, &str, &str),
    when: &str,
) -> Value {
    let site = format!("{HOST}/personal/{}", owner.replace(['@', '.'], "_"));
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    json!({ "file": {
        "Id": key, "FileName": name, "FileExtension": ext, "FileOwner": owner,
        "SharePointOnlineFacetStatus": "Present",
        "SharePointItem": { "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
                            "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": format!("{key}-cd62-416f-b275-829111b2ccd7"),
                            "ListItemId": item, "SitePath": site, "FileUrl": format!("{site}/Documents/{name}"),
                            "ContentClass": "STS_ListItem_MySiteDocumentLibrary" },
        "Visualization": { "Title": stem, "Type": "Word", "ContainerTitle": by.1 },
        "UserRelationship": { "LastSharedById": by.0, "LastSharedDateTime": when },
        "ItemProperties": { "Shared": { "LastSharedWithMailboxOwnerDateTime": when,
                                        "LastSharedWithMailboxOwnerByDisplayName": by.1,
                                        "LastSharedWithMailboxOwnerBySmtp": by.2 } } } })
}

fn t2() -> (&'static str, &'static str, &'static str) {
    (T2, "OST Test 2", "t2@example.test")
}

fn t3() -> (&'static str, &'static str, &'static str) {
    (T3, "OST Test 3", "t3@example.test")
}

#[tokio::test]
async fn with_you_reads_onedrives_four_lists_and_graphs_items() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "shared-withyou");
    let api = format!("{personal}/_api/sp.SharedWithMeItemCollection");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        json!({ "value": json!({ "files": [
            shared("0a", "1", "a.docx", "t2@example.test", t2(), "2026-11-20T10:00:00Z"),
        ] }).to_string() }),
    );
    let mut ext = shared(
        "0b",
        "2",
        "partner.docx",
        "x@partner.test",
        ("", "Partner", "x@partner.test"),
        "2026-11-22T10:00:00Z",
    );
    ext["file"]["Visualization"]["Type"] = json!("Word");
    server.json(
        "GET",
        &format!("{api}.GetSharedWithMeExternalItems?top=100"),
        200,
        json!({ "value": [ext] }),
    );
    let hidden = shared(
        "0c",
        "3",
        "hidden.docx",
        "t3@example.test",
        t3(),
        "2026-11-23T10:00:00Z",
    );
    server.json(
        "GET",
        &format!("{api}.GetSharedWithMeExternalItems?hidden=true"),
        200,
        json!({ "value": [hidden] }),
    );
    let mut folder = shared(
        "0d",
        "4",
        "Plans",
        "t3@example.test",
        t3(),
        "2026-11-21T10:00:00Z",
    );
    folder["file"]["Visualization"]["Type"] = json!("Folder");
    server.json(
        "GET",
        &format!("{api}.GetSharedWithMeItems"),
        200,
        json!({ "d": { "GetSharedWithMeItems": json!([folder]).to_string() } }),
    );
    let (rows, hidden_rows) = with_you_and_hidden(&client).await.unwrap();
    assert_eq!(
        rows.iter()
            .map(|(f, _)| f.file.name.as_str())
            .collect::<Vec<_>>(),
        ["partner.docx", "Plans", "a.docx"]
    );
    assert_eq!(
        hidden_rows
            .iter()
            .map(|(f, _)| f.file.name.as_str())
            .collect::<Vec<_>>(),
        ["hidden.docx"]
    );
    // Each row has Graph's item, with the service's name.
    let (f, it) = &rows[2];
    assert_eq!(it.id, "G-1");
    assert_eq!(it.name, "a.docx");
    assert_eq!(f.by.name, "OST Test 2");
    assert_eq!(f.file.location, "OST Test 2's Files");

    let asked = server.requests_to(&format!("{personal}/_api/"));
    assert_eq!(asked.len(), 4);
    assert!(
        asked
            .iter()
            .all(|r| r.header("accept") == Some("application/json")
                && r.header("authorization") == Some("Bearer test-sp"))
    );
    let folders = server.requests_to(&format!("{api}.GetSharedWithMeItems"));
    assert_eq!(folders[0].query("top").as_deref(), Some("500"));
    assert_eq!(folders[0].query("fileType").as_deref(), Some("'folder'"));

    let only = with_you_rows(&client).await.unwrap();
    assert_eq!(only.len(), 3);
}

#[tokio::test]
async fn only_the_recent_service_must_answer() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "shared-partial");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        json!({ "value": json!({ "files": [
            shared("1a", "1", "a.docx", "t2@example.test", t2(), "2026-11-20T10:00:00Z"),
        ] }).to_string() }),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.SharedWithMeItemCollection"),
        500,
        json!({ "error": "x" }),
    );
    let (entries, site) = fetch_entries(&client).await.unwrap();
    assert_eq!(site, personal);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        server
            .requests_to(&format!("{personal}/_api/sp.SharedWithMeItemCollection"))
            .len(),
        3
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        500,
        json!({}),
    );
    assert!(fetch_entries(&client).await.is_err());
    assert!(people_rows(&client).await.is_err());
}

#[tokio::test]
async fn people_come_in_your_collaborators_order_with_their_files_items() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "shared-people");
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        json!({ "value": json!({ "files": [
            shared("2a", "1", "a.docx", "t2@example.test", t2(), "2026-11-20T10:00:00Z"),
            shared("2b", "2", "b.docx", "t3@example.test", t3(), "2026-11-24T10:00:00Z"),
            shared("2c", "3", "c.docx", "t3@example.test", t3(), "2026-11-23T10:00:00Z"),
        ] }).to_string() }),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.PeopleCollection.GetCollaboratorsAsStream"),
        200,
        json!({ "Groups": [{ "Suggestions": [ { "Id": format!("{}@x", T2.to_uppercase()) }, { "Id": format!("{T3}@x") }, { "Id": "@x" } ] }] }),
    );
    let people = people_rows(&client).await.unwrap();
    assert_eq!(
        people
            .iter()
            .map(|(p, _, _)| p.name.as_str())
            .collect::<Vec<_>>(),
        ["OST Test 2", "OST Test 3"]
    );
    let (p3, files, items) = &people[1];
    assert_eq!(p3.smtp, "t3@example.test");
    assert_eq!(
        files
            .iter()
            .map(|(f, it)| (f.file.name.as_str(), it.id.as_str()))
            .collect::<Vec<_>>(),
        [("b.docx", "G-2"), ("c.docx", "G-3")]
    );
    assert_eq!(items.len(), 2);
    // Each file was asked about once.
    let batch = server.requests_to(&format!("{GRAPH}/$batch"));
    let asked: usize = batch
        .iter()
        .map(|b| b.json()["requests"].as_array().unwrap().len())
        .sum();
    assert_eq!(asked, 3);
    let collab = server.requests_to(&format!("{personal}/_api/sp.PeopleCollection"));
    assert_eq!(collab[0].query("top").as_deref(), Some("100"));

    // Without collaborators, People orders by the newest share.
    server.json(
        "GET",
        &format!("{personal}/_api/sp.PeopleCollection.GetCollaboratorsAsStream"),
        500,
        json!({}),
    );
    assert!(collaborator_ids(&personal).await.is_empty());
    let people = people_rows(&client).await.unwrap();
    assert_eq!(people[0].0.name, "OST Test 3");
}

#[tokio::test]
async fn by_you_lists_onedrives_shared_items() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "shared-byyou");
    let item = |unique: &str,
                leaf: &str,
                ext: &str,
                container: bool,
                site: &str,
                list_item: Value| {
        json!({ "UniqueId": unique, "FileLeafRef": leaf, "Extension": ext, "IsContainer": container,
                "SiteUrl": site, "FileRef": format!("/personal/x/Documents/{leaf}"), "Modified": "2026-11-20T10:00:00Z",
                "Editor": { "name": "OST Test 2" }, "Author": { "name": "Test User" },
                "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
                "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "ListItemId": list_item })
    };
    server.json(
        "GET",
        &format!("{personal}/_api/web/onedriveshareditems"),
        200,
        json!({ "d": { "results": [
            item("u1", "Plan.DOCX", "docx", false, &format!("{personal}/"), json!(7)),
            item("u2", "Folder.v1", "", true, &format!("{HOST}/sites/T"), json!("8")),
            item("", "skipped.txt", "txt", false, &personal, json!(9)),
            item("u3", "odd.name", "txt", false, &personal, json!("x")),
        ] } }),
    );
    let rows = by_you_rows(&client).await.unwrap();
    assert_eq!(rows.len(), 3);
    let (plan, it) = &rows[0];
    assert_eq!(plan.title, "Plan");
    assert_eq!(plan.kind, "docx");
    assert_eq!(plan.location, "My Files");
    assert_eq!(plan.modified_by, "OST Test 2");
    assert_eq!(plan.owner, "Test User");
    assert_eq!(plan.list_item_id, "7");
    assert_eq!(
        plan.web_url,
        format!("{HOST}/personal/x/Documents/Plan.DOCX")
    );
    assert_eq!(it.id, "G-7");
    let (folder, _) = &rows[1];
    assert!(folder.folder);
    assert_eq!(folder.vis_type, "Folder");
    assert_eq!(folder.title, "Folder.v1");
    assert_eq!(folder.location, "");
    // A list item id that isn't a number: no Graph item, the row's own.
    let (odd, it) = &rows[2];
    assert_eq!(odd.title, "odd.name");
    assert_eq!(it.id, "u3");
    let sent = server.requests_to(&format!("{personal}/_api/web/onedriveshareditems"));
    assert_eq!(sent[0].query("$top").as_deref(), Some("1000"));
    assert_eq!(
        sent[0].header("accept"),
        Some("application/json;odata=verbose")
    );
    let at = |s: &str| crate::clock::local(crate::clock::parse_instant(s).unwrap());
    let v = by_you_row(plan, it, &at("2026-11-25T10:00:00Z"));
    assert_eq!(v["title"], "Plan");
    assert_eq!(v["location"], "My Files");
    assert_eq!(v["modified_by"], "OST Test 2");

    // Its value list too.
    let plain = by_you(
        &json!({ "value": [item("u9", "n.txt", "txt", false, "https://elsewhere.sharepoint.com/sites/A", json!(1))] }),
        &personal,
    );
    assert_eq!(plain[0].location, "");
    server.json(
        "GET",
        &format!("{personal}/_api/web/onedriveshareditems"),
        403,
        json!({}),
    );
    let e = by_you_rows(&client).await.unwrap_err();
    assert!(format!("{e:#}").starts_with("Shared by you"));
}

#[test]
fn rows_without_a_share_time_and_pages_by_address() {
    let at = |s: &str| crate::clock::local(crate::clock::parse_instant(s).unwrap());
    let now = at("2026-11-25T10:00:00Z");
    let e = shared("3a", "1", "a.docx", "t2@example.test", t2(), "");
    let f = parse(&e, "");
    let v = row(&f, &recent_files::drive_item(&f.file, None), &now);
    assert_eq!(v["modified_text"], "");
    assert_eq!(v["modified_title"], "");
    assert!(v.get("shared_day").is_none());
    // An entry without SharePoint's ids or a substrate id isn't listed.
    let mut bare = shared(
        "3b",
        "1",
        "b.docx",
        "t2@example.test",
        t2(),
        "2026-11-20T10:00:00Z",
    );
    bare["file"]["SharePointItem"] = json!({});
    assert_eq!(left_out(&bare), Some("UnsupportedFileType"));
    // Who shared it: by address when there is no id, else the last share.
    let mut g = shared(
        "3c",
        "1",
        "c.docx",
        "t2@example.test",
        t2(),
        "2026-11-20T10:00:00Z",
    );
    g["file"]["AllExtensions"]["SharingHistory"]["Instances"] = json!([
        { "SharedByAadId": T3, "SharedByDisplayName": "OST Test 3", "SharedBySmtp": "T3@EXAMPLE.TEST", "SharedByTime": "2026-11-18T10:00:00Z" }]);
    let f = parse(&g, "");
    assert_eq!(
        shared_by(&f, "", "t3@example.test"),
        ("2026-11-18T10:00:00Z".to_string(), "OST Test 3".to_string())
    );
    assert_eq!(
        shared_by(&f, "", ""),
        ("2026-11-20T10:00:00Z".to_string(), "OST Test 2".to_string())
    );
    assert_eq!(
        shared_by(&f, "nobody", ""),
        ("2026-11-20T10:00:00Z".to_string(), "OST Test 2".to_string())
    );
    // Signed in as no one: every shared file is yours to see.
    let entries = vec![g.clone()];
    assert_eq!(with_you(&entries, "", &Me::default()).len(), 1);
    // The owner is the creator, then the file's owner, then the author.
    let mut x = g["file"].clone();
    x["CreationInfo"]["User"]["Upn"] = json!("creator@example.test");
    assert_eq!(owner_upn(&x), "creator@example.test");
    let mut y = json!({ "ItemProperties": { "Default": { "AuthorOWSUSER": "a|OST|i:0#.f|membership| author@example.test " } } });
    assert_eq!(owner_upn(&y), "author@example.test");
    y["FileOwner"] = json!("owner@example.test");
    assert_eq!(owner_upn(&y), "owner@example.test");
    // Shared-with-you replies in both shapes.
    assert_eq!(list_entries(&json!({ "value": "not json" })).len(), 0);
    assert_eq!(list_entries(&json!({ "value": [1, 2] })).len(), 2);
}

#[tokio::test]
async fn me_is_the_signed_in_account() {
    let server = MockServer::start();
    let client = server.sign_in();
    let m = me(&client);
    assert_eq!(m.id, ME_OID);
    assert_eq!(m.upn, "test.user@example.test");
}

/// A list that goes on without one of its answers says so in the log, by
/// SharePoint's status and error code: its words can name files and people.
#[tokio::test]
async fn a_list_without_an_answer_is_logged_without_sharepoints_words() {
    let server = MockServer::start();
    let (client, personal) = sign_in(&server, "shared-log");
    for method in ["GET", "POST"] {
        server.json(
            method,
            &format!("{personal}/_api/"),
            403,
            json!({ "error": { "code": "accessDenied",
                "message": "Avery Example may not open Quarter plan.docx" } }),
        );
    }
    // (What each list can't do without.)
    server.json(
        "GET",
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync"),
        200,
        json!({ "value": json!({ "files": [] }).to_string() }),
    );
    server.json(
        "GET",
        &format!("{personal}/_api/sp.QuickAccessItemCollection.GetQuickAccessItems"),
        200,
        json!({ "d": { "GetQuickAccessItems": json!({ "RecentDocumentLibraries": "[]" }).to_string() } }),
    );
    let (log, _guard) = crate::test_support::log_lines();
    recent_files::fetch_home_reply(&client).await.unwrap();
    fetch_entries(&client).await.unwrap();
    assert!(collaborator_ids(&personal).await.is_empty());
    let libraries = crate::api::quick_access::items(&client).await.unwrap();
    assert!(libraries.is_empty(), "{libraries:?}");
    let log = log.text();
    for list in [
        "Recent files (top)",
        "Shared with you",
        "Collaborators",
        "Quick access pins",
    ] {
        let line = format!("{list}: SharePoint 403 Forbidden: accessDenied");
        assert!(log.contains(&line), "{line} isn't in {log}");
    }
    for word in ["Avery", "Quarter"] {
        assert!(!log.contains(word), "{log}");
    }
}
