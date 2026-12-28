// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Copy jobs, folder colours and shortcuts against the local test server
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

fn item(host: &str) -> ItemRef {
    ItemRef {
        site: format!("https://{host}/sites/T/"),
        list: "{1725e7c5-6c9a-43cd-82c7-41d0b1b13617}".into(),
        item: "ef1a1936-31a9-43ba-89f3-a724d5736c93".into(),
    }
}

#[tokio::test]
async fn an_items_address_comes_from_its_file_ref() {
    let host = "ostd-copy-url.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let url = format!("https://{host}/sites/T/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)");
    server.json(
        "GET",
        &url,
        200,
        json!({"d": {"FileRef": "/sites/T/Shared Documents/a.txt"}}),
    );
    assert_eq!(
        absolute_url(&item(host)).await.unwrap(),
        format!("https://{host}/sites/T/Shared Documents/a.txt")
    );
    let r = &server.requests_to(&url)[0];
    assert_eq!(r.query("$select").as_deref(), Some("FileRef"));
    assert_eq!(
        r.query("@a1").as_deref(),
        Some("'1725e7c5-6c9a-43cd-82c7-41d0b1b13617'")
    );
    assert_eq!(
        r.query("@a2").as_deref(),
        Some("'ef1a1936-31a9-43ba-89f3-a724d5736c93'")
    );
    assert_eq!(r.header("authorization"), Some("Bearer test-sp"));

    server.json("GET", &url, 200, json!({"d": {}}));
    assert_eq!(
        absolute_url(&item(host)).await.unwrap_err().to_string(),
        "The item's address didn't come back"
    );
}

#[tokio::test]
async fn folder_colors_are_stamped_by_code() {
    let host = "ostd-copy-color.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let url = format!("https://{host}/sites/T/_api/foldercoloring/stampcolor(DecodedUrl=@a1)");
    server.json("POST", &url, 200, json!({"d": {}}));
    stamp_color(
        &format!("https://{host}/sites/T/"),
        &format!("https://{host}/sites/T/Shared Documents/Bob's"),
        "7",
    )
    .await
    .unwrap();
    let r = &server.requests_to(&url)[0];
    assert_eq!(
        r.query("@a1").as_deref(),
        Some("'/sites/T/Shared Documents/Bob''s'")
    );
    assert_eq!(
        r.json(),
        json!({"coloringInformation": {"__metadata": {"type": "SP.FolderColoringInformation"}, "ColorHex": "7"}})
    );
    // Codes beyond OneDrive's sixteen: refused without asking.
    for bad in ["16", "x", "-1", ""] {
        assert_eq!(
            stamp_color(
                "https://h.sharepoint.com",
                "https://h.sharepoint.com/a",
                bad
            )
            .await
            .unwrap_err()
            .to_string(),
            "Not a folder color"
        );
    }
    assert_eq!(server.requests_to(&url).len(), 1);
}

#[tokio::test]
async fn shortcuts_go_where_they_are_asked_for() {
    let host = "ostd-copy-shortcut.sharepoint.com";
    let personal = "ostd-copy-shortcut-my.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "GET",
        &format!("https://{host}/sites/T/_api/site/id"),
        200,
        json!({"d": {"Id": "site-id"}}),
    );
    server.json(
        "GET",
        &format!("https://{host}/sites/T/_api/web/id"),
        200,
        json!({"d": {"Id": "web-id"}}),
    );
    server.json(
        "POST",
        &format!("https://{personal}/_api/v2.1/"),
        201,
        json!({}),
    );
    server.json(
        "POST",
        &format!("https://{host}/_api/v2.1/"),
        201,
        json!({}),
    );
    let me = format!("https://{personal}/personal/me");
    add_shortcut(
        &item(host),
        "Plan.docx",
        false,
        &me,
        &ShortcutPlace::Shortcuts,
    )
    .await
    .unwrap();
    add_shortcut(&item(host), "Team", true, &me, &ShortcutPlace::MyFiles)
        .await
        .unwrap();
    let in_folder = |folder: &str| ShortcutPlace::Folder {
        site: format!("https://{host}/sites/T"),
        drive: "b!drive".into(),
        folder: folder.into(),
    };
    add_shortcut(&item(host), "Team", true, &me, &in_folder(""))
        .await
        .unwrap();
    add_shortcut(
        &item(host),
        "Team",
        true,
        &me,
        &in_folder("{0f1e2d3c-aaaa-bbbb-cccc-0123456789ab}"),
    )
    .await
    .unwrap();
    let posts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST" && r.url.contains("/_api/v2.1/"))
        .collect();
    assert_eq!(
        posts.iter().map(|r| r.url.clone()).collect::<Vec<_>>(),
        [
            format!("https://{personal}/_api/v2.1/drives/me/special/shortcuts/children"),
            format!("https://{personal}/_api/v2.1/drives/me/items/root/children"),
            format!("https://{host}/_api/v2.1/drives/b!drive/items/root/children"),
            format!(
                "https://{host}/_api/v2.1/drives/b!drive/items/%7B0f1e2d3c-aaaa-bbbb-cccc-0123456789ab%7D/children"
            ),
        ]
    );
    assert_eq!(
        posts[0].json(),
        shortcut_body("Plan.docx", &item(host), "site-id", "web-id", false)
    );
    assert!(posts[1].json().get("file").is_none());
    assert_eq!(posts[0].header("accept"), Some("application/json"));
    assert_eq!(posts[0].header("content-type"), Some("application/json"));

    // A folder that isn't an id, a drive that isn't one: refused.
    let n = server.requests().len();
    for bad in [
        in_folder("../x"),
        ShortcutPlace::Folder {
            site: format!("https://{host}/sites/T"),
            drive: "b/drive".into(),
            folder: String::new(),
        },
    ] {
        assert_eq!(
            add_shortcut(&item(host), "Team", true, &me, &bad)
                .await
                .unwrap_err()
                .to_string(),
            "Not a folder"
        );
    }
    assert_eq!(server.requests().len(), n);

    // OneDrive's "already there", as it words it.
    server.json(
        "POST",
        &format!("https://{personal}/_api/v2.1/"),
        409,
        json!({"error": {"code": "nameAlreadyExists", "innerError": {"code": "shortcutAlreadyExists"}, "message": "exists"}}),
    );
    assert_eq!(
        add_shortcut(&item(host), "Team", true, &me, &ShortcutPlace::MyFiles)
            .await
            .unwrap_err()
            .to_string(),
        "You already have a shortcut to this folder"
    );
    server.json(
        "POST",
        &format!("https://{personal}/_api/v2.1/"),
        403,
        json!({"error": {"code": "accessDenied", "message": "Access denied"}}),
    );
    assert_eq!(
        add_shortcut(&item(host), "Team", true, &me, &ShortcutPlace::MyFiles)
            .await
            .unwrap_err()
            .to_string(),
        "Access denied"
    );
}

#[tokio::test]
async fn a_shortcut_needs_its_sites_ids() {
    let host = "ostd-copy-noids.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "GET",
        &format!("https://{host}/sites/T/_api/site/id"),
        200,
        json!({"d": {"Id": "site-id"}}),
    );
    // The web's id fails.
    assert_eq!(
        site_ids(&format!("https://{host}/sites/T/")).await.unwrap(),
        ("site-id".to_string(), String::new())
    );
    let e = add_shortcut(
        &item(host),
        "Plan.docx",
        false,
        "https://x-my.sharepoint.com/personal/me",
        &ShortcutPlace::Shortcuts,
    )
    .await
    .unwrap_err()
    .to_string();
    assert_eq!(e, "Couldn't read the site of Plan.docx");
    assert!(
        server
            .requests_to("https://x-my.sharepoint.com/")
            .is_empty()
    );
}

fn job() -> Value {
    json!({"EncryptionKey": "key", "JobId": "job-1", "JobQueueUri": "https://q/1", "Other": "x"})
}

#[tokio::test]
async fn a_copy_waits_for_its_job() {
    let host = "ostd-copy-run.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}/sites/T");
    let create = format!("{site}/_api/site/CreateCopyJobs");
    let progress = format!("{site}/_api/site/GetCopyJobProgress");
    server.json(
        "POST",
        &create,
        200,
        json!({"d": {"CreateCopyJobs": {"results": [job()]}}}),
    );
    server.sequence(
        "POST",
        &progress,
        vec![
            Reply::json(
                200,
                json!({"d": {"GetCopyJobProgress": {"JobState": 4, "Logs": {"results": []}}}}),
            ),
            Reply::json(
                200,
                json!({"d": {"GetCopyJobProgress": {"JobState": 0, "Logs": {"results": [
                    "{\"Event\": \"JobEnd\"}", "not json"
                ]}}}}),
            ),
        ],
    );
    let src = format!("{site}/Shared Documents/a.txt");
    run(
        &format!("{site}/"),
        std::slice::from_ref(&src),
        &format!("{site}/Shared Documents/B"),
        true,
        &[],
    )
    .await
    .unwrap();
    let c = &server.requests_to(&create)[0];
    assert_eq!(c.header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        c.json(),
        create_body(
            std::slice::from_ref(&src),
            &format!("{site}/Shared Documents/B"),
            true,
            &[]
        )
    );
    let p = server.requests_to(&progress);
    assert_eq!(p.len(), 2);
    assert_eq!(
        p[0].json(),
        json!({"copyJobInfo": {"__metadata": {"type": "SP.CopyMigrationInfo"},
            "EncryptionKey": "key", "JobId": "job-1", "JobQueueUri": "https://q/1"}})
    );
}

#[tokio::test]
async fn a_copy_reports_what_sharepoint_says() {
    let host = "ostd-copy-fail.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}/sites/T");
    let create = format!("{site}/_api/site/CreateCopyJobs");
    let progress = format!("{site}/_api/site/GetCopyJobProgress");

    // No job started.
    server.json(
        "POST",
        &create,
        200,
        json!({"d": {"CreateCopyJobs": {"results": []}}}),
    );
    assert_eq!(
        run(&site, &["s".into()], "d", false, &[])
            .await
            .unwrap_err()
            .to_string(),
        "SharePoint didn't start the copy"
    );
    // SharePoint refuses the copy: its message without OST's prefix.
    server.json(
        "POST",
        &create,
        500,
        json!({"error": {"message": {"value": "The destination is full."}}}),
    );
    assert_eq!(
        run(&site, &["s".into()], "d", false, &[])
            .await
            .unwrap_err()
            .to_string(),
        "The destination is full."
    );
    // The job fails: the log's message.
    server.json(
        "POST",
        &create,
        200,
        json!({"d": {"CreateCopyJobs": {"results": [job()]}}}),
    );
    server.json(
        "POST",
        &progress,
        200,
        json!({"d": {"GetCopyJobProgress": {"JobState": 0, "Logs": {"results": [
            "{\"Event\": \"JobFatalError\"}"
        ]}}}}),
    );
    assert_eq!(
        run(&site, &["s".into()], "d", false, &["s Copy".into()])
            .await
            .unwrap_err()
            .to_string(),
        "The job failed"
    );
    // The progress call itself fails.
    server.on("POST", &progress, |_| Reply::text(503, "busy"));
    assert_eq!(
        run(&site, &["s".into()], "d", false, &[])
            .await
            .unwrap_err()
            .to_string(),
        "busy"
    );
    // A non-SharePoint error keeps its own wording.
    assert!(
        run(
            "https://example.com/sites/T",
            &["s".into()],
            "d",
            false,
            &[]
        )
        .await
        .unwrap_err()
        .to_string()
        .starts_with("Not a SharePoint address")
    );
}

/// What SharePoint says when it refuses can name the file and people. Whoever
/// asked reads it; the log gets its status and error code.
#[tokio::test]
async fn a_refused_copy_or_shortcut_is_logged_without_sharepoints_words() {
    const WORDS: &str = "Avery Example has Quarter plan.docx open.";
    let host = "ostd-copy-words.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}/sites/T");
    let said = |e: anyhow::Error, logged: &str| {
        assert_eq!(e.to_string(), WORDS);
        assert_eq!(crate::api::client::log_error(&e, 400), logged);
        assert_eq!(crate::api::client::error_detail(&e, 400), logged);
    };
    let copy = async || {
        run(&site, &["s".into()], "d", false, &[])
            .await
            .unwrap_err()
    };

    // The copy itself.
    let create = format!("{site}/_api/site/CreateCopyJobs");
    server.json(
        "POST",
        &create,
        423,
        json!({"error": {"code": "-2147018894, Microsoft.SharePoint.SPFileLockException",
            "message": {"lang": "en-US", "value": WORDS}}}),
    );
    said(
        copy().await,
        "SharePoint 423 Locked: -2147018894, Microsoft.SharePoint.SPFileLockException",
    );
    // Its job, which has no code: that a job failed is all the log gets.
    server.json(
        "POST",
        &create,
        200,
        json!({"d": {"CreateCopyJobs": {"results": [job()]}}}),
    );
    let failed = json!({"Event": "JobError", "Message": WORDS}).to_string();
    server.json(
        "POST",
        &format!("{site}/_api/site/GetCopyJobProgress"),
        200,
        json!({"d": {"GetCopyJobProgress": {"JobState": 0, "Logs": {"results": [failed]}}}}),
    );
    said(copy().await, "SharePoint refused: JobError");
    // A shortcut.
    for id in ["site", "web"] {
        let id = format!("{site}/_api/{id}/id");
        server.json("GET", &id, 200, json!({"d": {"Id": "1"}}));
    }
    let me = "https://ostd-copy-words-my.sharepoint.com";
    server.json(
        "POST",
        &format!("{me}/_api/v2.1/"),
        403,
        json!({"error": {"code": "accessDenied", "message": WORDS}}),
    );
    let e = add_shortcut(&item(host), "Team", true, me, &ShortcutPlace::MyFiles)
        .await
        .unwrap_err();
    said(e, "SharePoint 403 Forbidden: accessDenied");
}
