// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Zip downloads through the test server: the list's drive token from
//! SharePoint, then OneDrive's media service's zip, saved to disk.

use super::*;
use crate::test_support::{MockServer, Reply, TENANT, signed_in_config};

const SITE: &str = "https://contoso.sharepoint.com/sites/team";
const LIST: &str = "0a1b2c3d-0000-4000-8000-0000000000aa";
const MEDIA: &str = "https://southcentralus1-mediap.svc.ms";

/// A signed-in account of the test's own (its minted SharePoint token is
/// its own), with Azure AD minting `test-sp`.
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

fn lib_item(id: &str, name: &str, folder: bool) -> DriveItem {
    DriveItem {
        id: id.into(),
        drive_id: "b!lib".into(),
        name: name.into(),
        is_folder: folder,
        size: 10,
        sp_site: format!("{SITE}/"),
        sp_list: format!("{{{LIST}}}"),
        ..Default::default()
    }
}

fn list_data_url() -> String {
    format!("{SITE}/_api/web/lists(guid'{LIST}')/RenderListDataAsStream")
}

fn schema(server: &MockServer, media: &str, token: &str) {
    server.json(
        "POST",
        &list_data_url(),
        200,
        json!({ "ListSchema": { ".mediaBaseUrl": media, ".callerStack": "stack a&b", ".driveAccessToken": token } }),
    );
}

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "ost-test-zip-{tag}-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn form(body: &[u8]) -> std::collections::HashMap<String, String> {
    url::form_urlencoded::parse(body).into_owned().collect()
}

#[tokio::test]
async fn items_are_zipped_by_onedrives_media_service() {
    let server = MockServer::start();
    sign_in(&server);
    schema(&server, &format!("{MEDIA}/"), "access_token=DRIVE");
    server.on("POST", &format!("{MEDIA}/transform/zip"), |_| {
        Reply::bytes(200, "application/zip", b"PK\x03\x04zip".to_vec())
    });
    let dir = temp_dir("two");
    let items = [
        lib_item("01A", "a.txt", false),
        lib_item("01F", "Notes", true),
    ];
    let path = download(&items, &dir, None).await.unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"PK\x03\x04zip");
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    assert!(
        name.starts_with("OneDrive_") && name.ends_with(".zip"),
        "{name}"
    );

    // The list's schema was asked for with Teams' options.
    let asked = server.requests_to(&list_data_url());
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        asked[0].header("user-agent"),
        Some(super::super::client::TEAMS_WEB_UA)
    );
    assert_eq!(asked[0].json()["parameters"]["RenderOptions"], 5691143);
    // The zip: the form names each item with the drive token, no bearer.
    let zip = server.requests_to(&format!("{MEDIA}/transform/zip"));
    assert_eq!(zip[0].query("cs").as_deref(), Some("stack a&b"));
    assert_eq!(zip[0].header("authorization"), None);
    let f = form(&zip[0].body);
    assert_eq!(f["zipFileName"], name);
    assert_eq!(f["provider"], "spo");
    assert!(uuid::Uuid::parse_str(&f["guid"]).is_ok());
    let files: Value = serde_json::from_str(&f["files"]).unwrap();
    assert_eq!(
        files["items"][0]["docId"],
        "https://contoso.sharepoint.com:443/_api/v2.0/drives/b!lib/items/01A?version=Published&access_token=DRIVE"
    );
    assert_eq!(files["items"][1]["isFolder"], true);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_zip_takes_the_name_asked_for_or_its_one_items() {
    let server = MockServer::start();
    sign_in(&server);
    schema(&server, MEDIA, "access_token=DRIVE");
    server.on("POST", &format!("{MEDIA}/transform/zip"), |_| {
        Reply::bytes(200, "application/zip", b"PK".to_vec())
    });
    let dir = temp_dir("names");
    let one = [lib_item("01F", "Notebooks", true)];
    let p = download(&one, &dir, Some("Chosen.zip")).await.unwrap();
    assert_eq!(p, dir.join("Chosen.zip"));
    // Not a zip's name, or one with a folder in it: OneDrive's own.
    let p = download(&one, &dir, Some("bad")).await.unwrap();
    assert_eq!(p, dir.join("Notebooks.zip"));
    let p = download(&one, &dir, Some("../x.zip")).await.unwrap();
    assert_eq!(p, dir.join("Notebooks (1).zip"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_zip_needs_one_library_and_its_services() {
    let server = MockServer::start();
    sign_in(&server);
    let dir = temp_dir("bad");
    let e = download(&[], &dir, None).await.unwrap_err();
    assert!(format!("{e:#}").contains("Nothing to download"));
    let mut other = lib_item("01B", "b.txt", false);
    other.sp_list = "0a1b2c3d-0000-4000-8000-0000000000bb".into();
    let e = download(&[lib_item("01A", "a.txt", false), other], &dir, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("different libraries"));
    let mut bad = lib_item("01A", "a.txt", false);
    bad.sp_list = "lists/../x".into();
    let e = download(&[bad], &dir, None).await.unwrap_err();
    assert!(format!("{e:#}").contains("Not a list id"));
    assert!(server.requests().is_empty());

    // The list without a drive token, or a media address that isn't https.
    schema(&server, MEDIA, "");
    let e = download(&[lib_item("01A", "a.txt", false)], &dir, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("didn't answer"), "{e:#}");
    // (A plain-HTTP address, made at run time.)
    let plain = format!("{}://plain", "http");
    server.json(
        "POST",
        &list_data_url(),
        200,
        json!({ ".mediaBaseUrl": plain, ".driveAccessToken": "access_token=X" }),
    );
    assert!(
        download(&[lib_item("01A", "a.txt", false)], &dir, None)
            .await
            .is_err()
    );
    // A media service off Microsoft's services doesn't get the token.
    schema(&server, "https://media.example", "access_token=DRIVE");
    let e = download(&[lib_item("01A", "a.txt", false)], &dir, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("didn't answer"), "{e:#}");
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !r.url.contains("media.example")),
        "nothing went to it"
    );
    // SharePoint refused.
    server.on("POST", &list_data_url(), |_| {
        Reply::text(403, "Access denied")
    });
    let e = download(&[lib_item("01A", "a.txt", false)], &dir, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("403"), "{e:#}");
    // The media service refused: no file is left.
    schema(&server, MEDIA, "access_token=DRIVE");
    server.on("POST", &format!("{MEDIA}/transform/zip"), |_| {
        Reply::text(500, "no")
    });
    let e = download(&[lib_item("01A", "a.txt", false)], &dir, None)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("wasn't made"), "{e:#}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}
