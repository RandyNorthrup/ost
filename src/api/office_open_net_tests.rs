// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Opening Word, Excel and PowerPoint files as Teams does, against the
//! test server (TASK-0532).

use super::*;
use crate::test_support::MockServer;
use serde_json::{Value, json};

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn item(name: &str) -> Value {
    json!({"name": name, "webDavUrl": format!("https://contoso-my.sharepoint.com/personal/u/Documents/{name}"),
        "webUrl": "https://contoso-my.sharepoint.com/personal/u/x",
        "sharepointIds": {"listItemUniqueId": "{A86708F4-3A18-4EA3-AB6D-2D698DABC45F}", "siteUrl": "https://contoso-my.sharepoint.com/personal/u"}})
}

#[tokio::test]
async fn a_file_by_its_ids_opens_in_its_office_app() {
    let server = MockServer::start();
    let client = server.sign_in();
    let route = format!("{GRAPH}/drives/b!d1/items/01ITEM.x");
    server.json("GET", &route, 200, item("Plan.docx"));
    let v = open_info(&client, "", "b!d1", "01ITEM.x", "")
        .await
        .unwrap();
    assert_eq!(v["appId"], WORD);
    assert_eq!(v["appName"], "Word");
    assert_eq!(v["entityId"], "MyNotebook");
    assert_eq!(v["ctx"], "rwc");
    assert_eq!(v["title"], "Plan.docx");
    // Without a caller, Teams' own OneDrive app's id.
    assert_eq!(
        v["serviceName"],
        "teamsSdk_5af6a76b-40fc-4ba1-af29-8f49b08e44fd_ns"
    );
    let sub: Value = serde_json::from_str(v["subEntityId"].as_str().unwrap()).unwrap();
    assert_eq!(sub["fileId"], "a86708f4-3a18-4ea3-ab6d-2d698dabc45f");
    assert_eq!(
        sub["objectUrl"],
        "https://contoso-my.sharepoint.com/personal/u/Documents/Plan.docx"
    );
    assert_eq!(
        sub["siteUrl"],
        "https://contoso-my.sharepoint.com/personal/u"
    );
    let sent = &server.requests_to(&route)[0];
    assert_eq!(
        sent.query("$select").as_deref(),
        Some("name,webDavUrl,webUrl,sharepointIds")
    );
    assert_eq!(sent.header("authorization"), Some("Bearer test-graph"));
}

#[tokio::test]
async fn a_file_by_its_address_is_looked_up_as_a_share() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", &format!("{GRAPH}/shares/"), 200, item("Budget.XLSX"));
    let url = "https://contoso.sharepoint.com/:x:/r/sites/T/Budget.xlsx";
    // Ids that could change the path aren't used: the address is.
    let v = open_info(&client, url, "b!d1", "../x", "caller-app")
        .await
        .unwrap();
    assert_eq!(
        (v["appId"].as_str(), v["appName"].as_str()),
        (Some(EXCEL), Some("Excel"))
    );
    assert_eq!(v["serviceName"], "teamsSdk_caller-app_ns");
    let sub: Value = serde_json::from_str(v["subEntityId"].as_str().unwrap()).unwrap();
    assert_eq!(sub["serviceName"], "teamsSdk_caller-app_ns");
    assert_eq!(sub["fileType"], "xlsx");
    let sent = &server.requests_to(&format!("{GRAPH}/shares/"))[0];
    assert_eq!(
        sent.path(),
        format!(
            "/v1.0/shares/{}/driveItem",
            crate::api::drive::share_id(url)
        )
    );
    assert_eq!(
        sent.query("$select").as_deref(),
        Some("name,webDavUrl,webUrl,sharepointIds")
    );
}

#[tokio::test]
async fn files_office_cant_open_are_refused() {
    let server = MockServer::start();
    let client = server.sign_in();
    let route = format!("{GRAPH}/drives/b!d1/items/01ITEM");
    let err = |r: anyhow::Result<Value>| format!("{:#}", r.unwrap_err());

    // No ids and no https address: nothing is asked.
    assert!(
        err(open_info(&client, &format!("{}://x/a.docx", "http"), "", "", "").await)
            .contains("No file address")
    );
    assert!(server.requests().is_empty());

    server.json("GET", &route, 200, item("notes.txt"));
    assert!(
        err(open_info(&client, "", "b!d1", "01ITEM", "").await)
            .contains("Not a Word, Excel or PowerPoint file")
    );
    server.json("GET", &route, 200, json!({"name": "deck.pptx"}));
    assert!(
        err(open_info(&client, "", "b!d1", "01ITEM", "").await)
            .contains("isn't in SharePoint or OneDrive")
    );
    server.json(
        "GET",
        &route,
        404,
        json!({"error": {"code": "itemNotFound"}}),
    );
    assert!(err(open_info(&client, "", "b!d1", "01ITEM", "").await).contains("404"));
}

#[test]
fn every_office_extension_has_its_app() {
    for (name, app) in [
        ("a.doc", WORD),
        ("a.rtf", WORD),
        ("a.odt", WORD),
        ("a.csv", EXCEL),
        ("a.xlsb", EXCEL),
        ("a.ppsx", POWERPOINT),
        ("a.odp", POWERPOINT),
    ] {
        assert_eq!(app_for(name).map(|a| a.0), Some(app), "{name}");
    }
    assert_eq!(app_for("deck.PPTX").map(|a| a.1), Some("PowerPoint"));
    let s = sub_entity("noext", "id", "o", "s", "c");
    assert_eq!(s["fileType"], "");
    assert_eq!(s["fileId"], "id");
}
