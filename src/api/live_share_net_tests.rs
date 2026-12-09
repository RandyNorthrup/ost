// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! PowerPoint Live and Excel Live requests against the local test server
//! (`crate::test_support`).

use super::*;
use crate::test_support::{MINTED_TOKEN, MockServer, Reply};
use serde_json::json;

const SP: &str = "https://contoso-my.sharepoint.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const SNAP: &str = "https://usc.snap.officeapps.live.com/GetDownloadUrl.ashx";

fn file() -> PptFile {
    PptFile {
        id: "s_l_u".into(),
        name: "Deck.PPTX".into(),
        download_url: format!("{SP}/download.aspx?UniqueId=u"),
        size: 36656,
        etag: "\"{A},1\"".into(),
        wac_url: "https://usc-powerpoint.officeapps.live.com/p/PowerPointFrame.aspx".into(),
        correlation_id: "corr-1".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn redeem_asks_sharepoint_for_the_shared_item() {
    let server = MockServer::start();
    server.mint_tokens();
    server.sign_in();
    let url = format!("{SP}/personal/u/Documents/Deck.pptx");
    let share = share_token(&url);
    let at = format!("{SP}/_api/v2.0/shares/{share}/driveItem");
    server.json("GET", &at, 200, json!({"name": "Deck.pptx"}));
    let v = redeem(&url).await.unwrap();
    assert_eq!(v["name"], "Deck.pptx");
    let r = &server.requests_to(&at)[0];
    assert_eq!(
        r.header("authorization"),
        Some(format!("Bearer {MINTED_TOKEN}").as_str())
    );
    assert_eq!(
        r.header("prefer"),
        Some("redeemSharingLink, getCallerAgnosticDownloadUrl, includeSubstrateId")
    );
    assert_eq!(r.header("accept"), Some("application/json"));
    assert!(r.query("select").unwrap().contains("@content.downloadUrl"));
    server.on("GET", &at, |_| Reply::status(403));
    let e = redeem(&url).await.unwrap_err();
    assert_eq!(e.to_string(), "The file couldn't be opened (403 Forbidden)");
    assert!(redeem("https://evil.example/Deck.pptx").await.is_err());
    assert!(redeem("https://sharepoint.com/x").await.is_err());
    assert!(
        redeem("https://u:p@contoso.sharepoint.com/x")
            .await
            .is_err()
    );
}

#[test]
fn ppt_files_need_sharepoint_ids_and_a_download_address() {
    let ok = json!({
        "name": "d.pptx", "etag": "\"e\"", "webUrl": "https://w",
        "@microsoft.graph.downloadUrl": "https://dl",
        "sharepointIds": {"siteId": "s", "listId": "l", "listItemUniqueId": "u"},
        "OpenWith": {"wac": {"applicationUrl": "https://eus-powerpoint.officeapps.live.com/p/x", "bootstrapperUrl": "https://boot"}},
        "officeBundle": {"version": 7}
    });
    let f = ppt_file(&ok, "c", 9).unwrap();
    assert_eq!(f.download_url, "https://dl");
    assert_eq!(f.etag, "\"e\"");
    assert_eq!(f.wac_url, "https://eus-powerpoint.officeapps.live.com/p/x");
    assert_eq!(f.bootstrapper_url, "https://boot");
    assert_eq!(f.major_version, 7);
    assert_eq!(f.presenter_start, 9);
    assert_eq!(f.correlation_id, "c");
    // Without a WAC address, the US one; version 1.
    let mut plain = ok.clone();
    plain.as_object_mut().unwrap().remove("OpenWith");
    plain.as_object_mut().unwrap().remove("officeBundle");
    let f = ppt_file(&plain, "c", 0).unwrap();
    assert_eq!(
        f.wac_url,
        "https://usc-powerpoint.officeapps.live.com/p/PowerPointFrame.aspx"
    );
    assert_eq!(f.major_version, 1);
    assert!(f.bootstrapper_url.is_empty());
    let mut no_ids = ok.clone();
    no_ids["sharepointIds"] = json!({"siteId": "s"});
    assert_eq!(
        ppt_file(&no_ids, "c", 0).unwrap_err().to_string(),
        "The file isn't in SharePoint or OneDrive"
    );
    let mut no_dl = ok.clone();
    no_dl["@microsoft.graph.downloadUrl"] = json!("http://dl");
    assert_eq!(
        ppt_file(&no_dl, "c", 0).unwrap_err().to_string(),
        "The file can't be downloaded"
    );
    assert_eq!(wac_region("https://usc-powerpoint.example.com/p"), None);
    assert_eq!(
        wac_region("http://usc-powerpoint.officeapps.live.com/"),
        None
    );
    assert_eq!(
        wac_region("https://twc-powerpoint.officeapps.live.com?x"),
        Some(("sgc".into(), "twc".into()))
    );
}

#[tokio::test]
async fn the_snap_service_makes_the_presentations_address() {
    let server = MockServer::start();
    server.json(
        "POST",
        SNAP,
        200,
        json!({"FSuccess": true, "SnapUrl": "https://usc.snap.officeapps.live.com/x/snap.pptx"}),
    );
    let u = snap_url(&file(), "call-1").await.unwrap();
    assert_eq!(u, "https://usc.snap.officeapps.live.com/x/snap.pptx");
    let r = &server.requests_to(SNAP)[0];
    assert_eq!(r.header("x-usersessionid"), Some("corr-1"));
    assert_eq!(r.header("x-wacnoauth"), Some("1"));
    assert_eq!(r.header("scenario"), Some("Previewer"));
    assert_eq!(r.header("client"), Some("MSTeams--Bootstrapper"));
    assert_eq!(r.header("callid"), Some("call-1"));
    assert!(
        r.header("callercorrelationid")
            .unwrap()
            .starts_with("snapRequestID_")
    );
    assert_eq!(r.header("authorization"), None);
    let b = r.json();
    assert_eq!(b["CallID"], "call-1");
    assert_eq!(b["ContentId"], "s_l_u");
    assert_eq!(b["FileExtension"], "pptx");
    assert_eq!(b["FileLengthHint"], 36656);
    assert_eq!(b["ETag"], "\"{A},1\"");
    assert_eq!(b["FileEnvironment"], "USC-powerpoint.officeapps.live.com");
}

#[tokio::test]
async fn the_snap_service_is_asked_again_after_a_503() {
    let server = MockServer::start();
    server.sequence(
        "POST",
        SNAP,
        vec![
            Reply::json(503, json!({"ErrorCode": "Busy"})),
            Reply::json(200, json!({"FSuccess": true, "SnapUrl": "https://snap/ok"})),
        ],
    );
    assert_eq!(snap_url(&file(), "c").await.unwrap(), "https://snap/ok");
    assert_eq!(server.requests_to(SNAP).len(), 2);
}

#[tokio::test]
async fn the_snap_service_refusing_fails_the_share() {
    let server = MockServer::start();
    server.json("POST", SNAP, 500, json!({"ErrorCode": "Bad"}));
    let e = snap_url(&file(), "c").await.unwrap_err();
    assert_eq!(
        e.to_string(),
        "PowerPoint couldn't prepare the presentation (500 Internal Server Error Bad)"
    );
    assert_eq!(server.requests_to(SNAP).len(), 1);
    // An answer without success, or with an address that isn't https.
    server.json("POST", SNAP, 200, json!({"FSuccess": false}));
    assert!(snap_url(&file(), "c").await.is_err());
    server.json(
        "POST",
        SNAP,
        200,
        json!({"FSuccess": true, "SnapUrl": "http://x"}),
    );
    assert!(snap_url(&file(), "c").await.is_err());
    let mut f = file();
    f.wac_url = "https://evil.example/p".into();
    assert!(snap_url(&f, "c").await.is_err());
    assert_eq!(server.requests_to(SNAP).len(), 3);
}

#[tokio::test]
async fn the_snap_service_names_a_file_without_an_extension_pptx() {
    let server = MockServer::start();
    server.json(
        "POST",
        SNAP,
        200,
        json!({"FSuccess": true, "SnapUrl": "https://s"}),
    );
    let mut f = file();
    f.name = "Deck".into();
    snap_url(&f, "c").await.unwrap();
    assert_eq!(server.requests_to(SNAP)[0].json()["FileExtension"], "pptx");
}

#[tokio::test]
async fn the_tray_lists_offices_recent_decks_and_workbooks() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let mru = "https://ocws.officeapps.live.com/ocs/v2/recent/docs";
    server.json(
        "GET",
        mru,
        200,
        json!({"documents": {"items": [
            {"title": "Deck", "url": "https://x/deck.pptx", "onedrive_info": {"drive_id": "d", "item_id": "i"}},
            {"title": "Web only", "web_url": "https://x/web.pptx"},
            {"title": "Nowhere"}
        ]}}),
    );
    let v = recent_docs(&client, false).await.unwrap();
    assert_eq!(
        v,
        vec![
            json!({"name": "Deck", "url": "https://x/deck.pptx", "driveId": "d", "itemId": "i"}),
            json!({"name": "Web only", "url": "https://x/web.pptx", "driveId": "", "itemId": ""}),
        ]
    );
    let r = &server.requests_to(mru)[0];
    assert_eq!(r.query("apps").as_deref(), Some("PowerPoint"));
    assert!(r.query("exts").unwrap().starts_with("pptx,ppsx"));
    assert_eq!(r.query("show").as_deref(), Some("12"));
    assert_eq!(r.header("x-office-platform"), Some("Microsoft Teams"));
    assert_eq!(r.header("x-office-application"), Some("107"));
    assert_eq!(
        r.header("authorization"),
        Some(format!("Bearer {MINTED_TOKEN}").as_str())
    );
    recent_docs(&client, true).await.unwrap();
    let r = server.requests_to(mru).pop().unwrap();
    assert_eq!(r.query("apps").as_deref(), Some("Excel"));
    assert_eq!(r.query("exts").as_deref(), Some("xlsx,xlsm,xlsb"));
    // Office's list failing falls back to OneDrive's, which fails here too.
    server.on("GET", mru, |_| Reply::status(500));
    assert!(recent_docs(&client, true).await.is_err());
}

#[test]
fn a_tray_file_without_a_drive_has_no_item() {
    let it = crate::api::drive::DriveItem {
        name: "a.pptx".into(),
        web_url: "https://x/a.pptx".into(),
        id: "I".into(),
        ..Default::default()
    };
    assert_eq!(tray_file(&it)["itemId"], "");
    let it = crate::api::drive::DriveItem {
        drive_id: "d".into(),
        ..it
    };
    assert_eq!(tray_file(&it)["itemId"], "I");
    assert_eq!(tray_file(&it)["url"], "https://x/a.pptx");
}

#[tokio::test]
async fn an_excel_share_links_the_workbook_for_the_meeting() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let item = "https://graph.microsoft.com/v1.0/drives/b!d/items/I";
    server.json(
        "GET",
        item,
        200,
        json!({"id": "I", "name": "Book.XLSX", "webDavUrl": "https://dav/book.xlsx", "webUrl": "https://web/book.xlsx",
               "sharepointIds": {"siteId": "s", "webId": "w", "listId": "l", "listItemUniqueId": "u", "siteUrl": "https://site"}}),
    );
    server.json(
        "POST",
        &format!("{item}/createLink"),
        200,
        json!({"link": {"webUrl": "https://share/link"}}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        200,
        json!({"value": [{"staticTabs": [{"contentUrl": "https://excel.example/x?src={sourceOrigin}"}]}]}),
    );
    let v = excel_share(&client, "b!d", "I", &["o2".into()], "call-1")
        .await
        .unwrap();
    assert_eq!(v["name"], "Book.XLSX");
    assert_eq!(v["shareUrl"], "https://share/link");
    assert_eq!(v["fileId"], "u");
    assert_eq!(v["subEntityId"]["fileType"], "xlsx");
    assert_eq!(v["subEntityId"]["objectUrl"], "https://dav/book.xlsx");
    assert_eq!(v["subEntityId"]["baseUrl"], "https://site");
    assert_eq!(v["subEntityId"]["tenantId"], crate::test_support::TENANT);
    assert_eq!(
        v["substrateId"],
        crate::calling::content_sharing::substrate_id("s", "w", "l", "I")
    );
    assert!(v["url"].as_str().unwrap().starts_with(
        "https://excel.example/x?src=Teams.onedrive.MeetingStage&callId=call-1&subEntityId="
    ));
    let get = &server.requests_to(item)[0];
    assert_eq!(
        get.query("$select").as_deref(),
        Some("id,name,webDavUrl,webUrl,sharepointIds")
    );
    let link = server.requests_to(&format!("{item}/createLink"))[0].json();
    assert_eq!(
        link,
        json!({"type": "edit", "scope": "users", "recipients": [{"objectId": "o2"}], "sendNotification": false})
    );
    let def = &server.requests_to(&format!("{MT}/beta/users/apps/batchedDefinitions"))[0];
    assert_eq!(
        def.json(),
        json!([crate::calling::content_sharing::EXCEL_APP_ID])
    );

    // Nobody else: the workbook's own address, no link.
    let v = excel_share(&client, "b!d", "I", &[], "c").await.unwrap();
    assert_eq!(v["shareUrl"], "https://web/book.xlsx");
    assert_eq!(server.requests_to(&format!("{item}/createLink")).len(), 1);

    // Excel's app without a page.
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        200,
        json!({"value": [{"staticTabs": []}]}),
    );
    let e = excel_share(&client, "b!d", "I", &[], "c")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Excel's app has no page");
    assert!(excel_share(&client, "b/d", "I", &[], "c").await.is_err());
    assert!(excel_share(&client, "b!d", "", &[], "c").await.is_err());
}
