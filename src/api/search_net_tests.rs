// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The search page's and the people pickers' requests, against the local
//! test server.

use super::*;
use crate::test_support::{ME_OID, MockServer, Reply, TENANT};
use serde_json::json;

const SEARCH: &str = "https://substrate.office.com/searchservice/api/v2/query";
const SUGGEST: &str =
    "https://substrate.office.com/search/api/v1/suggestions?scenario=peoplepicker.newChat";
const YAMMER: &str = "https://www.yammer.com/graphql";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const MSGS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";

/// A message's address at the chat service (ids escaped as the client
/// sends them).
fn msg_url(thread: &str, id: &str) -> String {
    format!("{MSGS}{}/messages/{id}", crate::api::path_segment(thread))
}

/// Azure AD mints the other audiences' tokens from the stored sign-in.
fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "minted", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn bearer(r: &crate::test_support::Request) -> bool {
    r.header("authorization")
        .is_some_and(|a| a.starts_with("Bearer ") && a.len() > 7)
}

fn person(name: &str, oid: &str, upn: &str) -> serde_json::Value {
    json!({"DisplayName": name, "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": upn, "EmailAddresses": [upn], "ExternalDirectoryObjectId": oid, "ReferenceId": oid})
}

fn people(list: Vec<serde_json::Value>) -> serde_json::Value {
    json!({"Groups": [{"Type": "People", "Suggestions": list}]})
}

#[tokio::test]
async fn communities_ask_viva_engage_and_read_its_groups() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        YAMMER,
        200,
        json!({"data": {"search": {"groups": {"edges": [
            {"node": {"id": "g1", "displayName": "OST Fans", "description": "d", "avatarUrlTemplate": "https://a/{width}x{height}", "isOfficial": true, "viewerMembershipStatus": "MEMBER", "privacy": "PUBLIC", "hasDefaultAvatar": false}},
            {"node": {"id": "g2", "displayName": "Plain", "avatarUrlTemplate": "https://a/default", "hasDefaultAvatar": true}}
        ]}}}}),
    );
    // Through the page's Communities tab.
    let page = search(
        "communities",
        "ost",
        &Filters::default(),
        0,
        "UTC",
        ME_OID,
        TENANT,
    )
    .await
    .unwrap();
    assert_eq!(page.communities.len(), 2);
    assert_eq!(page.communities[0].name, "OST Fans");
    assert!(page.communities[0].official);
    assert_eq!(page.communities[0].avatar, "https://a/{width}x{height}");
    // A default avatar isn't shown.
    assert_eq!(page.communities[1].avatar, "");
    assert!(page.messages.hits.is_empty());
    let sent = server.requests_to(YAMMER);
    assert_eq!(sent.len(), 1);
    assert!(bearer(&sent[0]));
    assert_eq!(
        sent[0].header("referer"),
        Some("https://teams.microsoft.com/")
    );
    let body = sent[0].json();
    assert_eq!(body["operationName"], "CommunitySearchTeams");
    assert_eq!(body["variables"]["query"], "ost");
    assert_eq!(body["query"], COMMUNITY_SEARCH);
    // Nothing went to the search service.
    assert!(server.requests_to(SEARCH).is_empty());

    server.json("POST", YAMMER, 401, json!({"error": "no licence"}));
    assert!(communities("ost").await.is_err());
}

#[tokio::test]
async fn a_tab_posts_teams_body_with_the_mailbox_anchor_and_reads_the_reply() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        SEARCH,
        200,
        json!({"SearchTerms": ["budget"], "EntitySets": [
            {"EntityType": "Message", "ResultSets": [{"Total": 3, "MoreResultsAvailable": true, "Results": [
                {"HitHighlightedSummary": "the <b>budget</b>", "Source": {"InternetMessageId": "m1", "ClientThreadId": "19:a@thread.v2", "Extensions": {}}}
            ]}]}
        ]}),
    );
    let f = Filters::default();
    let page = search("messages", "budget", &f, 25, "UTC", ME_OID, TENANT)
        .await
        .unwrap();
    let sent = server.requests_to(SEARCH);
    assert_eq!(sent.len(), 1);
    assert!(bearer(&sent[0]));
    let anchor = format!("OID:{ME_OID}@{TENANT}");
    assert_eq!(sent[0].header("x-anchormailbox"), Some(anchor.as_str()));
    let body = sent[0].json();
    assert!(body.to_string().contains("budget"), "{body}");
    assert!(!body.to_string().contains("{QUERY}"), "{body}");
    assert_eq!(page.terms, ["budget"]);
    assert_eq!(page.messages.total, 3);
    assert!(page.messages.more);
    assert_eq!(page.messages.hits[0].id, "m1");
    assert_eq!(page.messages.hits[0].text, "the budget");

    // Without an account there's no anchor.
    search("files", "budget", &f, 0, "UTC", "", TENANT)
        .await
        .unwrap();
    let sent = server.requests_to(SEARCH);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].header("x-anchormailbox"), None);
}

#[tokio::test]
async fn the_images_tab_asks_twice_and_adds_both_replies_up() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.sequence(
        "POST",
        SEARCH,
        vec![
            Reply::json(
                200,
                json!({"EntitySets": [{"EntityType": "Message", "ResultSets": [{"Total": 2, "Results": [
                    {"Source": {"InternetMessageId": "m1", "ClientThreadId": "19:a@thread.v2", "Extensions": {}}}
                ]}]}]}),
            ),
            Reply::json(
                200,
                json!({"EntitySets": [{"EntityType": "File", "ResultSets": [{"Total": 5, "MoreResultsAvailable": true, "Results": [
                    {"Type": "File", "Source": {"FileName": "a.png", "UniqueId": "f1"}}
                ]}]}]}),
            ),
        ],
    );
    let page = search(
        "images",
        "cat",
        &Filters::default(),
        0,
        "UTC",
        ME_OID,
        TENANT,
    )
    .await
    .unwrap();
    assert_eq!(server.requests_to(SEARCH).len(), 2);
    assert_eq!(page.images.total, 7);
    assert!(page.images.more);
    let ids: Vec<&str> = page.images.hits.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["m1", "f1"]);
    assert!(page.messages.hits.is_empty() && page.files.hits.is_empty());

    // A refused query fails the page.
    server.json("POST", SEARCH, 500, json!({"error": "down"}));
    let err = search(
        "people",
        "cat",
        &Filters::default(),
        0,
        "UTC",
        ME_OID,
        TENANT,
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(err.contains("500"), "{err}");
}

fn chat_message(id: &str, html: &str, subject: &str) -> serde_json::Value {
    json!({
        "id": id,
        "messagetype": "RichText/Html",
        "content": html,
        "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:t2",
        "imdisplayname": "OST Test 2",
        "originalarrivaltime": "2026-11-10T10:00:00.000Z",
        "properties": {"subject": subject}
    })
}

fn hit(id: &str, thread: &str, text: &str) -> find::Hit {
    find::Hit {
        id: id.into(),
        thread: thread.into(),
        text: text.into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn fill_reads_each_result_from_its_own_conversation() {
    let server = MockServer::start();
    let client = server.sign_in();
    let (chat, channel) = ("19:a@thread.v2", "19:c@thread.tacv2");
    server.json(
        "GET",
        &msg_url(chat, "1"),
        200,
        chat_message("1", "<p>whole text one</p>", ""),
    );
    server.json(
        "GET",
        &msg_url(channel, "2"),
        200,
        chat_message("2", "<p>the post</p>", "Release"),
    );
    server.json(
        "GET",
        &msg_url(channel, "3"),
        200,
        // A shared contact: only its ID-card glyph, which rows leave out.
        chat_message("3", "<p>\u{1FAAA}</p>", "Subject only"),
    );
    server.json(
        "GET",
        &msg_url(chat, "9"),
        200,
        chat_message(
            "9",
            r#"<p>look<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d5-02b/views/imgo" itemtype="http://schema.skype.com/AMSImage" width="320" height="180" itemid="0-wus-d5-02b"></p>"#,
            "",
        ),
    );
    let mut page = Page::default();
    page.messages.hits = vec![
        hit("1", chat, "cut…"),
        hit("2", channel, "cut…"),
        hit("3", channel, "cut…"),
        // Not readable: kept as the service sent it.
        hit("4", chat, "unread"),
        // No thread, or a file: not read at all.
        hit("5", "", "no thread"),
        find::Hit {
            file_name: "a.docx".into(),
            ..hit("6", chat, "file")
        },
    ];
    page.images.hits = vec![hit("9", chat, "")];
    fill(&client, &mut page).await;
    let m = &page.messages.hits;
    assert_eq!(m[0].text, "whole text one");
    assert_eq!(
        (m[1].subject.as_str(), m[1].text.as_str()),
        ("Release", "Release - the post")
    );
    assert_eq!(m[2].text, "Subject only");
    assert_eq!(m[3].text, "unread");
    assert_eq!(m[4].text, "no thread");
    assert_eq!(m[5].text, "file");
    let img = &page.images.hits[0];
    assert_eq!(img.image_id, "0-wus-d5-02b");
    assert!(img.image_ams.starts_with("https://us-api.asm.skype.com/"));
    assert_eq!(img.text, "look");
    // Read: 1, 2, 3, 4 (refused) and 9.
    assert_eq!(server.requests_to(MSGS).len(), 5);
}

#[tokio::test]
async fn in_and_recipient_suggestions_ask_the_new_chat_scenario() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let reply = json!({
        "Groups": [
            {"Type": "People", "Suggestions": [person("OST Test 2", "T2", "ost-test2@x.com")]},
            {"Type": "Chat", "Suggestions": [{"Name": "OST group", "ThreadId": "19:g@thread.v2", "ThreadType": "Chat", "ReferenceId": "c1"}]}
        ],
        "LayoutHints": {"BestMatchSuggestions": [{"ReferenceId": "c1"}]}
    });
    server.json("POST", SUGGEST, 200, reply.clone());
    let raw = in_suggestions("ost").await.unwrap();
    assert_eq!(raw, reply);
    let sent = server.requests_to(SUGGEST);
    assert!(bearer(&sent[0]));
    let body = sent[0].json();
    let kinds: Vec<&str> = body["EntityRequests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["EntityType"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["Chat", "Channel", "Team"]);
    assert!(
        body["EntityRequests"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["Query"]["QueryString"] == "ost")
    );
    assert_eq!(body["Scenario"]["Name"], "peoplepicker.newChat");

    let rows = recipients("ost", ME_OID).await.unwrap();
    let body = server.requests_to(SUGGEST)[1].json();
    assert_eq!(body["EntityRequests"][0]["EntityType"], "People");
    assert_eq!(body["EntityRequests"].as_array().unwrap().len(), 4);
    // The best match first, then the rest.
    assert_eq!(rows[0]["id"], "19:g@thread.v2");
    assert_eq!(rows[0]["best"], true);
    assert_eq!(rows[1]["oid"], "t2");
    assert_eq!(rows[1]["sub"], "OST-TEST2");

    server.json("POST", SUGGEST, 429, json!({}));
    assert!(in_suggestions("ost").await.is_err());
    assert!(recipients("ost", ME_OID).await.is_err());
}

#[tokio::test]
async fn new_chat_typed_names_ask_with_teams_flights_and_no_external_search() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        SUGGEST,
        200,
        people(vec![
            person("OST Test 1", ME_OID, "ost-test1@x.com"),
            person("OST Test 2", "t2", "ost-test2@x.com"),
        ]),
    );
    let rows = new_chat_suggestions("OST", ME_OID, &[]).await.unwrap();
    let sent = server.requests_to(SUGGEST);
    assert_eq!(sent.len(), 1);
    assert!(bearer(&sent[0]));
    assert_eq!(sent[0].header("x-client-flights"), Some(NEW_CHAT_FLIGHTS));
    assert_eq!(sent[0].header("x-client-version"), Some("T2.1"));
    assert_eq!(sent[0].json(), {
        let mut b = new_chat_body("OST");
        // (Fresh ids each time.)
        b["Cvid"] = sent[0].json()["Cvid"].clone();
        b["LogicalId"] = sent[0].json()["LogicalId"].clone();
        b
    });
    let names: Vec<&str> = rows.iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"OST Test 2"), "{names:?}");
    assert!(
        names.iter().any(|n| n.starts_with("OST Test 1 (")),
        "{names:?}"
    );
    // Not an address: nobody outside the org is looked up.
    assert!(server.requests_to(MT).is_empty());

    server.json("POST", SUGGEST, 503, json!({}));
    assert!(new_chat_suggestions("OST", ME_OID, &[]).await.is_err());
}

#[tokio::test]
async fn a_typed_address_also_finds_teams_free_people_outside_the_org() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let mail = "ost-personal1@outlook.com";
    server.json(
        "POST",
        SUGGEST,
        200,
        people(vec![person("OST Test 2", "t2", "ost-test2@x.com")]),
    );
    let ext = format!("{MT}/beta/users/ost-personal1%40outlook.com/externalsearchv3");
    server.json(
        "GET",
        &ext,
        200,
        json!({"value": [
            {"mri": "8:live:.cid.abc", "displayName": "OST Personal 1", "type": "TflConsumer", "emailsInfo": [{"address": mail}]},
            {"mri": "8:live:.cid.nameless", "displayName": "", "type": "TflConsumer"}
        ]}),
    );
    let rows = new_chat_suggestions(&format!(" {mail} "), ME_OID, &[])
        .await
        .unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["t2", "8:live:.cid.abc"]);
    assert_eq!(rows[1]["external"], true);
    assert_eq!(rows[1]["sub"], mail);
    let sent = server.requests_to(&ext);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].query("includeTFLUsers").as_deref(), Some("true"));
    assert_eq!(sent[0].header("x-ms-client-caller"), Some("newChat"));
    assert_eq!(sent[0].header("x-ms-client-type"), Some("cdlworker"));
    assert!(sent[0].header("x-ms-client-version").is_some());
    assert!(bearer(&sent[0]));

    // The external search failing leaves the org's people.
    server.json("GET", &ext, 500, json!({}));
    let rows = new_chat_suggestions(mail, ME_OID, &[]).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "t2");
}

#[tokio::test]
async fn external_people_needs_a_whole_address_and_takes_a_bare_list() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let err = external_people("not an address").await.unwrap_err();
    assert_eq!(err.to_string(), "Not an email address");
    assert!(server.requests().is_empty());

    server.json(
        "GET",
        &format!("{MT}/beta/users/p2%40outlook.com/externalsearchv3"),
        200,
        json!([{"mri": "8:live:.cid.p2", "displayName": "P Two", "type": "TflConsumer"}]),
    );
    let found = external_people("p2@outlook.com").await.unwrap();
    assert_eq!(found.len(), 1);
    // No listed address: the one typed.
    assert_eq!(found[0]["upn"], "p2@outlook.com");
}

#[tokio::test]
async fn teams_free_people_search_by_address_or_keyword() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let url = format!("{MT}/beta/users/searchUsers");
    server.on("POST", &url, |req| {
        let q = req.json();
        let key = q["searchKeyWord"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| q["emails"][0].as_str().unwrap_or_default().to_string());
        let mut answer = serde_json::Map::new();
        answer.insert(
            key,
            json!({"userProfiles": [
                {"displayName": "Found", "type": "TFLUser", "mri": "8:live:.cid.f"}
            ], "status": "Success"}),
        );
        Reply::json(200, answer.into())
    });
    assert!(personal_people(&client, "  ").await.unwrap().is_empty());
    assert!(server.requests().is_empty(), "nothing typed, nothing asked");

    let rows = personal_people(&client, " a@b.com ").await.unwrap();
    assert_eq!(rows[0]["id"], "8:live:.cid.f");
    let rows2 = personal_people(&client, "Pat").await.unwrap();
    assert_eq!(rows2.len(), 1);
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].query("ggEnabled").as_deref(), Some("true"));
    assert_eq!(sent[0].query("resultCount"), None);
    assert_eq!(sent[0].json(), json!({"emails": ["a@b.com"], "phones": []}));
    assert_eq!(sent[1].query("resultCount").as_deref(), Some("20"));
    assert_eq!(
        sent[1].json(),
        json!({"emails": [], "phones": [], "searchKeyWord": "Pat"})
    );
    for r in &sent {
        assert_eq!(r.header("x-ms-client-caller"), Some("people-picker"));
        assert_eq!(r.header("x-ms-client-type"), Some("cdlworker"));
        assert!(bearer(r));
    }

    server.json("POST", &url, 403, json!({}));
    let err = format!("{:#}", personal_people(&client, "Pat").await.unwrap_err());
    assert!(err.starts_with("People search"), "{err}");
}

#[tokio::test]
async fn the_top_n_store_is_kept_a_day_and_survives_a_failed_refresh() {
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    // An account of its own: the store is process-wide.
    let account = "0f0f0f0f-aaaa-bbbb-cccc-topnstore001";
    let reply = json!({"Groups": [{"Type": "People", "Suggestions": [
        person("OST Test 2", "t2", "ost-test2@x.com"),
        // Your mailbox's own card: a personal contact with your address.
        {"DisplayName": "", "PeopleType": "Person", "PeopleSubtype": "PersonalContact", "EmailAddresses": ["me@x.com"], "ReferenceId": "me"},
        {"DisplayName": "OST Room", "PeopleType": "Person", "PeopleSubtype": "Room", "ExternalDirectoryObjectId": "room", "UserPrincipalName": "room@x.com", "ReferenceId": "room"},
        {"DisplayName": "OST Guest", "PeopleType": "Person", "PeopleSubtype": "Guest", "ExternalDirectoryObjectId": "g1", "UserPrincipalName": "g_x#EXT#@y", "EmailAddresses": ["g@x.com"], "ReferenceId": "g1"}
    ]}]});
    let topn = "https://substrate.office.com/search/api/v1/suggestions?scenario=";
    server.json("POST", topn, 200, reply.clone());

    let rows = zero_state_people(account, "me@x.com", "Me Myself")
        .await
        .unwrap();
    let sent = server.requests_to(topn);
    assert_eq!(sent.len(), 1);
    assert!(bearer(&sent[0]));
    let body = sent[0].json();
    assert_eq!(body["Scenario"]["Name"], sent[0].query("scenario").unwrap());
    assert_eq!(body["EntityRequests"][0]["Size"], TOP_N_FETCH);
    assert!(body["EntityRequests"][0].get("Filter").is_none());
    let names: Vec<&str> = rows.iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), 4, "{names:?}");
    assert_eq!(names[0], "OST Test 2");
    assert!(names[1].starts_with("Me Myself ("), "{names:?}");

    // Fresh: the kept list, no request.
    let mentions = zero_state_mentions(account, "me@x.com", "Me Myself")
        .await
        .unwrap();
    assert_eq!(server.requests_to(topn).len(), 1);
    let m: Vec<(&str, &str)> = mentions
        .iter()
        .map(|p| (p["name"].as_str().unwrap(), p["mail"].as_str().unwrap()))
        .collect();
    // You under your own name; a guest by their address; no room.
    assert_eq!(
        m,
        [
            ("OST Test 2", "ost-test2@x.com"),
            ("Me Myself", "me@x.com"),
            ("OST Guest", "g@x.com"),
        ]
    );

    // A day old: asked again; a failed refresh keeps the old list.
    TOP_N
        .lock()
        .unwrap()
        .as_mut()
        .filter(|k| k.account == account)
        .expect("kept for this account")
        .updated_at = 1;
    server.json("POST", topn, 500, json!({}));
    let kept = top_n_reply(account).await.unwrap();
    assert_eq!(kept, reply);
    assert_eq!(server.requests_to(topn).len(), 2);

    // Another account isn't given it, and with nothing kept the failure
    // is an error.
    assert!(top_n_reply("another-account-topn-002").await.is_err());
    assert_eq!(server.requests_to(topn).len(), 3);
}
