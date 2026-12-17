// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OneDrive's list rows, Filter by panes and shortcuts against the test
//! server (TASK-0532), plus the wording's remaining cases.

use super::*;
use crate::test_support::{MockServer, Reply};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const LIST: &str = "{0E0A18F3-101B-4090-A53E-1E24C4D98EFD}";
const LIST_ID: &str = "0e0a18f3-101b-4090-a53e-1e24c4d98efd";
/// The list id as the request names it (braces trimmed, case kept).
const LIST_IN_URL: &str = "0E0A18F3-101B-4090-A53E-1E24C4D98EFD";

/// Azure AD's token endpoint, minting "minted <resource>" for whatever
/// resource is asked (the same value every time, so the process-wide
/// token cache never hands a test another's token).
fn mint(server: &MockServer) {
    server.on("POST", "https://login.microsoftonline.com/", |req| {
        let scope = url::form_urlencoded::parse(&req.body)
            .find(|(k, _)| k == "scope")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
        let resource = scope.split_whitespace().next().unwrap_or_default();
        Reply::json(
            200,
            json!({"access_token": format!("minted {resource}"), "token_type": "Bearer", "expires_in": 3600}),
        )
    });
}

fn col(field: &str, values: &[&str], labels: &[&str]) -> ColumnFilter {
    ColumnFilter {
        field: field.into(),
        values: values.iter().map(|s| s.to_string()).collect(),
        labels: labels.iter().map(|s| s.to_string()).collect(),
    }
}

fn utc(s: &str) -> ZonedDateTime {
    clock::utc(clock::parse_instant(s).unwrap())
}

// ------------------------------------------------------------- the rows

#[tokio::test]
async fn folder_rows_come_from_render_list_data_as_stream() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-rows.sharepoint.com/sites/T";
    let api = format!("{site}/_api/");
    server.json(
        "POST",
        &api,
        200,
        json!({"Row": [
            {"UniqueId": "{1DD3508E-41D2-4FB6-8358-D55E775D08EB}", "Modified": "11/11/2026 10:28 PM",
             "Modified.FriendlyDisplay": "1|0|5|10:28 PM", "PrincipalCount": "2", "Created_x0020_Date.ifnew": "",
             "_ColorHex": "3",
             "_activity": "{\"FileActivityType\":\"5\",\"FileActivityTimeStamp\":\"2026-11-12T06:37:00Z\",\"FileActivityUsersOnPage\":[{\"DisplayName\":\"Me\",\"Id\":\"me@x\"}]}"},
            {"Modified": "no id"}]}),
    );
    let rows = folder(
        &format!("{site}/"),
        LIST,
        "/sites/T/Shared Documents/Sub",
        "me@x",
    )
    .await
    .unwrap();
    assert_eq!(rows.len(), 1);
    let r = &rows["1dd3508e-41d2-4fb6-8358-d55e775d08eb"];
    assert_eq!(r.modified_text, "Yesterday at 10:28 PM");
    assert_eq!(r.principal_count, 2);
    assert!(!r.is_new);
    assert_eq!(r.color, "3");
    assert_eq!(
        r.activity
            .as_ref()
            .map(|a| (a.kind.as_str(), a.text.as_str())),
        Some(("edit", "You edited"))
    );

    let sent = &server.requests_to(&api)[0];
    assert_eq!(
        sent.path(),
        format!("/sites/T/_api/web/lists(guid'{LIST_IN_URL}')/RenderListDataAsStream")
    );
    assert!(
        !sent.url.contains('?'),
        "no filters, no query: {}",
        sent.url
    );
    let p = &sent.json()["parameters"];
    assert_eq!(p["RenderOptions"], 2);
    assert_eq!(p["ViewXml"], VIEW_XML);
    assert_eq!(
        p["FolderServerRelativeUrl"],
        "/sites/T/Shared Documents/Sub"
    );
    assert_eq!(p["__metadata"]["type"], "SP.RenderListDataParameters");
    assert_eq!(
        sent.header("user-agent"),
        Some(super::super::client::TEAMS_WEB_UA)
    );
    assert_eq!(
        sent.header("accept"),
        Some("application/json;odata=verbose")
    );
    assert_eq!(
        sent.header("authorization"),
        Some("Bearer minted https://ostc-lr-rows.sharepoint.com/.default")
    );
}

#[tokio::test]
async fn filtered_rows_send_onedrives_filter_query_or_its_caml() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-filter.sharepoint.com/sites/T";
    let api = format!("{site}/_api/");
    server.json("POST", &api, 200, json!({"Row": []}));

    let rows = folder_filtered(
        site,
        LIST,
        "",
        "me@x",
        &[col("Editor", &["OST Test 1"], &[])],
    )
    .await
    .unwrap();
    assert!(rows.is_empty());
    let sent = &server.requests_to(&api)[0];
    assert_eq!(sent.query("FilterField1").as_deref(), Some("Editor"));
    assert_eq!(sent.query("FilterValue1").as_deref(), Some("OST Test 1"));
    assert_eq!(sent.query("FilterType1").as_deref(), Some("User"));
    let p = &sent.json()["parameters"];
    assert!(p.get("FolderServerRelativeUrl").is_none());
    assert_eq!(p["ViewXml"], VIEW_XML);

    // "@Me": no query, the CAML goes into the view's own <Query>.
    folder_filtered(site, LIST, "", "me@x", &[col("Editor", &[ME], &[])])
        .await
        .unwrap();
    let sent = &server.requests_to(&api)[1];
    assert!(!sent.url.contains('?'), "{}", sent.url);
    let view = sent.json()["parameters"]["ViewXml"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        view.starts_with(r#"<View><Query><Where><Eq><FieldRef Name="Editor"/><Value Type="User"><UserID/></Value></Eq></Where></Query><ViewFields>"#),
        "{view}"
    );
    assert!(view.ends_with("</View>"));

    // SharePoint's own error message comes back.
    server.json(
        "POST",
        &api,
        400,
        json!({"error": {"message": {"value": "The list is gone"}}}),
    );
    let e = folder(site, LIST, "", "me@x").await.unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "SharePoint 400 Bad Request: The list is gone"
    );

    // Not a list id: nothing is asked.
    let before = server.requests().len();
    for bad in ["", "{}", "abc/../x", "guid'x'"] {
        assert!(folder(site, bad, "", "me@x").await.is_err(), "{bad}");
        assert!(
            filter_values(site, bad, "", "Editor", &[]).await.is_err(),
            "{bad}"
        );
        assert!(shortcuts(site, bad, "").await.is_err(), "{bad}");
    }
    assert_eq!(server.requests().len(), before);
    // Not SharePoint: refused before a token is minted.
    assert!(
        folder("https://example.com/sites/T", LIST, "", "me@x")
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn graph_folders_are_found_in_their_sharepoint_list() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-graph.sharepoint.com/sites/T";
    let ids = json!({"siteUrl": site, "listId": LIST_ID});
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!d1/root"),
        200,
        json!({"id": "01ROOT", "name": "root", "folder": {"childCount": 2}, "webUrl": format!("{site}/Shared%20Documents"), "sharepointIds": ids}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/drives/b!d1/items/01SUB"),
        200,
        json!({"id": "01SUB", "name": "Sub Folder", "folder": {"childCount": 0}, "webUrl": format!("{site}/Shared%20Documents/Sub%20Folder"), "sharepointIds": ids}),
    );
    let api = format!("{site}/_api/");
    server.json(
        "POST",
        &api,
        200,
        json!({"Row": [{"UniqueId": "{AB}", "Modified.FriendlyDisplay": "1|0|9"}]}),
    );

    // The library's top: no folder path.
    let rows = for_folder(&client, "b!d1", "").await.unwrap();
    assert_eq!(rows["ab"].modified_text, "Today");
    let p0 = server.requests_to(&api)[0].json()["parameters"].clone();
    assert!(p0.get("FolderServerRelativeUrl").is_none());

    // A folder in it: its server-relative path.
    for_folder(&client, "b!d1", "01SUB").await.unwrap();
    let p1 = server.requests_to(&api)[1].json()["parameters"].clone();
    assert_eq!(
        p1["FolderServerRelativeUrl"],
        "/sites/T/Shared Documents/Sub Folder"
    );

    assert_eq!(
        folder_place(&client, "b!d1", "").await.unwrap(),
        (site.to_string(), LIST_ID.to_string(), String::new())
    );
    assert_eq!(
        folder_place(&client, "b!d1", "01SUB").await.unwrap(),
        (
            site.to_string(),
            LIST_ID.to_string(),
            "/sites/T/Shared Documents/Sub Folder".to_string()
        )
    );

    for_folder_filtered(
        &client,
        "b!d1",
        "01SUB",
        &[col("Modified", &["2026-11-11"], &["11/11/2026"])],
    )
    .await
    .unwrap();
    let sent = server.requests_to(&api).pop().unwrap();
    assert_eq!(sent.query("FilterField1").as_deref(), Some("Modified"));
    assert_eq!(sent.query("FilterType1").as_deref(), Some("DateTime"));
    assert_eq!(sent.query("FilterDisplay1").as_deref(), Some("11/11/2026"));
    assert_eq!(
        sent.json()["parameters"]["FolderServerRelativeUrl"],
        "/sites/T/Shared Documents/Sub Folder"
    );
    let graph = server.requests_to(&format!("{GRAPH}/drives/b!d1/root"));
    assert_eq!(graph[0].header("authorization"), Some("Bearer test-graph"));

    // Graph's failure is the caller's.
    server.json("GET", &format!("{GRAPH}/drives/b!d1/root"), 500, json!({}));
    assert!(for_folder(&client, "b!d1", "").await.is_err());
    assert!(folder_place(&client, "b!d1", "").await.is_err());
    assert!(for_folder_filtered(&client, "b!d1", "", &[]).await.is_err());
}

// ------------------------------------------------------------ Filter by

#[tokio::test]
async fn filter_values_read_sharepoints_select_in_any_wrapping() {
    use base64::Engine as _;
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-values.sharepoint.com/sites/T";
    let api = format!("{site}/_api/");
    let html = r#"<SELECT><OPTION Value="">(All)</OPTION><OPTION Value="OST Test 1">OST Test 1</OPTION></SELECT>"#;
    let want = vec![("OST Test 1".to_string(), "OST Test 1".to_string())];
    let b64 = base64::engine::general_purpose::STANDARD.encode(html);

    server.on("POST", &api, move |_| Reply::text(200, html));
    assert_eq!(
        filter_values(
            site,
            LIST,
            "/sites/T/Shared Documents/A B",
            "Editor",
            &[col("Modified", &["2026-11-11", "2026-11-12"], &[])]
        )
        .await
        .unwrap(),
        want
    );
    let sent = &server.requests_to(&api)[0];
    assert!(
        sent.path().ends_with(&format!(
            "/_api/web/lists(guid'{LIST_IN_URL}')/RenderListFilterData"
        )),
        "{}",
        sent.url
    );
    assert_eq!(sent.query("FieldInternalName").as_deref(), Some("'Editor'"));
    assert_eq!(
        sent.query("RootFolder").as_deref(),
        Some("/sites/T/Shared Documents/A B")
    );
    assert_eq!(sent.query("FilterFields1").as_deref(), Some("Modified"));
    assert_eq!(
        sent.query("FilterValues1").as_deref(),
        Some("2026-11-11;#2026-11-12")
    );
    assert_eq!(sent.query("FilterTypes1").as_deref(), Some("DateTime"));
    assert_eq!(
        sent.header("accept"),
        Some("application/json;odata=nometadata")
    );
    assert_eq!(sent.json(), json!({}));

    for reply in [
        json!(b64),
        json!({"value": b64}),
        json!({"d": {"RenderListFilterData": format!(" {b64}\n")}}),
    ] {
        server.json("POST", &api, 200, reply.clone());
        assert_eq!(
            filter_values(site, LIST, "", "Modified", &[])
                .await
                .unwrap(),
            want,
            "{reply}"
        );
    }
    let last = server.requests_to(&api).pop().unwrap();
    assert!(last.query("RootFolder").is_none());
    // Nothing readable: no values.
    server.json("POST", &api, 200, json!({"value": "%%%"}));
    assert!(
        filter_values(site, LIST, "", "Modified", &[])
            .await
            .unwrap()
            .is_empty()
    );
    server.on("POST", &api, |_| Reply::text(500, "<html>oops</html>"));
    let e = filter_values(site, LIST, "", "Modified", &[])
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("<html>oops</html>"));
}

#[tokio::test]
async fn filter_people_ask_onedrives_people_picker() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-people.sharepoint.com/sites/T";
    let route = format!(
        "{site}/_api/SP.UI.ApplicationPages.ClientPeoplePickerWebServiceInterface.ClientPeoplePickerSearchUser"
    );
    let people = json!([{"Key": "i:0#.f|membership|t1@x.com", "DisplayText": "OST Test 1"}]);
    server.json(
        "POST",
        &route,
        200,
        json!({"d": {"ClientPeoplePickerSearchUser": people.to_string()}}),
    );
    let got = filter_people(&format!("{site}/"), "ost").await.unwrap();
    assert_eq!(Value::Array(got), people);
    let q = &server.requests_to(&route)[0].json()["queryParams"];
    assert_eq!(q["QueryString"], "ost");
    assert_eq!(q["AllowEmailAddresses"], false);
    assert_eq!(q["PrincipalType"], 13);
    assert_eq!(q["MaximumEntitySuggestions"], 30);

    server.json("POST", &route, 403, json!({}));
    assert!(filter_people(site, "ost").await.is_err());
}

// ------------------------------------------------------------ shortcuts

#[tokio::test]
async fn shortcuts_are_asked_with_teams_render_options() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = "https://ostc-lr-short.sharepoint.com/personal/a";
    let api = format!("{site}/_api/");
    server.json(
        "POST",
        &api,
        200,
        json!({"Row": [{"FileLeafRef": "Report.docx", "ProgId": "AddToOneDrive.MountPoint", "UniqueId": "{S1}",
            "FileRef": "/personal/a/Documents/Report.docx",
            ".spItemUrl": "https://ostc-lr-short.sharepoint.com/_api/v2.0/drives/b!own/items/01OWN?version=Published",
            "RemoteItem": {"DriveId": "b!target", "ItemId": "01TGT", "FileType": "DOCX", "SMTotalSize": 12}}]}),
    );
    let items = shortcuts(&format!("{site}/"), LIST, "/personal/a/Documents/Sub")
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    let it = &items[0];
    assert_eq!(
        (it.kind.as_str(), it.is_folder, it.size, it.sharing.as_str()),
        ("docx", false, 12, "Shared")
    );
    assert_eq!(
        it.web_url,
        "https://ostc-lr-short.sharepoint.com/personal/a/Documents/Report.docx"
    );
    assert_eq!((it.drive_id.as_str(), it.id.as_str()), ("b!own", "01OWN"));
    assert_eq!(it.sp_list, LIST_ID);
    let sent = &server.requests_to(&api)[0];
    assert!(sent.path().ends_with("/RenderListDataAsStream"));
    let p = &sent.json()["parameters"];
    assert_eq!(p["RenderOptions"], SHORTCUT_RENDER_OPTIONS);
    assert_eq!(p["ViewXml"], SHORTCUT_VIEW_XML);
    assert_eq!(p["FolderServerRelativeUrl"], "/personal/a/Documents/Sub");

    shortcuts(site, LIST, "").await.unwrap();
    let p = &server.requests_to(&api)[1].json()["parameters"];
    assert!(p.get("FolderServerRelativeUrl").is_none());
    server.json("POST", &api, 500, json!({}));
    assert!(shortcuts(site, LIST, "").await.is_err());
}

#[test]
fn shortcut_rows_without_targets_or_addresses_are_left_out() {
    let row = |r: Value| shortcut_items(&json!({"Row": [r]}), "https://x/", "{L}");
    let base = json!({"ProgId": "AddToOneDrive.MountPoint", ".spItemUrl": "https://x/_api/v2.0/drives/b!o/items/01O",
        "RemoteItem": "{\"DriveId\":\"b!t\",\"ItemId\":\"01T\"}"});
    assert_eq!(row(base.clone()).len(), 1);
    // No FileRef and no progid address: no web address.
    assert_eq!(row(base.clone())[0].web_url, "");
    let mut bad = base.clone();
    bad["RemoteItem"] = json!("not json");
    assert!(row(bad).is_empty());
    let mut no_target = base.clone();
    no_target["RemoteItem"] = json!({"DriveId": "b!t"});
    assert!(row(no_target).is_empty());
    let mut no_own = base.clone();
    no_own[".spItemUrl"] = json!("");
    assert!(row(no_own).is_empty());
    assert!(shortcut_items(&json!({}), "https://x", "{L}").is_empty());
}

// ------------------------------------------------------------- wording

#[test]
fn every_friendly_code_reads_as_onedrive() {
    for (code, want) in [
        ("1|1|1", "In a few seconds"),
        ("1|0|2", "About a minute ago"),
        ("1|1|2", "In about a minute"),
        ("1|1|3|1", "In 1 minute"),
        ("1|1|3|5", "In 5 minutes"),
        ("1|0|3|5", "5 minutes ago"),
        ("1|0|4", "About an hour ago"),
        ("1|1|4", "In about an hour"),
        ("1|0|5", "Yesterday"),
        ("1|1|5", "Tomorrow"),
        ("1|1|5|9:00 AM", "Tomorrow at 9:00 AM"),
        ("1|1|6|1", "In 1 hour"),
        ("1|1|6|3", "In 3 hours"),
        ("1|0|6|1", "1 hour ago"),
        ("1|0|7|Monday", "Monday"),
        ("1|0|8|1", "1 day ago"),
        ("1|1|8|1", "1 day from now"),
        ("1|0|99", ""),
        ("", ""),
    ] {
        assert_eq!(friendly_display(code), want, "{code}");
    }
}

#[test]
fn local_wording_for_seconds_hours_and_the_future() {
    let now = utc("2026-11-12T12:00:00Z");
    for (t, want) in [
        ("2026-11-12T11:59:30Z", "A few seconds ago"),
        ("2026-11-12T10:30:00Z", "About an hour ago"),
        ("2026-11-12T09:00:00Z", "3 hours ago"),
        ("2026-11-12T11:58:00Z", "2 minutes ago"),
        // A little ahead (clock skew) is still now.
        ("2026-11-12T12:02:00Z", "A few seconds ago"),
        ("2026-11-20T09:00:00Z", "November 20"),
        ("2027-01-02T09:00:00Z", "January 2, 2027"),
    ] {
        assert_eq!(friendly_at(&utc(t), &now), want, "{t}");
    }
    assert_eq!(activity_time(&utc("2026-11-20T09:00:00Z"), &now), "Nov 20");
    assert_eq!(
        activity_time(&utc("2025-11-01T09:00:00Z"), &now),
        "Nov 1, 2025"
    );
}

#[test]
fn large_sizes_read_in_gigabytes_and_terabytes() {
    assert_eq!(size_text(0.0), "0 bytes");
    assert_eq!(size_text(2.5 * 1073741824.0), "2.50 GB");
    assert_eq!(size_text(3.0 * 1099511627776.0), "3 TB");
    assert_eq!(size_text(1023.0), "1023 bytes");
}

/// One activity case: its id, the people, the action and the line OneDrive shows.
type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str, &'a str);

#[test]
fn every_activity_reads_as_onedrives_column() {
    let me = "me@x";
    let users = |ids: &[(&str, &str)]| {
        ids.iter()
            .map(|(name, id)| json!({"DisplayName": name, "Id": id}))
            .collect::<Vec<_>>()
    };
    let text = |kind: &str, who: &[(&str, &str)]| {
        let raw =
            json!({"FileActivityType": kind, "FileActivityUsersOnPage": users(who)}).to_string();
        activity(&raw, me).map(|a| (a.kind, a.text))
    };
    let you = ("Me", "ME@x");
    let ann = ("Ann", "ann@x");
    let bob = ("Bob", "bob@x");
    let cy = ("Cy", "cy@x");
    let cases: Vec<Case> = vec![
        ("6", vec![ann], "comment", "Ann commented"),
        ("7", vec![you], "comment", "You commented"),
        (
            "6",
            vec![ann, bob, cy],
            "comment",
            "Ann + 2 others commented",
        ),
        (
            "13",
            vec![you],
            "commentResponse",
            "You replied to a comment",
        ),
        (
            "15",
            vec![ann, bob],
            "commentResponse",
            "Ann + 1 other replied to a comment",
        ),
        (
            "8",
            vec![bob, you],
            "commentResponse",
            "You + 1 other replied to a comment",
        ),
        ("9", vec![ann], "share", "Ann shared this file"),
        ("9", vec![you, ann], "share", "You shared with Ann"),
        ("9", vec![you, you], "share", "You shared with yourself"),
        ("9", vec![ann, bob], "share", "Ann shared with Bob"),
        (
            "9",
            vec![you, ann, bob, cy],
            "share",
            "You shared with Ann + 2 others",
        ),
        ("12", vec![you, you], "mention", "You mentioned yourself"),
        ("11", vec![you, ann], "mention", "You mentioned Ann"),
        ("11", vec![ann, bob], "mention", "Ann mentioned Bob"),
        (
            "11",
            vec![ann, bob, you],
            "mention",
            "Ann mentioned you + 1 other",
        ),
        (
            "11",
            vec![you, bob, cy],
            "mention",
            "You mentioned Bob + 1 other",
        ),
        ("11", vec![ann], "mention", "Ann mentioned someone"),
        (
            "28",
            vec![ann, bob],
            "createTask",
            "Ann created a task for Bob",
        ),
        (
            "29",
            vec![you, ann],
            "createTask",
            "You created a task for Ann",
        ),
        ("31", vec![ann], "createTask", "Ann created a task"),
        ("28", vec![], "createTask", "someone created a task"),
        ("30", vec![ann], "completeTask", "Ann completed the task"),
        ("30", vec![you], "completeTask", "You completed the task"),
        ("16", vec![], "edit", "Someone edited"),
        // A user without a name goes by their id.
        ("4", vec![("", "dee@x")], "edit", "dee@x edited"),
    ];
    for (kind, who, k, want) in cases {
        assert_eq!(
            text(kind, &who),
            Some((k.to_string(), want.to_string())),
            "type {kind} by {who:?}"
        );
    }
    assert!(activity(r#"{"FileActivityUsersOnPage":[]}"#, me).is_none());
    assert_eq!(
        activity(r#"{"FileActivityType":9}"#, me).map(|a| a.text),
        Some("Someone shared this file".to_string())
    );
}

#[test]
fn rows_without_sharepoints_wording_are_worded_from_their_time() {
    let now = utc("2026-11-12T06:30:00Z");
    let row = json!({"UniqueId": "{AA-BB}", "Modified.": "2026-11-12T06:29:30Z", "PrincipalCount": "x",
        "Created_x0020_Date.ifnew": "1",
        "_activity": "{\"FileActivityType\":\"9\",\"FileActivityUsersOnPage\":[{\"DisplayName\":\"Ann\",\"Id\":\"ann@x\"}]}"});
    let (id, info) = parse_row(&row, "me@x", &now).unwrap();
    assert_eq!(id, "aa-bb");
    assert_eq!(info.modified_text, "A few seconds ago");
    assert_eq!(info.principal_count, 0);
    assert!(info.is_new);
    assert_eq!(
        info.activity.map(|a| a.text),
        Some("Ann shared this file".to_string())
    );
    // No time at all: no wording.
    let (_, info) = parse_row(&json!({"UniqueId": "{CC}"}), "", &now).unwrap();
    assert_eq!(info, RowInfo::default());
    assert!(parse_row(&json!({"UniqueId": 5}), "", &now).is_none());
}

#[test]
fn the_table_row_joins_graphs_item_with_sharepoints_row() {
    let modified = clock::parse_instant("2026-11-12T06:00:00Z").unwrap();
    let now = clock::local(clock::parse_instant("2026-11-12T06:30:00Z").unwrap());
    let item = crate::api::drive::DriveItem {
        id: "01A".into(),
        name: "a.docx".into(),
        modified: "2026-11-12T06:00:00Z".into(),
        sharing: "Private".into(),
        ..Default::default()
    };
    // Graph's alone: worded here, the tooltip the full local time.
    let v = decorate(&item, None, &now);
    assert_eq!(v["modified_text"], "30 minutes ago");
    assert_eq!(
        v["modified_title"],
        clock::format(&clock::local(modified), "%-m/%-d/%Y %-I:%M %p")
    );
    assert_eq!(v["sharing"], "Private");
    assert!(v.get("activity").is_none());
    assert!(v.get("is_new").is_none());

    let row = RowInfo {
        modified_text: "Yesterday at 10:28 PM".into(),
        modified_title: "11/11/2026 10:28 PM".into(),
        principal_count: 3,
        is_new: true,
        color: "5".into(),
        activity: Some(Activity {
            kind: "share".into(),
            text: "You shared this file".into(),
            time: "2026-11-12T06:29:30Z".into(),
        }),
    };
    let v = decorate(&item, Some(&row), &now);
    assert_eq!(v["modified_text"], "Yesterday at 10:28 PM");
    assert_eq!(v["modified_title"], "11/11/2026 10:28 PM");
    assert_eq!(v["sharing"], "Shared");
    assert_eq!(v["is_new"], true);
    assert_eq!(v["folder_color"], "5");
    assert_eq!(
        v["activity"],
        json!({"kind": "share", "text": "You shared this file", "time": "Just now"})
    );

    // A row without wording or people: Graph's time, "Private"; an
    // activity without a time has none.
    let row = RowInfo {
        activity: Some(Activity {
            kind: "edit".into(),
            text: "You edited".into(),
            time: String::new(),
        }),
        ..Default::default()
    };
    let v = decorate(&item, Some(&row), &now);
    assert_eq!(v["modified_text"], "30 minutes ago");
    assert_eq!(v["sharing"], "Private");
    assert_eq!(v["activity"]["time"], "");
    let bare = crate::api::drive::DriveItem::default();
    let v = decorate(&bare, None, &now);
    assert_eq!(
        (v["modified_text"].as_str(), v["modified_title"].as_str()),
        (Some(""), Some(""))
    );
}

#[test]
fn a_folders_place_is_its_site_list_and_path() {
    let item = crate::api::drive::DriveItem {
        web_url: "https://x.sharepoint.com/sites/T/Shared%20Documents/A".into(),
        sp_site: "https://x.sharepoint.com/sites/T".into(),
        sp_list: "L".into(),
        ..Default::default()
    };
    assert_eq!(
        place_of(&item, false),
        (
            "https://x.sharepoint.com/sites/T".into(),
            "L".into(),
            "/sites/T/Shared Documents/A".into()
        )
    );
    assert_eq!(place_of(&item, true).2, "");
    assert_eq!(server_path("nothing"), "");
}
