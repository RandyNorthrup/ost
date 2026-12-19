// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams free's People requests against the local test server.

use super::*;
use crate::config::Config;
use crate::identity::{AccountIdentity, AccountKind};
use crate::test_support::{MockServer, Reply, signed_in_config};

const MT: &str = "https://teams.live.com/api/mt";
const ME: &str = "8:live:.cid.0000000000000001";
const P2: &str = "8:live:.cid.ca2738c364862c6";
const WORK: &str = "8:orgid:4287e791-1b98-4963-8b94-281c50472683";

/// A personal account signed in (its middle-tier token is its access
/// token, "test-access").
fn personal() -> Config {
    let mut c = signed_in_config();
    c.set_identity(AccountIdentity {
        kind: AccountKind::Personal,
        mri: ME.into(),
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

fn mt_headers(req: &crate::test_support::Request, caller: &str) {
    assert_eq!(req.header("authorization"), Some("Bearer test-access"));
    assert_eq!(req.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(req.header("x-ms-client-type"), Some("cdlworker"));
    assert_eq!(req.header("x-ms-client-caller"), Some(caller));
}

#[tokio::test]
async fn contacts_come_from_the_buddy_list_with_profile_names() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/buddylist"),
        200,
        json!({ "value": [{ "id": "TflContacts", "groupType": "TflContacts", "buddies": [
            { "mri": P2, "displayName": P2 },
            { "mri": WORK, "displayName": "", "isFederated": true },
            { "mri": "8:tfloffnetwork:email:sam@example.test", "displayName": "Sam" }
        ] }] }),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({ "value": [{ "mri": P2, "displayName": "Pat Two", "emailsInfo": [{ "address": "two@outlook.test" }] }] }),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchFederated"),
        200,
        json!({ "value": [{ "mri": WORK, "displayName": "Worker", "email": "worker@contoso.test" }] }),
    );

    let list = contacts(&client).await.unwrap();
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].name, "Pat Two");
    assert_eq!(list[0].email, "two@outlook.test");
    assert_eq!(list[1].name, "Worker");
    assert_eq!(list[1].email, "worker@contoso.test");
    assert!(list[1].federated);
    assert!(list[2].off_network);
    assert_eq!(list[2].email, "sam@example.test");

    let get = server.requests_to(&format!("{MT}/beta/contacts/buddylist"));
    mt_headers(&get[0], "ContactsApp:getBuddyList");
    assert_eq!(get[0].query("ggEnabled").as_deref(), Some("true"));
    assert_eq!(get[0].query("migrationRequested").as_deref(), Some("true"));
    assert_eq!(
        get[0].query("federatedContactsSupported").as_deref(),
        Some("true")
    );
    // The off-network contact isn't looked up.
    let short = server.requests_to(&format!("{MT}/beta/users/fetchShortProfile"));
    assert_eq!(short[0].json(), json!([P2]));
    let fed = server.requests_to(&format!("{MT}/beta/users/fetchFederated"));
    assert_eq!(fed[0].json(), json!([WORK]));
}

#[tokio::test]
async fn contacts_keep_going_without_profiles_and_an_empty_answer_is_none() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/buddylist"),
        200,
        json!({ "value": [{ "id": "TflContacts", "buddies": [{ "mri": P2, "displayName": "Kept" }] }] }),
    );
    server.json("POST", &format!("{MT}/beta/users/"), 500, json!({}));
    let list = contacts(&client).await.unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Kept");

    // No body at all: no contacts, no profile lookup.
    server.on("GET", &format!("{MT}/beta/contacts/buddylist"), |_| {
        Reply::text(200, " ")
    });
    let before = server.requests_to(&format!("{MT}/beta/users/")).len();
    assert!(contacts(&client).await.unwrap().is_empty());
    assert_eq!(
        server.requests_to(&format!("{MT}/beta/users/")).len(),
        before
    );

    // Off-network contacts only: no profile lookup either.
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/buddylist"),
        200,
        json!({ "value": [{ "id": "TflContacts", "buddies": [{ "mri": "8:tfloffnetwork:phone:+15550100" }] }] }),
    );
    let list = contacts(&client).await.unwrap();
    assert_eq!(list[0].phone, "+15550100");
    assert_eq!(
        server.requests_to(&format!("{MT}/beta/users/")).len(),
        before
    );

    // Errors: refused, and a body that isn't JSON.
    server.json(
        "GET",
        &format!("{MT}/beta/contacts/buddylist"),
        503,
        json!({}),
    );
    let err = contacts(&client).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("ContactsApp:getBuddyList"),
        "{err:#}"
    );
    server.on("GET", &format!("{MT}/beta/contacts/buddylist"), |_| {
        Reply::text(200, "not json")
    });
    assert!(contacts(&client).await.is_err());
}

#[tokio::test]
async fn the_block_list_is_read_and_changed() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "GET",
        &format!("{MT}/beta/userSettings/blocklist"),
        200,
        json!({ "value": [P2, { "mri": WORK }, "28:bot"] }),
    );
    assert_eq!(blocked(&client).await.unwrap(), vec![P2, WORK]);
    let get = server.requests_to(&format!("{MT}/beta/userSettings/blocklist"));
    mt_headers(&get[0], "ContactsApp:getBlockList");
    assert_eq!(get[0].query("ggEnabled").as_deref(), Some("true"));

    // (Teams answers 202 with a status, or nothing.)
    server.sequence(
        "POST",
        &format!("{MT}/beta/userSettings/blocklist/manage"),
        vec![
            Reply::json(202, json!({ "value": { "status": "InProgress" } })),
            Reply::status(204),
        ],
    );
    set_blocked(&client, P2, true).await.unwrap();
    set_blocked(&client, P2, false).await.unwrap();
    let sent = server.requests_to(&format!("{MT}/beta/userSettings/blocklist/manage"));
    assert_eq!(sent.len(), 2);
    mt_headers(&sent[0], "ContactsApp:blockUnblockContact");
    assert_eq!(sent[0].json(), json!({ "add": [P2] }));
    assert_eq!(sent[1].json(), json!({ "remove": [P2] }));

    server.json(
        "POST",
        &format!("{MT}/beta/userSettings/blocklist/manage"),
        403,
        json!({}),
    );
    assert!(set_blocked(&client, P2, true).await.is_err());
    server.json(
        "GET",
        &format!("{MT}/beta/userSettings/blocklist"),
        500,
        json!({}),
    );
    assert!(blocked(&client).await.is_err());

    // Not a person: nothing is sent.
    let before = server.requests().len();
    for bad in ["28:bot", "8:live:a/b", "8:live:a?b", "8:"] {
        assert!(set_blocked(&client, bad, true).await.is_err(), "{bad}");
        assert!(forget(&client, bad).await.is_err(), "{bad}");
        assert!(add(&client, bad).await.is_err(), "{bad}");
    }
    assert!(
        set_blocked(&client, &format!("8:live:{}", "x".repeat(300)), true)
            .await
            .is_err()
    );
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn delete_blocks_then_removes_from_the_group() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "POST",
        &format!("{MT}/beta/userSettings/blocklist/manage"),
        202,
        json!({}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/contacts/buddylist/TflContacts/managebuddies"),
        200,
        json!({ "id": "TflContacts", "buddies": [] }),
    );
    delete(&client, P2).await.unwrap();
    let sent: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(sent.len(), 2);
    assert!(sent[0].url.contains("/blocklist/manage"));
    assert_eq!(sent[0].json(), json!({ "add": [P2] }));
    assert!(sent[1].url.contains("/managebuddies"));
    mt_headers(&sent[1], "ContactsApp:deleteContact");
    assert_eq!(sent[1].query("skipBuddylistFetch").as_deref(), Some("true"));
    assert_eq!(
        sent[1].json(),
        json!({ "delete": [{ "mri": P2, "displayName": P2 }] })
    );

    // A refused block stops the delete before the group changes.
    server.json(
        "POST",
        &format!("{MT}/beta/userSettings/blocklist/manage"),
        500,
        json!({}),
    );
    let groups = server
        .requests_to(&format!("{MT}/beta/contacts/buddylist/TflContacts"))
        .len();
    assert!(delete(&client, P2).await.is_err());
    assert_eq!(
        server
            .requests_to(&format!("{MT}/beta/contacts/buddylist/TflContacts"))
            .len(),
        groups
    );
}

#[tokio::test]
async fn add_puts_them_in_the_contacts_group_with_their_name() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "POST",
        &format!("{MT}/beta/users/fetchShortProfile"),
        200,
        json!({ "value": [{ "mri": P2, "displayName": "Pat Two" }] }),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/contacts/buddylist/TflContacts/managebuddies"),
        200,
        json!({}),
    );
    add(&client, P2).await.unwrap();
    let sent = server.requests_to(&format!("{MT}/beta/contacts/buddylist/TflContacts"));
    assert_eq!(
        sent[0].json(),
        json!({ "add": [{ "mri": P2, "displayName": "Pat Two" }] })
    );
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
}

#[tokio::test]
async fn report_a_concern_posts_to_the_groups_service() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-groups", "token_type": "Bearer", "expires_in": 3600 }),
    );
    server.json(
        "POST",
        "https://teams.live.com/api/groups/v1/users/",
        200,
        json!({}),
    );
    let long = "n".repeat(REPORT_NOTES_MAX + 5);
    report_user(&client, P2, "Fraud", &long).await.unwrap();
    let sent = server.requests_to("https://teams.live.com/api/groups/v1/users/");
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].path(),
        "/api/groups/v1/users/8%3Alive%3A.cid.ca2738c364862c6/report"
    );
    assert_eq!(sent[0].header("x-ms-mask-identity"), Some("false"));
    assert_eq!(sent[0].header("x-ms-client-type"), Some("cdlworker"));
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
    let body = sent[0].json();
    assert_eq!(body["concernCategory"], "Fraud");
    assert_eq!(body["notes"].as_str().unwrap().len(), REPORT_NOTES_MAX);

    // Refused by the service; a reason Teams doesn't offer isn't sent.
    server.json(
        "POST",
        "https://teams.live.com/api/groups/v1/users/",
        403,
        json!({}),
    );
    let err = report_user(&client, P2, "Other", "").await.unwrap_err();
    assert!(format!("{err:#}").contains("Report a concern"), "{err:#}");
    let before = server.requests().len();
    assert!(report_user(&client, P2, "Spam", "").await.is_err());
    assert!(report_user(&client, "nobody", "Other", "").await.is_err());
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn report_a_concern_needs_a_personal_account() {
    let server = MockServer::start();
    let client = server.sign_in();
    let err = report_user(&client, P2, "Other", "x").await.unwrap_err();
    assert!(format!("{err}").contains("Not a personal account"));
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn invite_link_is_the_join_templates_url() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal());
    server.json(
        "POST",
        &format!("{MT}/beta/join/template"),
        200,
        json!({ "joinUrl": "https://teams.live.com/l/invite/FEAabc?v=g1", "template": "…" }),
    );
    assert_eq!(
        invite_link(&client).await.unwrap(),
        "https://teams.live.com/l/invite/FEAabc?v=g1"
    );
    let sent = server.requests_to(&format!("{MT}/beta/join/template"));
    assert_eq!(sent[0].json(), json!({ "messageType": "general" }));
    assert_eq!(sent[0].header("x-ms-client-type"), Some("web"));
    assert_eq!(sent[0].header("x-ms-client-version"), Some(TFL_WEB_VERSION));
    assert_eq!(sent[0].header("x-ms-client-caller"), Some(""));
    let lang = sent[0].header("x-client-ui-language").unwrap();
    assert!(!lang.is_empty() && !lang.contains('_'), "{lang}");
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-access"));

    // Another host's link is refused; so is an error answer.
    server.json(
        "POST",
        &format!("{MT}/beta/join/template"),
        200,
        json!({ "joinUrl": "https://evil.example/l/invite/x" }),
    );
    assert!(invite_link(&client).await.is_err());
    server.json("POST", &format!("{MT}/beta/join/template"), 500, json!({}));
    let err = invite_link(&client).await.unwrap_err();
    assert!(format!("{err:#}").contains("Invite link"), "{err:#}");
}

#[tokio::test]
async fn no_middle_tier_is_an_error_before_any_request() {
    let server = MockServer::start();
    let mut c = personal();
    c.set_region_gtms(json!({ "chatService": "https://teams.live.com/api/chatsvc/consumer" }));
    let client = server.sign_in_with(c);
    assert!(contacts(&client).await.is_err());
    assert!(blocked(&client).await.is_err());
    assert!(invite_link(&client).await.is_err());
    assert!(server.requests().is_empty());
}
