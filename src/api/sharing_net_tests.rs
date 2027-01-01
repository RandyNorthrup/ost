// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Network tests for the share dialog's SharePoint calls, against the
//! local test server (docs/testing/coverage.md).

use super::*;
use crate::test_support::{MockServer, Reply};

/// Answers the token endpoint with a SharePoint token. Each test uses a
/// host of its own, so the token it gets is minted here, not kept from
/// another test.
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600}),
    );
}

/// A link password made at run time: tests never carry a fixed credential.
fn test_password() -> String {
    let mut b = [0u8; 12];
    getrandom::fill(&mut b).unwrap();
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn item(host: &str) -> ItemRef {
    ItemRef {
        site: format!("https://{host}/personal/a_b_com/"),
        list: "{0e0a18f3-101b-4090-a53e-1e24c4d98efd}".into(),
        item: "f8d1feba-9776-4860-85bf-de05ef77a4ad".into(),
    }
}

fn method_prefix(host: &str, name: &str) -> String {
    format!(
        "https://{host}/personal/a_b_com/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)/{name}"
    )
}

#[tokio::test]
async fn info_posts_get_sharing_information_with_a_site_token() {
    let host = "ostd-share-info.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let prefix = method_prefix(host, "GetSharingInformation");
    server.json(
        "POST",
        &prefix,
        200,
        json!({"d": {"displayName": "f.txt", "tenantDisplayName": "T", "directUrl": "https://d",
            "permissionsInformation": {
                "siteAdmins": {"results": [{"principal": {"name": "Owner", "email": "o@x", "loginName": "i:0#.f|membership|o@x"}}]},
                "principals": {"results": [
                    {"principal": {"name": "Owner again", "email": "o@x", "loginName": "I:0#.F|MEMBERSHIP|O@X"}, "role": 2},
                    {"principal": {"name": "No login", "email": "n@x", "loginName": ""}, "role": 2},
                    {"principal": {"name": "Viewer", "email": "v@x", "loginName": "i:0#.f|membership|v@x"}}
                ]},
                "links": [
                    {"linkDetails": {"Url": "https://l/view", "LinkKind": 2, "ShareId": "s1"}, "linkMembers": [
                        {"name": "Viewer", "email": "v@x", "loginName": "i:0#.f|membership|v@x"}
                    ]},
                    {"linkDetails": {"Url": "https://l/edit", "LinkKind": 3, "ShareId": "s2", "RequiresPassword": true, "Expiration": "2027-01-01"}}
                ]
            }
        }}),
    );
    let info = info(&item(host)).await.unwrap();
    assert_eq!(
        (
            info.name.as_str(),
            info.tenant.as_str(),
            info.direct_url.as_str()
        ),
        ("f.txt", "T", "https://d")
    );
    // No default scope in the reply: the organisation's.
    assert_eq!(
        (info.default_scope, info.default_edit, info.default_existing),
        (1, false, false)
    );
    // A link's edit role comes from its kind when IsEditLink is missing.
    assert_eq!(
        info.links
            .iter()
            .map(|l| (l.kind, l.scope, l.edit, l.requires_password))
            .collect::<Vec<_>>(),
        [(2, 1, false, false), (3, 1, true, true)]
    );
    assert_eq!(info.links[1].expiration, "2027-01-01");
    // Owner once (highest role kept, direct), the link member then
    // direct viewer (one person), no one without a login.
    assert_eq!(
        info.people
            .iter()
            .map(|p| (p.name.as_str(), p.role, p.direct))
            .collect::<Vec<_>>(),
        [("Owner", 3, true), ("Viewer", 1, true)]
    );

    let sent = server.requests_to(&prefix);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        sent[0].header("accept"),
        Some("application/json;odata=verbose")
    );
    assert_eq!(
        sent[0].header("content-type"),
        Some("application/json;odata=verbose")
    );
    assert_eq!(
        sent[0].query("@a1").as_deref(),
        Some("'0e0a18f3-101b-4090-a53e-1e24c4d98efd'")
    );
    assert_eq!(
        sent[0].query("$Expand").as_deref(),
        Some("pickerSettings,permissionsInformation,sharingLinkTemplates")
    );
    assert_eq!(
        sent[0].json(),
        json!({"request": {"maxPrincipalsToReturn": 100, "maxLinkMembersToReturn": 100}})
    );
    // The token was minted for the file's SharePoint host.
    let token = server.requests_to("https://login.microsoftonline.com/");
    assert_eq!(token.len(), 1);
    assert!(
        token[0]
            .text()
            .contains("ostd-share-info.sharepoint.com%2F.default")
    );
}

#[tokio::test]
async fn sharepoint_errors_carry_its_message() {
    let host = "ostd-share-errors.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        &method_prefix(host, "GetSharingInformation"),
        403,
        json!({"error": {"code": "-2147024891", "message": {"lang": "en-US", "value": "Access denied."}}}),
    );
    let e = info(&item(host)).await.unwrap_err().to_string();
    assert!(e.contains("403"), "{e}");
    assert!(e.ends_with("Access denied."), "{e}");

    // A reply that isn't JSON: its first 200 characters.
    let long = "x".repeat(300);
    server.on("POST", &method_prefix(host, "ShareObject"), move |_| {
        Reply::text(500, &long)
    });
    let e = send(&item(host), &[], true, "m")
        .await
        .unwrap_err()
        .to_string();
    assert_eq!(
        e,
        format!("SharePoint 500 Internal Server Error: {}", "x".repeat(200))
    );

    // Not a SharePoint address: refused before any request.
    let before = server.requests().len();
    let bad = ItemRef {
        site: "https://example.com/sites/x".into(),
        ..item(host)
    };
    assert!(
        info(&bad)
            .await
            .unwrap_err()
            .to_string()
            .contains("Not a SharePoint address")
    );
    assert!(
        get(&format!("{}://x.sharepoint.com/a", "http"))
            .await
            .is_err()
    );
    assert!(delete("https://evil.example/a").await.is_err());
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn send_shares_with_people_and_reports_sharepoints_error() {
    let host = "ostd-share-send.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let prefix = method_prefix(host, "ShareObject");
    server.json("POST", &prefix, 200, json!({"d": {"ErrorMessage": null}}));
    let who = picker_entry("OST-Test2@x.com", "", "oid-2");
    assert_eq!(who["DisplayText"], "OST-Test2@x.com");
    assert_eq!(who["Key"], "i:0#.f|membership|ost-test2@x.com");
    send(&item(host), std::slice::from_ref(&who), true, "Have a look")
        .await
        .unwrap();
    let body = server.requests_to(&prefix)[0].json();
    assert_eq!(body["roleValue"], "role:1073741827");
    assert_eq!(body["emailBody"], "Have a look");
    assert_eq!(body["peoplePickerInput"], format!("[{who}]"));

    server.json(
        "POST",
        &prefix,
        200,
        json!({"d": {"ErrorMessage": "Couldn't send the invitation.", "StatusCode": -7}}),
    );
    let e = send(&item(host), &[], false, "").await.unwrap_err();
    assert_eq!(e.to_string(), "Couldn't send the invitation.");
    // (The log: no words of SharePoint's.)
    assert_eq!(
        crate::api::client::log_error(&e, 200),
        "SharePoint refused: -7"
    );
    // A reply without "d" is read as it is.
    server.json("POST", &prefix, 200, json!({"ErrorMessage": ""}));
    send(&item(host), &[], false, "").await.unwrap();
}

#[tokio::test]
async fn links_are_made_and_deleted() {
    let host = "ostd-share-links.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let pw = test_password();
    let prefix = method_prefix(host, "ShareLink");
    server.json(
        "POST",
        &prefix,
        200,
        json!({"d": {"ShareLink": {"sharingLinkInfo": {"Url": "https://l/new", "ShareId": "id-1"}}}}),
    );
    assert_eq!(
        create_link(&item(host), 0, true, "2027-01-01T00:00:00Z", &pw)
            .await
            .unwrap(),
        ("https://l/new".to_string(), "id-1".to_string())
    );
    let body = server.requests_to(&prefix)[0].json();
    assert_eq!(
        body["request"]["settings"],
        json!({"allowAnonymousAccess": true, "linkKind": 5, "expiration": "2027-01-01T00:00:00Z", "role": 2,
            "restrictShareMembership": false, "updatePassword": true, "password": pw, "scope": 0, "nav": ""})
    );
    // File request: the upload-only link.
    let who = picker_entry("p@x.com", "P", "o");
    assert_eq!(
        file_request(&item(host), "Send me", std::slice::from_ref(&who), "Please")
            .await
            .unwrap()
            .0,
        "https://l/new"
    );
    let body = server.requests_to(&prefix)[1].json();
    assert_eq!(body["request"]["settings"]["linkKind"], 6);
    assert_eq!(body["request"]["settings"]["description"], "Send me");
    assert_eq!(body["request"]["emailData"]["body"], "Please");

    // No link in the reply.
    server.json("POST", &prefix, 200, json!({"d": {}}));
    assert_eq!(
        create_link_for(&item(host), &json!({}))
            .await
            .unwrap_err()
            .to_string(),
        "No link came back"
    );
    assert_eq!(
        file_request(&item(host), "x", &[], "")
            .await
            .unwrap_err()
            .to_string(),
        "Something went wrong, please try again"
    );

    let unshare = method_prefix(host, "UnshareLink");
    server.json("POST", &unshare, 200, json!({"d": {"UnshareLink": null}}));
    delete_link(&item(host), 3, "id-1").await.unwrap();
    assert_eq!(
        server.requests_to(&unshare)[0].json(),
        json!({"linkKind": 3, "shareId": "id-1"})
    );
}

#[tokio::test]
async fn a_link_is_changed_in_place() {
    use super::super::shared_link::{Change, change};
    let host = "ostd-share-change.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let prefix = method_prefix(host, "ShareLink");
    server.json(
        "POST",
        &prefix,
        200,
        json!({"d": {"ShareLink": {"sharingLinkInfo": {"Url": "https://l/old", "ShareId": "id-1"}}}}),
    );
    // What the dialog sends for "Can view" on a specific people link.
    let c: Change = serde_json::from_value(
        json!({"share_id": "id-1", "kind": 6, "scope": 2, "role": 1, "expiration": "", "password": ""}),
    )
    .unwrap();
    change(&item(host), &c).await.unwrap();
    let sent = server.requests_to(&prefix)[0].json();
    let settings = &sent["request"]["settings"];
    assert_eq!(
        (&settings["shareId"], &settings["role"], &settings["scope"]),
        (&json!("id-1"), &json!(1), &json!(2))
    );
    // Without its id SharePoint would make another link: nothing is sent.
    assert!(change(&item(host), &Change::default()).await.is_err());
    assert_eq!(server.requests_to(&prefix).len(), 1);
}

#[test]
fn link_bodies_follow_scope_and_role() {
    // No password: an empty one, made at run time rather than a literal.
    let none = String::new();
    assert_eq!(link_kind(0, false), 4);
    assert_eq!(link_kind(1, true), 3);
    assert_eq!(link_kind(2, true), 6);
    let b = share_link_body(4, false, "2027-02-02", &none);
    assert_eq!(b["request"]["settings"]["expiration"], "2027-02-02");
    assert_eq!(b["request"]["settings"]["role"], 1);
    // Only "People currently in this chat" names its people.
    let who = picker_entry("a@x", "A", "o");
    let chat = compose_link_body(4, true, "", &none, std::slice::from_ref(&who));
    assert_eq!(chat["request"]["peoplePickerInput"], format!("[{who}]"));
    assert!(
        compose_link_body(1, true, "", &none, std::slice::from_ref(&who))["request"]
            .get("peoplePickerInput")
            .is_none()
    );
    assert!(
        compose_link_body(4, true, "", &none, &[])["request"]
            .get("peoplePickerInput")
            .is_none()
    );
    assert!(parse_picker(&json!({})).is_empty());
    assert!(parse_picker(&json!({"d": {"ClientPeoplePickerSearchUser": "not json"}})).is_empty());
    // An empty reply reads as nothing at all.
    assert_eq!(
        parse_info(&json!({})),
        Info {
            default_scope: 1,
            ..Default::default()
        }
    );
}

#[tokio::test]
async fn the_picker_searches_people_on_the_site() {
    let host = "ostd-share-picker.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let url = format!(
        "https://{host}/sites/T/_api/SP.UI.ApplicationPages.ClientPeoplePickerWebServiceInterface.ClientPeoplePickerSearchUser"
    );
    server.json(
        "POST",
        &url,
        200,
        json!({"d": {"ClientPeoplePickerSearchUser": "[{\"Key\":\"k1\",\"DisplayText\":\"OST Test 2\"}]"}}),
    );
    let found = search_people(&format!("https://{host}/sites/T/"), "ost")
        .await
        .unwrap();
    assert_eq!(found, [json!({"Key": "k1", "DisplayText": "OST Test 2"})]);
    let q = &server.requests_to(&url)[0].json()["queryParams"];
    assert_eq!(q["QueryString"], "ost");
    assert_eq!(q["MaximumEntitySuggestions"], 30);
    assert_eq!(q["QuerySettings"]["IsSharing"], true);
}

#[tokio::test]
async fn access_checks_and_roles() {
    let host = "ostd-share-access.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let check = method_prefix(host, "CheckPermissions");
    server.json(
        "POST",
        &check,
        200,
        json!({"d": {"CheckPermissions": {"results": [
            {"inputEntity": "i:0#.f|membership|a@x.com", "hasAccess": true},
            {"inputEntity": "i:0#.f|membership|b@x.com"}
        ]}}}),
    );
    assert_eq!(
        check_access(&item(host), &["A@x.com".into(), "b@x.com".into()])
            .await
            .unwrap(),
        [
            ("a@x.com".to_string(), true),
            ("b@x.com".to_string(), false)
        ]
    );
    assert_eq!(
        server.requests_to(&check)[0].json(),
        json!({"recipients": [{"email": "i:0#.f|membership|a@x.com"}, {"email": "i:0#.f|membership|b@x.com"}]})
    );

    let role = method_prefix(host, "UpdateDocumentSharingInfo");
    server.json("POST", &role, 200, json!({"d": {}}));
    set_role(&item(host), "i:0#.f|membership|b@x.com", 2)
        .await
        .unwrap();
    let body = server.requests_to(&role)[0].json();
    assert_eq!(
        body["userRoleAssignments"],
        json!([{"UserId": "i:0#.f|membership|b@x.com", "Role": 2}])
    );
    assert_eq!(body["additiveMode"], false);
}

#[tokio::test]
async fn stop_sharing_names_the_library_root() {
    let host = "ostd-share-stop.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let root = format!(
        "https://{host}/personal/a_b_com/_api/web/lists(guid'0e0a18f3-101b-4090-a53e-1e24c4d98efd')/RootFolder"
    );
    server.json(
        "GET",
        &root,
        200,
        json!({"d": {"ServerRelativeUrl": "/personal/a_b_com/Documents"}}),
    );
    let unshare = method_prefix(host, "UnshareObject");
    server.json("POST", &unshare, 200, json!({}));
    stop_sharing(&item(host)).await.unwrap();
    let got = server.requests_to(&root);
    assert_eq!(
        got[0].query("$select").as_deref(),
        Some("ServerRelativeUrl")
    );
    assert_eq!(
        got[0].header("accept"),
        Some("application/json;odata=verbose")
    );
    assert_eq!(
        server.requests_to(&unshare)[0].json(),
        json!({"url": format!("https://{host}/personal/a_b_com/Documents")})
    );

    // The root can't be read: nothing is unshared.
    server.json("GET", &root, 404, json!({}));
    let e = stop_sharing(&item(host)).await.unwrap_err().to_string();
    assert!(e.starts_with("SharePoint 404"), "{e}");
    assert_eq!(server.requests_to(&unshare).len(), 1);
}

#[tokio::test]
async fn get_delete_and_send_take_the_callers_headers() {
    let host = "ostd-share-raw.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let base = format!("https://{host}/_api/x");
    server.on("GET", &base, |_| Reply::text(200, "not json"));
    // A reply that isn't JSON reads as null.
    assert_eq!(
        get_with(&base, &[("accept", "application/json"), ("x-extra", "1")])
            .await
            .unwrap(),
        Value::Null
    );
    let r = &server.requests_to(&base)[0];
    assert_eq!(r.header("accept"), Some("application/json"));
    assert_eq!(r.header("x-extra"), Some("1"));

    server.on("PATCH", &base, |_| Reply::text(200, "<html>ok</html>"));
    let text = send_text(
        reqwest::Method::PATCH,
        &base,
        &json!({"a": 1}),
        &[("Content-Type", "application/json"), ("if-match", "*")],
    )
    .await
    .unwrap();
    assert_eq!(text, "<html>ok</html>");
    let p = &server.requests_to(&base)[1];
    assert_eq!(p.method, "PATCH");
    assert_eq!(p.header("content-type"), Some("application/json"));
    assert_eq!(p.header("accept"), Some("application/json;odata=verbose"));
    assert_eq!(p.header("if-match"), Some("*"));
    assert_eq!(p.json(), json!({"a": 1}));

    server.on("DELETE", &base, |_| Reply::status(204));
    delete(&base).await.unwrap();
    let d = server
        .requests_to(&base)
        .into_iter()
        .find(|r| r.method == "DELETE")
        .unwrap();
    assert_eq!(d.header("authorization"), Some("Bearer test-sp"));
    server.on("DELETE", &base, |_| Reply::text(409, "locked"));
    assert_eq!(
        delete(&base).await.unwrap_err().to_string(),
        "SharePoint 409 Conflict: locked"
    );
}

#[tokio::test]
async fn people_get_their_directory_ids() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/users/a%40x.com",
        200,
        json!({"id": "oid-a"}),
    );
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/users/b%40x.com",
        404,
        json!({"error": {"code": "Request_ResourceNotFound"}}),
    );
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/users/c%40x.com",
        200,
        json!({}),
    );
    let p = |email: &str| Person {
        email: email.into(),
        login: email.into(),
        ..Default::default()
    };
    let mut info = Info {
        people: vec![p("A@x.com"), p("b@x.com"), p("")],
        links: vec![Link {
            members: vec![p("a@x.com"), p("c@x.com")],
            ..Default::default()
        }],
        ..Default::default()
    };
    with_object_ids(&client, &mut info).await;
    assert_eq!(
        info.people
            .iter()
            .map(|p| p.oid.as_str())
            .collect::<Vec<_>>(),
        ["oid-a", "", ""]
    );
    assert_eq!(
        info.links[0]
            .members
            .iter()
            .map(|p| p.oid.as_str())
            .collect::<Vec<_>>(),
        ["oid-a", ""]
    );
    // Each address asked once, lowercased, with the Graph token.
    let asked = server.requests_to("https://graph.microsoft.com/v1.0/users/");
    assert_eq!(asked.len(), 3);
    assert!(
        asked
            .iter()
            .all(|r| r.header("authorization") == Some("Bearer test-graph")
                && r.query("$select").as_deref() == Some("id"))
    );
}
