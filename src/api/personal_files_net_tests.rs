// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Network tests for a personal account's chat files (Teams free).

use super::*;
use crate::test_support::{MockServer, Reply};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";
const AMS: &str = "https://us-api.asm.skype.com";
const ITEM: &str = "77AC230600C33285!s2b4515818ef1451ebdb724b8751bad5a";
const LINK: &str = "https://1drv.ms/t/c/77ac230600c33285/IQCB";

/// A personal account (Teams free) signed in with every token current;
/// `cid` keeps each test's account its own.
fn personal(server: &MockServer, cid: &str) -> TeamsClient {
    let mut c = crate::test_support::signed_in_config();
    c.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: format!("8:live:.cid.{cid}"),
        object_id: format!("00000000-0000-0000-{cid}"),
        tenant_id: None,
        display_name: Some("Test Personal".into()),
        upn: Some(format!("{cid}@outlook.test")),
    });
    server.sign_in_with(c)
}

/// An upload as the message box asks for it: under the file's own name.
async fn upload(client: &TeamsClient, chat_id: &str, path: &Path) -> Result<Value> {
    super::super::files::upload_for_chat(client, chat_id, path).await
}

/// A new, empty folder of this test's own under the temp folder.
fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ost-test-pfiles-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Graph's reply to an upload into the chat files (OST TASK-0300).
fn uploaded(name: &str) -> Value {
    json!({
        "id": ITEM,
        "name": name,
        "webUrl": "https://onedrive.live.com?cid=77ac230600c33285",
        "parentReference": { "driveType": "personal", "driveId": "77ac230600c33285", "path": "/drive/root:/Microsoft Teams Chat Files" },
        "sharepointIds": { "listItemUniqueId": "2B451581-8ef1-451e-bdb7-24b8751bad5a",
            "siteUrl": "https://my.microsoftpersonalcontent.com/personal/77ac230600c33285" }
    })
}

/// The answers every personal upload asks for: the drive (for
/// `personalFileSite`), the property, the upload and the link.
fn mock_upload(server: &MockServer, name: &str) {
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        200,
        json!({ "id": "77ac230600c33285" }),
    );
    server.json(
        "PUT",
        &format!("{CHAT}/v1/users/ME/properties"),
        200,
        json!({}),
    );
    server.json(
        "PUT",
        &format!("{GRAPH}/me/drive/root:/"),
        201,
        uploaded(name),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/drive/items/"),
        200,
        json!({ "link": { "webUrl": LINK }, "shareId": "u!aHR0" }),
    );
}

/// A 64 x 48 PNG's header.
fn png() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend_from_slice(&64u32.to_be_bytes());
    png.extend_from_slice(&48u32.to_be_bytes());
    png.extend_from_slice(&[0; 16]);
    png
}

// A file its sender has opened (a held message's, TASK-1083) is what goes
// up here too, under its path's name, whatever the path leads to by then.
#[tokio::test]
async fn an_open_file_goes_up_whatever_its_path_leads_to_by_then() {
    let dir = scratch("opened");
    let path = dir.join("notes.txt");
    std::fs::write(&path, b"its own").unwrap();
    let file = std::fs::File::open(&path).unwrap();
    std::fs::write(dir.join("secret"), b"another file").unwrap();
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(dir.join("secret"), &path).unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000012");
    mock_upload(&server, "notes.txt");
    super::super::files::upload_opened_for_chat(&client, "19:p1@thread.v2", &path, Some(file))
        .await
        .unwrap();
    let put = server.requests_to(&format!("{GRAPH}/me/drive/root:/"));
    assert!(put[0].path().ends_with("/notes.txt:/content"));
    assert_eq!(put[0].body, b"its own");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_chat_file_is_uploaded_linked_and_recorded_as_teams_free_does() {
    let dir = scratch("upload");
    let path = dir.join("ost-tperF-test-1.txt");
    std::fs::write(&path, b"hello").unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000001");
    mock_upload(&server, "ost-tperF-test-1.txt");
    // Through the chat's own upload, which hands a personal account here.
    let mut recs = [
        super::super::files::upload_for_chat(&client, "19:p1@thread.v2", &path)
            .await
            .unwrap(),
    ];
    // No link before Send (TASK-1373).
    assert_eq!(recs[0]["fileInfo"]["shareUrl"], "");
    assert!(
        server
            .requests_to(&format!("{GRAPH}/drive/items/"))
            .is_empty()
    );
    super::super::files::share_with_chat(&client, "19:p1@thread.v2", &mut recs)
        .await
        .unwrap();
    let [rec] = recs;

    // The drive is named in personalFileSite first.
    let drive = server.requests_to(&format!("{GRAPH}/me/drive"));
    assert_eq!(drive[0].path(), "/v1.0/me/drive");
    let prop = server.requests_to(&format!("{CHAT}/v1/users/ME/properties"));
    assert_eq!(prop.len(), 1);
    assert_eq!(prop[0].query("name").as_deref(), Some("personalFileSite"));
    assert_eq!(
        prop[0].json(),
        json!({ "personalFileSite": "{\"driveId\":\"77ac230600c33285\"}" })
    );
    // Teams free's product headers go with it.
    assert_eq!(prop[0].header("ms-ic3-product"), Some("tfl"));

    let put = server.requests_to(&format!("{GRAPH}/me/drive/root:/"));
    assert_eq!(
        put[0].path(),
        "/v1.0/me/drive/root:/Microsoft%20Teams%20Chat%20Files/ost-tperF-test-1.txt:/content"
    );
    assert_eq!(
        put[0].query("@microsoft.graph.conflictBehavior").as_deref(),
        Some("rename")
    );
    assert_eq!(put[0].query("select").as_deref(), Some("*,sharepointIds"));
    assert_eq!(put[0].body, b"hello");
    let link = server.requests_to(&format!("{GRAPH}/drive/items/"));
    assert_eq!(
        link[0].path(),
        format!("/v1.0/drive/items/{ITEM}/createLink")
    );
    assert_eq!(link[0].json(), json!({ "type": "edit" }));
    // No picture: nothing goes to the media store.
    assert!(server.requests_to(AMS).is_empty());

    assert_eq!(rec["fileInfo"]["shareUrl"], LINK);
    assert_eq!(rec["fileInfo"]["shareId"], "u!aHR0");
    assert_eq!(rec["fileChicletState"]["serviceName"], "p2p");
    assert_eq!(rec["providerData"], "");
    assert_eq!(rec["filePreview"]["previewUrl"], "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_picture_also_goes_to_the_media_store_for_its_preview() {
    let dir = scratch("picture");
    let path = dir.join("photo.png");
    std::fs::write(&path, png()).unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000002");
    mock_upload(&server, "photo.png");
    // The drive can't be read: only logged, the upload goes on.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        500,
        json!({ "error": "x" }),
    );
    server.json(
        "POST",
        &format!("{AMS}/v1/objects/"),
        201,
        json!({ "id": "0-wus-d1-abc" }),
    );
    server.on(
        "PUT",
        &format!("{AMS}/v1/objects/0-wus-d1-abc/content/imgpsh"),
        |_| Reply::status(201),
    );
    let rec = upload(&client, "19:p2@thread.v2", &path).await.unwrap();
    assert!(
        server
            .requests_to(&format!("{CHAT}/v1/users/ME/properties"))
            .is_empty()
    );
    let create = server.requests_to(&format!("{AMS}/v1/objects/"));
    let body = create[0].json();
    assert_eq!(body["type"], "pish/image");
    assert_eq!(body["sharingMode"], "Attached");
    assert_eq!(body["permissions"]["19:p2@thread.v2"], json!(["read"]));
    assert_eq!(
        create[0].header("x-ams-post-sharing-mode"),
        Some("Attached")
    );
    assert_eq!(
        create[0].header("authorization"),
        Some("skype_token test-skype")
    );
    let put = server.requests_to(&format!("{AMS}/v1/objects/0-wus-d1-abc/content/imgpsh"));
    assert_eq!(put[0].body, png());
    assert_eq!(
        rec["filePreview"],
        json!({ "previewUrl": format!("{AMS}/v1/objects/0-wus-d1-abc/views/imgo"),
                "previewHeight": 48, "previewWidth": 64 })
    );

    // The media store refusing it only loses the preview.
    server.json("POST", &format!("{AMS}/v1/objects/"), 500, json!({}));
    let rec = upload(&client, "19:p2@thread.v2", &path).await.unwrap();
    assert_eq!(rec["filePreview"]["previewUrl"], "");
    assert_eq!(rec["fileInfo"]["itemId"], ITEM);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_files_tabs_upload_fails_on_a_taken_name_or_replaces_it() {
    let dir = scratch("conflict");
    let path = dir.join("local.txt");
    std::fs::write(&path, b"data").unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000003");
    mock_upload(&server, "renamed.txt");
    let rec = upload_as(
        &client,
        "19:p3@thread.v2",
        &path,
        Some("renamed.txt"),
        Conflict::Replace,
    )
    .await
    .unwrap();
    let put = server.requests_to(&format!("{GRAPH}/me/drive/root:/"));
    assert_eq!(
        put[0].path(),
        "/v1.0/me/drive/root:/Microsoft%20Teams%20Chat%20Files/renamed.txt:/content"
    );
    assert_eq!(
        put[0].query("@microsoft.graph.conflictBehavior").as_deref(),
        Some("replace")
    );
    // The Files tab's record.
    assert_eq!(rec["fileChicletState"], json!({ "state": "active" }));
    assert!(rec.get("providerData").is_none());
    assert_eq!(rec["fileName"], "renamed.txt");

    // A blank name is the file's own.
    server.json(
        "PUT",
        &format!("{GRAPH}/me/drive/root:/"),
        409,
        json!({ "error": { "code": "nameAlreadyExists" } }),
    );
    let e = upload_as(
        &client,
        "19:p3@thread.v2",
        &path,
        Some("  "),
        Conflict::Fail,
    )
    .await
    .unwrap_err();
    assert!(is_name_taken(&e));
    assert_eq!(e.to_string(), "local.txt already exists");
    let put = server.requests_to(&format!("{GRAPH}/me/drive/root:/"));
    assert!(put[1].path().ends_with("/local.txt:/content"));
    assert_eq!(
        put[1].query("@microsoft.graph.conflictBehavior").as_deref(),
        Some("fail")
    );
    // The compose box's rename: a 409 there is just an error.
    let e = upload(&client, "19:p3@thread.v2", &path).await.unwrap_err();
    assert!(e.downcast_ref::<NameTaken>().is_none());
    assert!(format!("{e:#}").contains("HTTP 409"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_full_onedrive_is_teams_frees_storage_full() {
    let dir = scratch("full");
    let path = dir.join("a.txt");
    std::fs::write(&path, b"a").unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000004");
    mock_upload(&server, "a.txt");
    server.json(
        "PUT",
        &format!("{GRAPH}/me/drive/root:/"),
        507,
        json!({ "error": { "code": "quotaLimitReached" } }),
    );
    let e = upload(&client, "19:p4@thread.v2", &path).await.unwrap_err();
    assert!(is_storage_full(&e));
    assert!(e.downcast_ref::<StorageFull>().is_some());
    assert_eq!(e.to_string(), "Attachment storage is full");
    // Any other failure is passed on as it is.
    server.json("PUT", &format!("{GRAPH}/me/drive/root:/"), 500, json!({}));
    let e = upload(&client, "19:p4@thread.v2", &path).await.unwrap_err();
    assert!(!is_storage_full(&e));
    // An answer without the item's id.
    server.json("PUT", &format!("{GRAPH}/me/drive/root:/"), 200, json!({}));
    let e = upload(&client, "19:p4@thread.v2", &path).await.unwrap_err();
    assert_eq!(e.to_string(), "Upload reply has no id");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_large_file_goes_up_in_a_session_then_its_ids_are_read() {
    let dir = scratch("large");
    let path = dir.join("big.zip");
    let total = 4 * 1024 * 1024 + 7;
    std::fs::write(&path, vec![7u8; total]).unwrap();
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000005");
    mock_upload(&server, "big.zip");
    let session =
        "https://my.microsoftpersonalcontent.com/personal/77ac/_api/v2.0/uploadSession/s1";
    server.json(
        "POST",
        &format!("{GRAPH}/me/drive/root:/"),
        200,
        json!({ "uploadUrl": session }),
    );
    server.json("PUT", session, 201, json!({ "id": "BIG" }));
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/items/BIG?"),
        200,
        uploaded("big.zip"),
    );
    let rec = upload_as(&client, "19:p5@thread.v2", &path, None, Conflict::Fail)
        .await
        .unwrap();
    let post = server.requests_to(&format!("{GRAPH}/me/drive/root:/"));
    assert_eq!(post[0].method, "POST");
    assert_eq!(
        post[0].json(),
        json!({ "item": { "@microsoft.graph.conflictBehavior": "fail" } })
    );
    let chunk = server.requests_to(session);
    assert_eq!(chunk.len(), 1);
    assert_eq!(
        chunk[0].header("content-range"),
        Some(format!("bytes 0-{}/{total}", total - 1).as_str())
    );
    let details = server.requests_to(&format!("{GRAPH}/me/drive/items/BIG?"));
    assert_eq!(
        details[0].query("select").as_deref(),
        Some("*,sharepointIds")
    );
    assert_eq!(rec["fileName"], "big.zip");
    assert_eq!(rec["itemid"], "2b451581-8ef1-451e-bdb7-24b8751bad5a");
    // The session answering without an id.
    server.json("PUT", session, 201, json!({}));
    let e = upload(&client, "19:p5@thread.v2", &path).await.unwrap_err();
    assert_eq!(e.to_string(), "Upload reply has no id");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn uploads_refuse_what_is_not_a_sendable_file() {
    let dir = scratch("refuse");
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000006");
    let e = upload(&client, "19:p6@thread.v2", &dir).await.unwrap_err();
    assert!(e.to_string().starts_with("Not a file"));
    let e = upload(&client, "19:p6@thread.v2", Path::new("/"))
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "File has no name");
    let e = upload(&client, "19:p6@thread.v2", &dir.join("missing"))
        .await
        .unwrap_err();
    assert!(e.to_string().starts_with("Cannot read"));
    let huge = dir.join("huge.bin");
    std::fs::File::create(&huge)
        .unwrap()
        .set_len(super::super::files::MAX_FILE_BYTES + 1)
        .unwrap();
    let e = upload_as(
        &client,
        "19:p6@thread.v2",
        &huge,
        Some("h.bin"),
        Conflict::Rename,
    )
    .await
    .unwrap_err();
    assert_eq!(e.to_string(), "h.bin is larger than 250 MB");
    assert!(server.requests().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_file_site_is_named_once_a_session() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000007");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive"),
        200,
        json!({ "id": "drive-7" }),
    );
    server.json(
        "PUT",
        &format!("{CHAT}/v1/users/ME/properties"),
        200,
        json!({}),
    );
    ensure_file_site(&client).await.unwrap();
    let prop = server.requests_to(&format!("{CHAT}/v1/users/ME/properties"));
    assert_eq!(
        prop[0].json()["personalFileSite"],
        "{\"driveId\":\"drive-7\"}"
    );
    assert_eq!(
        prop[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    assert!(ensure_file_site(&client).await.is_ok());

    // Another account whose drive has no id.
    let other = personal(&server, "fd1a00000008");
    server.json("GET", &format!("{GRAPH}/me/drive"), 200, json!({}));
    let e = ensure_file_site(&other).await.unwrap_err();
    assert_eq!(e.to_string(), "Drive has no id");
}

#[tokio::test]
async fn chat_files_are_looked_up_by_name() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000009");
    let base = format!("{GRAPH}/me/drive/root:/Microsoft%20Teams%20Chat%20Files/");
    server.json(
        "GET",
        &format!("{base}a.txt"),
        200,
        json!({ "id": "A1", "name": "a.txt", "lastModifiedDateTime": "2026-11-29T23:26:15Z",
                "lastModifiedBy": { "user": { "displayName": "OST Personal 2" } },
                "sharepointIds": { "listItemUniqueId": "E0F601F2-1A3C-42EE-BA1E-670464D25A81" } }),
    );
    server.json(
        "GET",
        &format!("{base}a%201.txt"),
        200,
        json!({ "id": "A2" }),
    );
    server.json("GET", &format!("{base}boom.txt"), 500, json!({}));
    assert!(chat_file_exists(&client, "a.txt").await.unwrap());
    // Unknown names are 404 (no route).
    assert!(!chat_file_exists(&client, "free.txt").await.unwrap());
    assert!(chat_file_exists(&client, "boom.txt").await.is_err());
    let sent = server.requests_to(&format!("{base}a.txt"));
    assert_eq!(sent[0].query("select").as_deref(), Some("id"));

    let older = older_chat_file(&client, "a.txt").await.unwrap().unwrap();
    assert_eq!(older.id, "A1");
    assert_eq!(older.unique_id, "e0f601f2-1a3c-42ee-ba1e-670464d25a81");
    assert_eq!(older.modified_by, "OST Personal 2");
    assert_eq!(older_chat_file(&client, "free.txt").await.unwrap(), None);
    assert!(older_chat_file(&client, "boom.txt").await.is_err());
    let asked = server.requests_to(&format!("{base}a.txt"));
    assert_eq!(
        asked.last().unwrap().query("select").as_deref(),
        Some("id,name,sharepointIds,lastModifiedDateTime,lastModifiedBy")
    );

    // "a 1.txt" is taken: the compose box's copy is "a 2.txt".
    assert_eq!(upload_copy_name(&client, "a.txt").await.unwrap(), "a 2.txt");
    server.json("GET", &base, 503, json!({}));
    assert!(upload_copy_name(&client, "x.txt").await.is_err());
}

#[tokio::test]
async fn every_name_taken_keeps_the_name() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000a");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/root:/"),
        200,
        json!({ "id": "x" }),
    );
    assert_eq!(upload_copy_name(&client, "t.txt").await.unwrap(), "t.txt");
    assert_eq!(server.requests().len(), 50);
}

#[tokio::test]
async fn reshare_and_cloud_records_link_the_picked_file() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000b");
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/items/OLD?"),
        200,
        uploaded("old.txt"),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/drive/items/"),
        200,
        json!({ "link": { "webUrl": LINK }, "shareId": "u!s" }),
    );
    let r = reshare_record(&client, "OLD").await.unwrap();
    let link = server.requests_to(&format!("{GRAPH}/drive/items/"));
    // The link is made on the SharePoint id, as Teams does.
    assert_eq!(
        link[0].path(),
        "/v1.0/drive/items/2b451581-8ef1-451e-bdb7-24b8751bad5a/createLink"
    );
    assert_eq!(
        r["fileInfo"]["itemId"],
        "2b451581-8ef1-451e-bdb7-24b8751bad5a"
    );
    assert_eq!(r["sharepointIds"], Value::Null);
    assert_eq!(r["fileInfo"]["shareUrl"], LINK);
    // Without one, on the item's own id.
    let mut bare = uploaded("bare.txt");
    bare["sharepointIds"] = json!({ "listItemUniqueId": "" });
    server.json("GET", &format!("{GRAPH}/me/drive/items/BARE?"), 200, bare);
    reshare_record(&client, "BARE").await.unwrap();
    assert_eq!(
        server.requests_to(&format!("{GRAPH}/drive/items/"))[1].path(),
        "/v1.0/drive/items/BARE/createLink"
    );

    // Attach cloud files: your own item, or one on another drive.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/items/MINE?"),
        200,
        uploaded("mine.docx"),
    );
    server.json(
        "POST",
        &format!("{GRAPH}/me/drive/items/MINE/createLink"),
        200,
        json!({ "link": { "webUrl": "https://1drv.ms/w/c/x/mine" }, "shareId": "u!m" }),
    );
    let r = cloud_record(&client, "", "MINE").await.unwrap();
    assert_eq!(r["state"], "reference");
    assert_eq!(r["fileInfo"]["shareUrl"], "https://1drv.ms/w/c/x/mine");
    assert_eq!(r["fileChicletState"]["serviceName"], "p2p");
    let mut theirs = uploaded("theirs.docx");
    theirs["webDavUrl"] = json!("https://d.docs.live.net/abc/theirs.docx");
    server.json("GET", &format!("{GRAPH}/drives/D1/items/T1?"), 200, theirs);
    server.json(
        "POST",
        &format!("{GRAPH}/drives/D1/items/T1/createLink"),
        200,
        json!({ "link": { "webUrl": "https://1drv.ms/w/c/x/theirs" } }),
    );
    let r = cloud_record_as(&client, "D1", "T1", true).await.unwrap();
    assert_eq!(r["objectUrl"], "https://d.docs.live.net/abc/theirs.docx");
    assert_eq!(r["fileInfo"]["shareId"], "");
    assert_eq!(r["fileChicletState"]["serviceName"], Value::Null);
    let asked = server.requests_to(&format!("{GRAPH}/drives/D1/items/T1?"));
    assert_eq!(asked[0].query("select").as_deref(), Some("*,sharepointIds"));

    // A link reply without its address.
    server.json(
        "POST",
        &format!("{GRAPH}/drives/D1/items/T1/createLink"),
        200,
        json!({}),
    );
    let e = cloud_record(&client, "D1", "T1").await.unwrap_err();
    assert_eq!(e.to_string(), "No link");
}

fn search_hit(i: usize) -> Value {
    json!({ "MessageId": i.to_string(), "CreationDate": format!("2026-11-28T06:{:02}:00Z", i % 60),
            "SenderDisplayName": "OST Personal 1", "From": "8:live:.cid.1",
            "MetadataList": [{ "MetadataType": "files", "MetadataPropertyList": [
                { "Key": "fileName", "Value": format!("f{i}.txt") }] }] })
}

#[tokio::test]
async fn the_files_tab_reads_the_message_search_page_by_page() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000c");
    server.sequence(
        "POST",
        MESSAGE_SEARCH,
        vec![
            Reply::json(200, Value::Array((0..50).map(search_hit).collect())),
            Reply::json(200, json!([search_hit(50)])),
        ],
    );
    let files = chat_files(&client, "19:tab@thread.v2").await.unwrap();
    assert_eq!(files.len(), 51);
    assert_eq!(files[0].name, "f0.txt");
    assert_eq!(files[0].file_type, "txt");
    assert_eq!(files[50].message_id, "50");
    let sent = server.requests_to(MESSAGE_SEARCH);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
    assert_eq!(sent[0].json(), files_query("19:tab@thread.v2", 0, 50));
    assert_eq!(sent[1].json()["OPTION"]["RESULTBASE"], 50);

    // The service failing is an error (not throttled: asked once).
    server.json("POST", MESSAGE_SEARCH, 500, json!({}));
    assert!(chat_files(&client, "19:tab@thread.v2").await.is_err());
    assert_eq!(server.requests_to(MESSAGE_SEARCH).len(), 3);
}

#[tokio::test]
async fn the_photos_tab_asks_a_page_at_a_time() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000d");
    let pic = |id: &str, t: &str| {
        json!({ "MessageId": id, "CreationDate": t, "Content": format!(
            "<p><img itemtype=\"http://schema.skype.com/AMSImage\" src=\"{AMS}/v1/objects/0-{id}/views/imgo\" itemid=\"0-{id}\" width=\"10\" height=\"20\"></p>"),
            "MetadataList": [] })
    };
    server.json(
        "POST",
        MESSAGE_SEARCH,
        200,
        json!([
            pic("a", "2026-11-28T01:00:00Z"),
            pic("b", "2026-11-28T02:00:00Z")
        ]),
    );
    let (photos, more) = chat_photos(&client, "19:ph@thread.v2", 5, 2).await.unwrap();
    assert!(more);
    assert_eq!(photos.len(), 2);
    // Newest first.
    assert_eq!(photos[0].message_id, "b");
    assert_eq!((photos[0].width, photos[0].height), (10, 20));
    let sent = server.requests_to(MESSAGE_SEARCH);
    assert_eq!(sent[0].json(), photos_query("19:ph@thread.v2", 5, 2));
    let (_, more) = chat_photos(&client, "19:ph@thread.v2", 0, 5).await.unwrap();
    assert!(!more);
}

#[tokio::test]
async fn shared_files_are_redeemed_and_fetched_without_a_token() {
    let dir = scratch("redeem");
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000e");
    let fetch =
        "https://my.microsoftpersonalcontent.com/personal/77ac/_layouts/15/download.aspx?t=1";
    let e = shared_item(&client, "ftp://x").await.unwrap_err();
    assert_eq!(e.to_string(), "No link to download");
    assert!(server.requests().is_empty());

    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "id": "x", "eTag": "e1", "@microsoft.graph.downloadUrl": fetch }),
    );
    let (version, url) = shared_item(&client, LINK).await.unwrap();
    assert_eq!((version.as_str(), url.as_str()), ("e1", fetch));
    let sent = server.requests_to(&format!("{GRAPH}/shares/"));
    assert_eq!(
        sent[0].path(),
        format!("/v1.0/shares/{}/driveItem", share_id_of(LINK))
    );
    assert_eq!(sent[0].header("prefer"), Some("redeemSharingLink"));
    assert_eq!(
        sent[0].query("select").as_deref(),
        Some("id,name,cTag,eTag,@microsoft.graph.downloadUrl")
    );
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-graph"));

    server.on("GET", fetch, |_| {
        Reply::bytes(200, "application/octet-stream", b"shared bytes".to_vec())
    });
    let target = dir.join("cached.bin");
    download_to(fetch, &target).await.unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"shared bytes");
    let mut resp = download_shared(&client, LINK).await.unwrap();
    assert_eq!(
        resp.chunk().await.unwrap().unwrap().as_ref(),
        b"shared bytes"
    );
    assert!(
        server
            .requests_to(fetch)
            .iter()
            .all(|r| r.header("authorization").is_none())
    );

    server.on("GET", fetch, |_| Reply::status(403));
    let e = download_from(fetch).await.unwrap_err();
    assert_eq!(e.to_string(), "Download failed: HTTP 403");
    assert!(download_to(fetch, &dir.join("no.bin")).await.is_err());
    assert!(!dir.join("no.bin").exists());

    // A non-https download address is refused.
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "cTag": "c", "@microsoft.graph.downloadUrl": format!("{}://plain/x", "http") }),
    );
    let e = shared_item(&client, LINK).await.unwrap_err();
    assert_eq!(e.to_string(), "No download address");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_shared_videos_poster_is_onedrives_large_thumbnail() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a0000000f");
    let video = "https://1drv.ms/v/c/77ac/clip";
    let poster = "https://my.microsoftpersonalcontent.com/thumb/large.jpg";
    // Only a OneDrive or SharePoint link is redeemed.
    for link in [
        "x",
        "https://evil.example/v/clip",
        "https://1drv.ms.evil.example/v/clip",
        "https://u@1drv.ms/v/clip",
        "http://1drv.ms/v/clip",
    ] {
        assert_eq!(
            video_thumbnail(&client, link)
                .await
                .unwrap_err()
                .to_string(),
            "No link",
            "{link}"
        );
    }
    assert!(server.requests_to(&format!("{GRAPH}/shares/")).is_empty());
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "value": [{ "large": { "url": poster } }] }),
    );
    server.on("GET", poster, |_| {
        Reply::bytes(200, "image/jpeg", vec![1, 2, 3])
    });
    assert_eq!(video_thumbnail(&client, video).await.unwrap(), [1, 2, 3]);
    let sent = server.requests_to(&format!("{GRAPH}/shares/"));
    assert_eq!(
        sent[0].path(),
        format!("/v1.0/shares/{}/driveItem/thumbnails", share_id_of(video))
    );
    assert_eq!(sent[0].query("select").as_deref(), Some("large"));
    assert_eq!(sent[0].header("prefer"), Some("redeemSharingLink"));

    server.on("GET", poster, |_| Reply::status(404));
    assert_eq!(
        video_thumbnail(&client, video)
            .await
            .unwrap_err()
            .to_string(),
        "Thumbnail failed: HTTP 404"
    );
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "value": [] }),
    );
    assert_eq!(
        video_thumbnail(&client, video)
            .await
            .unwrap_err()
            .to_string(),
        "No thumbnail yet"
    );
    // A poster past its cap isn't read.
    server.json(
        "GET",
        &format!("{GRAPH}/shares/"),
        200,
        json!({ "value": [{ "large": { "url": poster } }] }),
    );
    server.on("GET", poster, |_| {
        Reply::bytes(200, "image/jpeg", vec![0; VIDEO_POSTER_MAX_BYTES + 1])
    });
    assert!(video_thumbnail(&client, video).await.is_err());
}

#[tokio::test]
async fn the_picker_lists_each_place_with_every_page() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000010");
    let root = format!("{GRAPH}/me/drive/root/children");
    server.json(
        "GET",
        &root,
        200,
        json!({ "value": [
                    { "id": "f2", "name": "b.txt", "file": {}, "size": 3 },
                    { "id": "d1", "name": "Zeta", "folder": { "childCount": 1 } },
                    { "name": "no id" } ],
                "@odata.nextLink": format!("{root}?$top=200&$skiptoken=p2") }),
    );
    server.json(
        "GET",
        &format!("{root}?$top=200&$skiptoken=p2"),
        200,
        json!({ "value": [ { "id": "f1", "name": "A.txt", "file": {} },
                           { "id": "d0", "name": "alpha", "folder": {} } ],
                // Not Graph: not followed.
                "@odata.nextLink": "https://evil.example/v1.0/me/drive/root/children" }),
    );
    let rows = picker_list(&client, "myfiles", "", "").await.unwrap();
    assert_eq!(
        rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["alpha", "Zeta", "A.txt", "b.txt"]
    );
    assert_eq!(rows[1].child_count, 1);
    assert_eq!(rows[3].size, 3);
    let asked = server.requests_to(&root);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].query("$top").as_deref(), Some("200"));
    assert_eq!(asked[1].query("$skiptoken").as_deref(), Some("p2"));
    assert!(server.requests_to("https://evil.example").is_empty());

    // Recent keeps the service's order.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/recent"),
        200,
        json!({ "value": [
            { "id": "r", "name": "z.docx", "remoteItem": { "id": "R2", "name": "z.docx", "file": {}, "parentReference": { "driveId": "D2" } } },
            { "id": "s", "name": "a.docx", "remoteItem": { "id": "R1", "name": "a.docx", "file": {} } } ] }),
    );
    let recent = picker_list(&client, "recent", "", "").await.unwrap();
    assert_eq!(
        recent
            .iter()
            .map(|r| (r.id.as_str(), r.drive_id.as_str()))
            .collect::<Vec<_>>(),
        [("R2", "D2"), ("R1", "")]
    );
    assert_eq!(
        server.requests_to(&format!("{GRAPH}/me/drive/recent"))[0]
            .query("$top")
            .as_deref(),
        Some("100")
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/sharedWithMe"),
        200,
        json!({ "value": [ { "id": "x", "name": "s.txt", "remoteItem": { "id": "S", "file": {} } } ] }),
    );
    let shared = picker_list(&client, "shared", "", "").await.unwrap();
    assert_eq!(shared[0].id, "S");

    // Photos keeps folders and pictures.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/special/photos/children"),
        200,
        json!({ "value": [ { "id": "1", "name": "p.JPG", "file": {} }, { "id": "2", "name": "n.txt", "file": {} },
                           { "id": "3", "name": "Album", "folder": {} } ] }),
    );
    let photos = picker_list(&client, "photos", "", "").await.unwrap();
    assert_eq!(
        photos.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["Album", "p.JPG"]
    );

    // A folder, yours or on another drive.
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/items/F!1/children"),
        200,
        json!({ "value": [] }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/drives/D-9/items/F!2/children"),
        200,
        json!({ "value": [ { "id": "c", "name": "c.txt", "file": {} } ] }),
    );
    assert!(
        picker_list(&client, "recent", "F!1", "")
            .await
            .unwrap()
            .is_empty()
    );
    let theirs = picker_list(&client, "recent", "F!2", "D-9").await.unwrap();
    assert_eq!(theirs[0].name, "c.txt");
    let before = server.requests().len();
    let e = picker_list(&client, "myfiles", "../x", "")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Unexpected folder id");
    assert!(
        picker_list(&client, "myfiles", "F", "d/../x")
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn the_picker_reads_at_most_ten_pages() {
    let server = MockServer::start();
    let client = personal(&server, "fd1a00000011");
    let root = format!("{GRAPH}/me/drive/root/children");
    server.json(
        "GET",
        &root,
        200,
        json!({ "value": [ { "id": "same", "name": "a.txt", "file": {} } ],
                "@odata.nextLink": format!("{root}?$skiptoken=again") }),
    );
    let rows = picker_list(&client, "", "", "").await.unwrap();
    assert_eq!(rows.len(), 10);
    assert_eq!(server.requests_to(&root).len(), 10);
    server.json("GET", &root, 401, json!({}));
    let e = picker_list(&client, "", "", "").await.unwrap_err();
    assert!(e.to_string().contains("401 Unauthorized"));
}

#[test]
fn picture_sizes_from_every_header_teams_free_previews() {
    // GIF, BMP (a top-down one has a negative height).
    assert_eq!(image_size(b"GIF89a\x10\x00\x20\x00"), Some((16, 32)));
    let mut bmp = b"BM".to_vec();
    bmp.extend_from_slice(&[0; 16]);
    bmp.extend_from_slice(&100u32.to_le_bytes());
    bmp.extend_from_slice(&(-50i32).to_le_bytes());
    assert_eq!(image_size(&bmp), Some((100, 50)));
    // WebP: lossy, lossless and extended.
    let webp = |kind: &[u8], rest: &[u8]| {
        let mut v = b"RIFF\0\0\0\0WEBP".to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(rest);
        v
    };
    let mut vp8 = vec![0; 10];
    vp8.extend_from_slice(&300u16.to_le_bytes());
    vp8.extend_from_slice(&200u16.to_le_bytes());
    assert_eq!(image_size(&webp(b"VP8 ", &vp8)), Some((300, 200)));
    let v: u32 = (99) | (49 << 14);
    let mut vp8l = vec![0; 5];
    vp8l.extend_from_slice(&v.to_le_bytes());
    assert_eq!(image_size(&webp(b"VP8L", &vp8l)), Some((100, 50)));
    let mut vp8x = vec![0; 8];
    vp8x.extend_from_slice(&[0x3f, 0x01, 0x00]);
    vp8x.extend_from_slice(&[0xef, 0x00, 0x00, 0x00]);
    assert_eq!(image_size(&webp(b"VP8X", &vp8x)), Some((320, 240)));
    assert_eq!(image_size(&webp(b"ALPH", &[0; 20])), None);
    // JPEG with fill bytes and restart markers before its frame; a DHT
    // segment isn't a frame.
    let mut jpg = vec![0xff, 0xd8, 0x00, 0xff, 0xd0, 0xff, 0xc4, 0x00, 0x04, 0, 0];
    jpg.extend_from_slice(&[0xff, 0xc2, 0x00, 0x11, 0x08, 0x00, 0x30, 0x00, 0x40]);
    assert_eq!(image_size(&jpg), Some((64, 48)));
    // A zero size, or a header cut short.
    assert_eq!(image_size(b"GIF89a\x00\x00\x20\x00"), None);
    assert_eq!(image_size(b"GIF8"), None);
    assert_eq!(image_size(&[0xff, 0xd8, 0xff, 0xc0, 0x00]), None);
}

#[test]
fn small_helpers_are_teams_frees() {
    assert_eq!(
        ams_object_id("https://x/v1/objects/0-a-b/views/imgo").as_deref(),
        Some("0-a-b")
    );
    assert_eq!(ams_object_id("https://x/v1/objects//views/imgo"), None);
    assert_eq!(ams_object_id("https://x/v1/objects/a%2F/views"), None);
    assert_eq!(ams_object_id("https://x/other"), None);
    assert_eq!(thumb_url("no views here"), "no views here");
    assert_eq!(Conflict::Rename.graph(), "rename");
    assert_eq!(NameTaken("n".into()).to_string(), "n already exists");
    assert_eq!(StorageFull.to_string(), "Attachment storage is full");
    // An item without a SharePoint site keeps its web address.
    assert_eq!(
        object_url(
            &json!({ "webUrl": "https://onedrive.live.com/x", "name": "n" }),
            true
        ),
        "https://onedrive.live.com/x"
    );
    // A folder path is decoded, then encoded when asked.
    let item = json!({ "name": "a b.txt", "sharepointIds": { "siteUrl": "https://s/personal/x/" },
                       "parentReference": { "path": "/drive/root:/Sub%20Folder" } });
    assert_eq!(
        object_url(&item, false),
        "https://s/personal/x/Documents/Sub Folder/a b.txt"
    );
    assert_eq!(
        object_url(&item, true),
        "https://s/personal/x/Documents/Sub%20Folder/a%20b.txt"
    );
    // The tab's reference record without a WebDAV address keeps the item's.
    let r = tab_reference_record(&item, ("l", "s"));
    assert_eq!(
        r["objectUrl"],
        "https://s/personal/x/Documents/Sub%20Folder/a%20b.txt"
    );
    // A record that isn't an object is left alone.
    assert_eq!(tab_record(json!("x")), json!("x"));
    // A file with no type in its metadata takes its name's.
    let files = parse_files(
        &json!([{ "MetadataList": [{ "MetadataType": "files", "MetadataPropertyList": [
        { "Key": "fileName", "Value": "Deck.PPTX" }, { "Key": "filePreviewpreviewUrl", "Value": "https://evil/x" }] },
        { "MetadataType": "files", "MetadataPropertyList": [
        { "Key": "fileName", "Value": "tab" }, { "Key": "fileType", "Value": "deeplinkChiclet" }] }] }]),
    );
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_type, "pptx");
    assert_eq!(files[0].preview_url, "");
}
