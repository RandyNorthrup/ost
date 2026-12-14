// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More of search's suggestion requests: the group chats and images
//! scopes, and the from:/in: filters' annotations for each kind of pick.

use super::*;
use serde_json::json;

/// Group chats and Images: their domain, flights, page size and heading
/// annotation, and a person asked alongside once words are typed.
#[test]
fn group_chats_and_images_ask_their_own_domain() {
    let spec = |scope: &str, words: &str| json!({"text": words, "words": words, "scope": scope});
    let (url, body) = kql_request(&spec("groupchats", "plan"), "t1", "cv", "lid");
    assert!(url.ends_with("&domain=Chat"), "{url}");
    let main = &body["EntityRequests"][0];
    assert_eq!(main["EntityType"], "Chat");
    assert_eq!(main["Size"], 10);
    assert_eq!(
        main["Query"]["QueryAnnotations"][0],
        json!({"DomainType": "Groupchat", "Text": "Group Chats", "Type": "Domain", "KqlKeyword": "Is"})
    );
    assert_eq!(
        body["EntityRequests"].as_array().unwrap().len(),
        2,
        "and a person"
    );

    let (url, body) = kql_request(&spec("images", ""), "t1", "cv", "lid");
    assert!(
        url.contains(",EnableMessageImageSearch") && url.ends_with("&domain=Message"),
        "{url}"
    );
    let main = &body["EntityRequests"][0];
    assert_eq!(main["EntityType"], "Message");
    assert_eq!(main["Size"], 18);
    assert_eq!(main["Query"]["QueryAnnotations"][0]["Text"], "Images");
    assert_eq!(
        body["EntityRequests"].as_array().unwrap().len(),
        1,
        "nothing typed: no person"
    );
    assert_eq!(body["Cvid"], "cv");
    assert_eq!(body["LogicalId"], "lid");
}

/// A picked filter's annotation, as Teams shapes each kind.
#[test]
fn picked_filters_become_teams_annotations() {
    let person =
        json!({"kind": "person", "name": "Ann", "mail": "", "oid": "o1", "mri": "8:orgid:o1"});
    assert_eq!(
        annotation(&person, ""),
        json!({"AdditionalEmailList": [], "DisplayName": "Ann", "Email": "", "Id": "o1",
               "Mri": "8:orgid:o1", "Text": "Ann", "Type": "People", "KqlKeyword": "From"})
    );
    let with_tenant = annotation(
        &json!({"kind": "person", "name": "Ann", "mail": "ann@x.test", "oid": "o1"}),
        "t1",
    );
    assert_eq!(with_tenant["Id"], "o1@t1");
    assert_eq!(with_tenant["AdditionalEmailList"], json!(["ann@x.test"]));

    let channel = json!({"kind": "channel", "kw": "in", "name": "General", "group": "g1", "thread": "19:c@thread.tacv2"});
    assert_eq!(
        annotation(&channel, "t1"),
        json!({"ChannelType": "Standard", "GroupId": "g1", "Name": "General", "TenantId": "t1",
               "Text": "General", "ThreadId": "19:c@thread.tacv2", "Type": "Channel", "KqlKeyword": "In"})
    );
    let private = json!({"kind": "channel", "kw": "in", "name": "Hush", "ctype": "Private"});
    assert_eq!(annotation(&private, "t1")["ChannelType"], "Private");
    let team = json!({"kind": "team", "kw": "in", "name": "Crew", "group": "g2", "thread": "19:t@thread.tacv2"});
    assert_eq!(
        annotation(&team, "t1"),
        json!({"GroupId": "g2", "Name": "Crew", "TenantId": "t1", "Text": "Crew",
               "ThreadId": "19:t@thread.tacv2", "Type": "Team", "KqlKeyword": "In"})
    );
    let chat = json!({"kind": "chat", "kw": "in", "name": "Lunch", "thread": "19:l@thread.v2"});
    assert_eq!(
        annotation(&chat, "t1"),
        json!({"Name": "Lunch", "Text": "Lunch", "ThreadId": "19:l@thread.v2", "Type": "Chat", "KqlKeyword": "In"})
    );
}

/// A box with picks and no scope looks in chats, files and messages, the
/// picks annotating each; an "in:" picker asks chats, channels, teams and
/// people.
#[test]
fn picks_without_a_scope_and_the_in_picker() {
    let spec = json!({"text": "from:Ann budget", "words": "budget",
                      "picks": [{"kind": "person", "name": "Ann", "oid": "o1", "mail": "a@x.test"}]});
    let (url, body) = kql_request(&spec, "t1", "cv", "lid");
    assert!(!url.contains("&domain="), "{url}");
    let kinds: Vec<&str> = body["EntityRequests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["EntityType"].as_str().unwrap())
        .collect();
    assert_eq!(&kinds[..3], ["Chat", "File", "Message"]);
    assert_eq!(
        body["EntityRequests"][0]["Query"]["QueryAnnotations"][0]["Id"],
        "o1@t1"
    );

    let picker = json!({"text": "", "picker": "in", "picker_query": " cre "});
    let (_, body) = kql_request(&picker, "t1", "cv", "lid");
    let requests = body["EntityRequests"].as_array().unwrap();
    let kinds: Vec<&str> = requests
        .iter()
        .map(|r| r["EntityType"].as_str().unwrap())
        .collect();
    assert_eq!(&kinds[..3], ["Chat", "Channel", "Team"]);
    assert_eq!(requests.len(), 4, "and people");
    assert_eq!(requests[0]["Query"]["KqlKeyword"], "In");
    assert_eq!(requests[0]["Query"]["NormalizedQueryString"], "cre");
}
