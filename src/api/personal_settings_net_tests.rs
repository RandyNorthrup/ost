// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A personal account's settings requests against the local test server.

use super::*;
use crate::config::Config;
use crate::identity::{AccountIdentity, AccountKind};
use crate::test_support::{MockServer, Reply, signed_in_config};

const MT: &str = "https://teams.live.com/api/mt";
const P2: &str = "8:live:.cid.ca2738c364862c6";
const SYNC_ID: &str = "0a1b2c3d-0000-1111-2222-333344445555";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-the-picture";

/// A personal account signed in (its middle-tier token is its access
/// token, "test-access").
fn personal() -> Config {
    let mut c = signed_in_config();
    c.set_identity(AccountIdentity {
        kind: AccountKind::Personal,
        mri: "8:live:.cid.0000000000000001".into(),
        object_id: "00000000-0000-0000-0001-000000000001".into(),
        tenant_id: None,
        display_name: Some("Pat Personal".into()),
        upn: Some("pat@outlook.test".into()),
    });
    c.set_region_gtms(json!({
        "chatService": "https://teams.live.com/api/chatsvc/consumer",
        "middleTier": MT,
    }));
    c
}

fn authed(req: &crate::test_support::Request) {
    assert_eq!(req.header("authorization"), Some("Bearer test-access"));
    assert_eq!(req.header("x-skypetoken"), Some("test-skype"));
}

#[tokio::test]
async fn privacy_pages_read_your_profile() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/users/me/?"),
        200,
        json!({ "value": { "displayName": "Pat", "searchableByProfile": false, "emailsInfo": [
            { "address": "pat@outlook.test", "searchable": true, "visibility": "Public" },
            { "address": "alt@outlook.test", "visibility": "Private" },
            { "searchable": true }
        ] } }),
    );
    let v = me(&client).await.unwrap();
    assert_eq!(v["displayName"], "Pat");
    assert_eq!(v["searchableByProfile"], false);
    assert_eq!(
        v["emails"],
        json!([
            { "address": "pat@outlook.test", "searchable": true, "visible": true },
            { "address": "alt@outlook.test", "searchable": false, "visible": false }
        ])
    );
    let sent = server.requests_to(&format!("{MT}/beta/users/me/?"));
    authed(&sent[0]);
    assert_eq!(sent[0].query("forceRefresh").as_deref(), Some("true"));
    assert_eq!(sent[0].query("ggEnabled").as_deref(), Some("true"));
}

#[tokio::test]
async fn searchability_and_visibility_changes_are_teams_requests() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "POST",
        &format!("{MT}/beta/users/updateNameAndSkypeAvatar"),
        200,
        json!({}),
    );
    server.on("POST", &format!("{MT}/beta/scd/searchability"), |_| {
        Reply::status(204)
    });
    server.json("PATCH", &format!("{MT}/beta/users/me"), 200, json!({}));

    set_name_searchable(&client, false).await.unwrap();
    set_email_searchable(&client, "pat@outlook.test", true)
        .await
        .unwrap();
    set_email_visible(&client, "pat@outlook.test", false)
        .await
        .unwrap();

    let name = server.requests_to(&format!("{MT}/beta/users/updateNameAndSkypeAvatar"));
    authed(&name[0]);
    assert_eq!(name[0].json(), json!({ "searchableByProfile": false }));
    let search = server.requests_to(&format!("{MT}/beta/scd/searchability"));
    assert_eq!(search[0].query("ggEnabled").as_deref(), Some("true"));
    assert_eq!(
        search[0].json(),
        json!({ "msaEmails": [{ "address": "pat@outlook.test", "searchable": true }], "msaPhones": [] })
    );
    let vis = server.requests_to(&format!("{MT}/beta/users/me"));
    assert_eq!(vis[0].method, "PATCH");
    assert_eq!(vis[0].json()["msaEmails"][0]["visibility"], "Private");

    server.json(
        "POST",
        &format!("{MT}/beta/users/updateNameAndSkypeAvatar"),
        400,
        json!({}),
    );
    let err = set_name_searchable(&client, true).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("beta/users/updateNameAndSkypeAvatar"),
        "{err:#}"
    );
}

#[tokio::test]
async fn analyze_content_is_on_unless_saved_off() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    let path = format!("{MT}/beta/users/me/analyzecontentsettings");
    server.sequence(
        "GET",
        &path,
        vec![
            Reply::json(200, json!({ "isAnalyzeContentSettingsEnabled": false })),
            Reply::status(200),
        ],
    );
    assert!(!analyze_content(&client).await.unwrap());
    // An empty answer reads as on.
    assert!(analyze_content(&client).await.unwrap());
    server.json("POST", &path, 200, json!({}));
    set_analyze_content(&client, true).await.unwrap();
    let posted: Vec<_> = server
        .requests_to(&path)
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(
        posted[0].json(),
        json!({ "isAnalyzeContentSettingsEnabled": true })
    );
}

#[tokio::test]
async fn blocked_users_are_listed_and_unblocked() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/userSettings/blocklist"),
        200,
        json!({ "value": [P2, { "id": "8:live:x", "displayName": "X" }, 5] }),
    );
    assert_eq!(
        blocked(&client).await.unwrap(),
        vec![
            json!({ "mri": P2, "name": "" }),
            json!({ "mri": "8:live:x", "name": "X" })
        ]
    );
    server.json(
        "POST",
        &format!("{MT}/beta/userSettings/blocklist/manage"),
        202,
        json!({}),
    );
    unblock(&client, P2).await.unwrap();
    let sent = server.requests_to(&format!("{MT}/beta/userSettings/blocklist/manage"));
    assert_eq!(sent[0].json(), json!({ "remove": [P2] }));
    assert_eq!(sent[0].query("ggEnabled").as_deref(), Some("true"));

    let before = server.requests().len();
    assert!(unblock(&client, "28:bot").await.is_err());
    assert!(
        unblock(&client, &format!("8:{}", "x".repeat(250)))
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn contact_syncs_are_listed_and_turned_on_and_off() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/syncSettings"),
        200,
        json!({ "value": [
            { "id": SYNC_ID, "source": "Outlook", "accountId": "pat@outlook.test", "isSyncAllowed": true },
            { "id": "skype", "source": "Skype" }
        ] }),
    );
    assert_eq!(
        contact_syncs(&client).await.unwrap(),
        vec![
            json!({ "id": SYNC_ID, "source": "Outlook", "account": "pat@outlook.test", "synced": true })
        ]
    );

    server.json(
        "PATCH",
        &format!("{MT}/beta/contacts/syncSettings"),
        200,
        json!({}),
    );
    // The pull after Sync fails: the change still stands.
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/sync/outlook"),
        500,
        json!({}),
    );
    set_contact_sync(&client, SYNC_ID, "Outlook", "pat+1@outlook.test", true)
        .await
        .unwrap();
    set_contact_sync(&client, SYNC_ID, "Outlook", "pat@outlook.test", false)
        .await
        .unwrap();
    let patches: Vec<_> = server
        .requests_to(&format!("{MT}/beta/contacts/syncSettings"))
        .into_iter()
        .filter(|r| r.method == "PATCH")
        .collect();
    assert_eq!(patches.len(), 2);
    authed(&patches[0]);
    assert_eq!(
        patches[0].header("x-ms-client-caller"),
        Some("privacy-settings-container")
    );
    assert_eq!(patches[0].header("if-match"), Some(""));
    assert_eq!(
        patches[0].header("content-type"),
        Some("application/json;charset=UTF-8")
    );
    assert_eq!(
        patches[0].json(),
        json!([{ "accountId": "pat+1@outlook.test", "isSyncAllowed": true, "source": "Outlook", "id": SYNC_ID }])
    );
    assert_eq!(patches[1].json()[0]["isSyncAllowed"], false);
    // Only Sync pulls the contacts in, for that account.
    let pulls = server.requests_to(&format!("{MT}/beta/contacts/sync/outlook"));
    assert_eq!(pulls.len(), 1);
    assert_eq!(
        pulls[0].query("accountid").as_deref(),
        Some("pat+1@outlook.test")
    );
    assert_eq!(pulls[0].query("pagesize").as_deref(), Some("300"));

    server.json(
        "PATCH",
        &format!("{MT}/beta/contacts/syncSettings"),
        409,
        json!({}),
    );
    assert!(
        set_contact_sync(&client, SYNC_ID, "Outlook", "pat@outlook.test", false)
            .await
            .is_err()
    );

    // Checked before anything is sent.
    let before = server.requests().len();
    for (id, source, owner) in [
        (SYNC_ID, "Google", "pat@outlook.test"),
        ("", "Outlook", "pat@outlook.test"),
        ("zz-not-hex", "Outlook", "pat@outlook.test"),
        (SYNC_ID, "Outlook", "no-at-sign"),
        (SYNC_ID, "Outlook", "pat@outlook.test/../x"),
    ] {
        assert!(
            set_contact_sync(&client, id, source, owner, true)
                .await
                .is_err(),
            "{id} {source} {owner}"
        );
    }
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn the_mobile_sync_link_carries_the_claim_code() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/claimcode"),
        200,
        json!({ "claimCode": "A B&C", "uploadLimit": 500 }),
    );
    let v = contact_sync_link(&client).await.unwrap();
    assert_eq!(
        v["link"],
        "https://teams.live.com/l/contact-sync/pat@outlook.test?claimCode=A+B%26C&maxContacts=500&launchAgent=react-native-windows"
    );
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/claimcode"),
        200,
        json!({ "claimCode": "" }),
    );
    let err = contact_sync_link(&client).await.unwrap_err();
    assert!(format!("{err}").contains("no claim code"));
}

#[tokio::test]
async fn the_profile_picture_is_uploaded_as_its_bytes_and_removed() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    let path = format!("{MT}/beta/users/profilePicture");
    server.json("PATCH", &path, 200, json!({}));
    server.on("DELETE", &path, |_| Reply::status(204));
    set_picture(&client, PNG).await.unwrap();
    remove_picture(&client).await.unwrap();
    let sent = server.requests_to(&path);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].method, "PATCH");
    assert_eq!(sent[0].body, PNG);
    authed(&sent[0]);
    assert_eq!(sent[0].header("content-type"), Some("application/json"));
    assert_eq!(
        sent[0].header("x-ms-client-caller"),
        Some("edit-avatar-dialog:updateMsaProfileAvatar")
    );
    assert_eq!(
        sent[0].header("x-ms-client-version"),
        Some(crate::api::tfl_people::TFL_WEB_VERSION)
    );
    assert_eq!(sent[1].method, "DELETE");
    assert_eq!(
        sent[1].header("x-ms-client-caller"),
        Some("edit-avatar-dialog:removeSelfProfilePicture")
    );

    server.json(
        "PATCH",
        &path,
        400,
        json!({ "message": "Unable to process image" }),
    );
    let err = set_picture(&client, PNG).await.unwrap_err();
    assert!(
        format!("{err}").contains("Unable to process image"),
        "{err}"
    );
    server.json("DELETE", &path, 500, json!({}));
    assert!(remove_picture(&client).await.is_err());

    // Not a picture, or too big: nothing is sent.
    let before = server.requests().len();
    assert!(set_picture(&client, b"GIF89a").await.is_err());
    let mut big = vec![0xFF, 0xD8, 0xFF];
    big.resize(PICTURE_MAX_BYTES + 1, 0);
    assert!(set_picture(&client, &big).await.is_err());
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn teams_insider_status_join_and_leave() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/users/insiders/status"),
        200,
        json!({ "value": { "isTeamsInsider": true } }),
    );
    assert!(insider(&client).await.unwrap());
    server.json("POST", &format!("{MT}/beta/users/insiders"), 200, json!({}));
    server.json(
        "DELETE",
        &format!("{MT}/beta/users/insiders"),
        200,
        json!({}),
    );
    set_insider(&client, true).await.unwrap();
    set_insider(&client, false).await.unwrap();
    let methods: Vec<String> = server
        .requests_to(&format!("{MT}/beta/users/insiders"))
        .into_iter()
        .filter(|r| !r.url.contains("/status"))
        .map(|r| r.method)
        .collect();
    assert_eq!(methods, ["POST", "DELETE"]);
}

#[tokio::test]
async fn load_all_has_each_part_that_answered() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/users/me/?"),
        200,
        json!({ "displayName": "Pat" }),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/me/analyzecontentsettings"),
        200,
        json!({ "isAnalyzeContentSettingsEnabled": true }),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/userSettings/blocklist"),
        200,
        json!({ "value": [] }),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/syncSettings"),
        500,
        json!({}),
    );
    server.json(
        "GET",
        &format!("{MT}/beta/users/insiders/status"),
        200,
        json!(false),
    );
    server.json(
        "GET",
        "https://graph.microsoft.com/v1.0/me/drive",
        200,
        json!({ "quota": { "used": 1024, "total": 5368709120u64 } }),
    );
    let v = load_all(&client).await;
    assert_eq!(v["me"]["displayName"], "Pat");
    assert_eq!(v["me"]["searchableByProfile"], true);
    assert_eq!(v["analyzeContent"], true);
    assert_eq!(v["blocked"], json!([]));
    assert!(v.get("contactSyncs").is_none());
    assert_eq!(v["insider"], false);
    assert_eq!(v["storage"]["used"], 1024.0);
    assert_eq!(v["storage"]["total"], 5368709120.0);
    let drive = server.requests_to("https://graph.microsoft.com/v1.0/me/drive");
    assert_eq!(drive[0].query("$select").as_deref(), Some("quota"));
    assert_eq!(drive[0].header("authorization"), Some("Bearer test-graph"));

    // Nothing answers: an empty object.
    server.json("GET", "https://", 503, json!({}));
    assert_eq!(load_all(&client).await, json!({}));
}

#[tokio::test]
async fn a_work_accounts_picture_goes_to_its_middle_tier() {
    // The profile flyout's avatar (Teams' updateTfwProfileAvatar): the same
    // request, to the work account's middle tier, with its bearer only.
    const WORK_MT: &str = "https://teams.microsoft.com/api/mt/amer";
    let server = MockServer::start();
    let client = server.sign_in();
    // (The middle tier's token, minted for the test.)
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-minted", "token_type": "Bearer", "expires_in": 3600}),
    );
    let path = format!("{WORK_MT}/beta/users/profilePicture");
    server.json("PATCH", &path, 200, json!({}));
    server.on("DELETE", &path, |_| Reply::status(204));
    set_picture(&client, PNG).await.unwrap();
    remove_picture(&client).await.unwrap();
    let sent = server.requests_to(&path);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        (sent[0].method.as_str(), sent[0].body.as_slice()),
        ("PATCH", PNG)
    );
    assert_eq!(
        sent[0].header("x-ms-client-caller"),
        Some("edit-avatar-dialog:updateTfwProfileAvatar")
    );
    assert_eq!(sent[0].header("x-skypetoken"), None);
    assert_eq!(sent[0].header("x-ms-client-version"), None);
    assert_eq!(sent[1].method, "DELETE");
}

#[tokio::test]
async fn a_work_account_has_none_of_these() {
    let server = MockServer::start();
    let client = server.sign_in();
    let err = me(&client).await.unwrap_err();
    assert!(format!("{err}").contains("Not a personal account"));
    assert!(insider(&client).await.is_err());
    assert!(
        set_contact_sync(&client, SYNC_ID, "Outlook", "a@b.test", true)
            .await
            .is_err()
    );
    assert!(server.requests().is_empty());
}
