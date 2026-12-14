// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Details pane's wording, and its SharePoint calls against the local
//! test server (docs/testing/coverage.md).

use super::*;
use crate::test_support::{MockServer, Reply as Answer};

fn me() -> &'static str {
    "ost-test1@x.com"
}

fn you() -> Value {
    json!({"user": {"email": "ost-test1@x.com", "displayName": "OST Test 1", "self": {}}})
}

fn randy() -> Value {
    json!({"user": {"email": "r@x", "displayName": "Randy"}})
}

fn user(name: &str) -> Value {
    json!({"user": {"email": format!("{}@x", name.to_lowercase()), "displayName": name}})
}

fn mine() -> Value {
    json!({"user": {"email": "OST-TEST1@x.com", "displayName": "OST Test 1"}})
}

/// What the pane says for `action` by `actor` about "notes.txt".
fn says(action: Value, actor: Value) -> Option<String> {
    describe(
        &json!({"action": action, "actor": actor}),
        me(),
        "notes.txt",
    )
    .map(|(_, t)| t)
}

fn said(action: Value, actor: Value) -> String {
    says(action, actor).unwrap()
}

#[test]
fn every_kind_of_activity_reads_as_onedrive() {
    let r = randy;
    // Edits and restored versions.
    assert_eq!(said(json!({"edit": {}}), you()), "You edited this file");
    assert_eq!(
        describe(
            &json!({"action": {"restoreVersion": {}}, "actor": randy()}),
            me(),
            "x"
        ),
        Some(("edit".into(), "Randy edited this file".into()))
    );
    // Moves: from and to, either, or neither.
    let both = json!({"move": {"from": "s/Docs/A/notes.txt", "to": "s/Docs/B/notes.txt"}});
    assert_eq!(
        said(both.clone(), you()),
        "You moved this file from <b>A</b> to <b>B</b>"
    );
    assert_eq!(
        said(both, r()),
        "Randy moved this file from <b>A</b> to <b>B</b>"
    );
    assert_eq!(
        said(json!({"move": {"From": "s/A/notes.txt"}}), r()),
        "Randy moved this file from <b>A</b>"
    );
    let to = json!({"move": {"to": "s/B/notes.txt"}});
    assert_eq!(said(to.clone(), you()), "You moved this file to <b>B</b>");
    assert_eq!(said(to, r()), "Randy moved this file to <b>B</b>");
    assert_eq!(said(json!({"move": {}}), you()), "You moved this file");
    assert_eq!(said(json!({"move": {}}), r()), "Randy moved this file");
    // Renames: the new name from the activity, its item, or the pane's.
    assert_eq!(
        said(
            json!({"rename": {"oldName": "a.txt", "newName": "b.txt"}}),
            r()
        ),
        "Randy renamed <b>a.txt</b> to <b>b.txt</b>"
    );
    assert_eq!(
        describe(
            &json!({"action": {"rename": {"oldName": "a.txt", "newName": ""}}, "driveItem": {"name": "c.txt"}, "actor": you()}),
            me(),
            "x"
        )
        .unwrap()
        .1,
        "You renamed <b>a.txt</b> to <b>c.txt</b>"
    );
    assert_eq!(said(json!({"rename": {}}), you()), "You renamed this file");
    assert_eq!(said(json!({"rename": {}}), r()), "Randy renamed this file");
    // The plain ones.
    assert_eq!(said(json!({"create": {}}), r()), "Randy created this file");
    assert_eq!(said(json!({"delete": {}}), you()), "You deleted this file");
    assert_eq!(said(json!({"delete": {}}), r()), "Randy deleted this file");
    assert_eq!(
        said(json!({"archive": {}}), you()),
        "You archived this file"
    );
    assert_eq!(
        said(json!({"archive": {}}), r()),
        "Randy archived this file"
    );
    assert_eq!(
        said(json!({"reactivate": {}}), you()),
        "You reactivated this file"
    );
    assert_eq!(
        said(json!({"reactivate": {}}), r()),
        "Randy reactivated this file"
    );
    assert_eq!(
        said(json!({"version": {"newVersion": "3.0"}}), you()),
        "You created 3.0 of this file"
    );
    assert_eq!(
        said(json!({"version": {"newVersion": "3.0"}}), r()),
        "Randy created 3.0 of this file"
    );
    assert_eq!(says(json!({"version": {}}), you()), None);
    assert_eq!(said(json!({"restore": {}}), r()), "This file was restored");
    // Comments and replies.
    assert_eq!(said(json!({"comment": {}}), you()), "You commented");
    assert_eq!(said(json!({"comment": {}}), r()), "Randy commented");
    let reply = json!({"comment": {"isReply": true}});
    assert_eq!(said(reply.clone(), you()), "You replied to a comment");
    assert_eq!(said(reply, r()), "Randy replied to a comment");
    // Mentions: of you or of someone else, by you or by someone else.
    let of_me = json!({"mention": {"mentionees": [{"user": {"email": "ost-test1@x.com"}}]}});
    let of_amy = json!({"mention": {"mentionees": [user("Amy")]}});
    assert_eq!(said(of_me.clone(), you()), "You mentioned yourself");
    assert_eq!(said(of_me, r()), "Randy mentioned you");
    assert_eq!(said(of_amy.clone(), you()), "You mentioned Amy");
    assert_eq!(said(of_amy, r()), "Randy mentioned Amy");
    assert_eq!(
        describe(
            &json!({"action": {"mention": {}}, "actor": randy()}),
            me(),
            "x"
        )
        .unwrap()
        .0,
        "mention"
    );
}

#[test]
fn shares_name_their_people_as_onedrive_does() {
    let r = randy;
    let to = |people: Vec<Value>| json!({"share": {"recipients": people}});
    assert_eq!(said(json!({"share": {}}), r()), "Randy shared this file");
    assert_eq!(
        said(to(vec![mine()]), r()),
        "Randy shared this file with you"
    );
    assert_eq!(
        said(to(vec![mine(), user("Amy")]), you()),
        "You shared this file with yourself and Amy"
    );
    assert_eq!(
        said(to(vec![user("Amy"), user("Bo"), user("Cy")]), r()),
        "Randy shared this file with Amy, Bo, and Cy"
    );
    // More than three: the first ones and how many others.
    assert_eq!(
        said(
            to(vec![user("Amy"), user("Bo"), user("Cy"), user("Di")]),
            r()
        ),
        "Randy shared this file with Amy, Bo, Cy, and 1 other"
    );
    assert_eq!(
        said(
            to(vec![user("Amy"), user("Bo"), user("Cy"), user("Di")]),
            you()
        ),
        "You shared this file with Amy, Bo, Cy, and 1 other"
    );
    assert_eq!(
        said(
            to(vec![
                mine(),
                user("Amy"),
                user("Bo"),
                user("Cy"),
                user("Di")
            ]),
            r()
        ),
        "Randy shared this file with you, Amy, Bo, and 2 others"
    );
    assert_eq!(
        said(to(vec![mine(), user("Amy"), user("Bo"), user("Cy")]), you()),
        "You shared this file with yourself, Amy, Bo, and 1 other"
    );
}

#[test]
fn people_without_names_and_odd_text() {
    // No name: the address; neither: "Someone"; HTML is escaped.
    assert_eq!(
        said(
            json!({"edit": {}}),
            json!({"user": {"userPrincipalName": "u@x"}})
        ),
        "u@x edited this file"
    );
    assert_eq!(
        said(json!({"edit": {}}), json!({"user": {}})),
        "Someone edited this file"
    );
    assert_eq!(
        said(
            json!({"edit": {}}),
            json!({"user": {"displayName": "<A & B>", "email": "a@x"}})
        ),
        "&lt;A &amp; B&gt; edited this file"
    );
    assert!(says(json!({}), you()).is_none());
    assert_eq!(pick("a||b||c", 0), "a");
    assert_eq!(pick("a||b||c", 9), "c");
    assert_eq!(last("a/b/c.txt", true), "b");
    assert_eq!(last("c.txt", true), "");
    // Mentions as a plain array, a bad mark kept as it is.
    assert_eq!(
        comment_text(
            &json!({"text": "hi @mention{0} & @mention{x}", "mentions": [{"name": "Amy"}]})
        ),
        "hi Amy &amp; @mention{x}"
    );
}

/// An activity in a folder: `action` by `actor` on "f.txt" in "Sub".
fn in_folder(action: Value, actor: Value, to: Option<&str>) -> Option<(String, String)> {
    describe_in_folder(
        &json!({"action": action, "actor": actor,
            "driveItem": {"name": "f.txt", "parentReference": {"path": "/drives/b!x/root:/Docs/Sub"}}}),
        me(),
        to,
    )
}

fn in_folder_text(action: Value, actor: Value, to: Option<&str>) -> String {
    in_folder(action, actor, to).unwrap().1
}

#[test]
fn a_folders_activity_names_its_items() {
    let r = randy;
    let t = in_folder_text;
    assert_eq!(
        t(json!({"mention": {}}), you(), None),
        "You mentioned someone in <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"mention": {}}), r(), None),
        "Randy mentioned you in <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"comment": {}}), r(), None),
        "Randy commented on <b>f.txt</b>"
    );
    let reply = json!({"comment": {"isReply": true}});
    assert_eq!(
        in_folder(reply.clone(), you(), None),
        Some((
            "commentResponse".into(),
            "You replied to a comment on <b>f.txt</b>".into()
        ))
    );
    assert_eq!(
        t(reply, r(), None),
        "Randy replied to a comment on <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"create": {}}), you(), None),
        "You created <b>f.txt</b> in <b>Sub</b>"
    );
    assert_eq!(
        t(json!({"create": {}}), r(), None),
        "Randy created <b>f.txt</b> in <b>Sub</b>"
    );
    let top = json!({"action": {"create": {}}, "actor": randy(),
        "driveItem": {"name": "f.txt", "parentReference": {"path": "/drives/b!x/root:"}}});
    assert_eq!(
        describe_in_folder(&top, me(), None).unwrap().1,
        "Randy created <b>f.txt</b>"
    );
    // A delete: from the activity's folder when it names one.
    assert_eq!(
        t(json!({"delete": {"name": "gone.txt"}}), r(), None),
        "Randy deleted <b>gone.txt</b> from <b>f.txt</b>"
    );
    assert_eq!(
        describe_in_folder(
            &json!({"action": {"delete": {"name": "gone.txt"}}, "actor": randy()}),
            me(),
            None
        )
        .unwrap()
        .1,
        "Randy deleted <b>gone.txt</b>"
    );
    assert_eq!(
        t(json!({"edit": {}}), r(), None),
        "Randy edited <b>f.txt</b>"
    );
    // Moves, with the "to" the next activity gave.
    let from = json!({"move": {"From": "s/Docs/A/f.txt"}});
    assert_eq!(
        t(from.clone(), you(), Some("B")),
        "You moved <b>f.txt</b> from <b>A</b> to <b>B</b>"
    );
    assert_eq!(
        t(from.clone(), r(), Some("B")),
        "Randy moved <b>f.txt</b> from <b>A</b> to <b>B</b>"
    );
    assert_eq!(t(from, r(), None), "Randy moved <b>f.txt</b> from <b>A</b>");
    assert_eq!(
        t(json!({"move": {"from": "s/A/f.txt"}}), you(), None),
        "You moved <b>f.txt</b> from <b>A</b>"
    );
    assert_eq!(
        t(json!({"move": {}}), you(), Some("B")),
        "You moved <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"move": {}}), r(), None),
        "Randy moved <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"rename": {"oldName": "e.txt"}}), you(), None),
        "You renamed <b>e.txt</b> to <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"rename": {"oldName": "e.txt"}}), r(), None),
        "Randy renamed <b>e.txt</b> to <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"restore": {}}), r(), None),
        "<b>f.txt</b> was restored"
    );
    assert_eq!(
        t(json!({"share": {}}), you(), None),
        "You shared <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"share": {}}), r(), None),
        "Randy shared <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"version": {"newVersion": "2.0"}}), you(), None),
        "You created 2.0 of <b>f.txt</b>"
    );
    assert_eq!(
        t(json!({"version": {}}), r(), None),
        "Randy created  of <b>f.txt</b>"
    );
    assert!(in_folder(json!({"archive": {}}), r(), None).is_none());
}

#[test]
fn folder_feeds_skip_what_they_cant_place() {
    let now = &clock::local_now();
    let ago = |s: i64| clock::rfc3339_in(&(now - jiff::SignedDuration::from_secs(s)));
    let it = json!({"id": "i1", "name": "f.txt", "parentReference": {"path": "/drives/b!x/root:"}});
    let a = |action: Value, when: Value| json!({"action": action, "actor": you(), "driveItem": it, "times": {"recordedTime": when}});
    let reply = json!({"value": [
        a(json!({"edit": {}}), json!(ago(10))),
        a(json!({"share": {}}), json!(ago(20))),
        // Another edit after a share shows again.
        a(json!({"edit": {}}), json!(ago(30))),
        a(json!({"edit": {}}), json!(ago(40))),
        // No time, a time that isn't one, an unknown action, a lone "to".
        a(json!({"create": {}}), Value::Null),
        a(json!({"create": {}}), json!("yesterday")),
        a(json!({"archive": {}}), json!(ago(50))),
        a(json!({"move": {"to": "s/B/f.txt"}}), json!(ago(60))),
        json!({"@sharePoint.localizedRelativeTime": "", "action": {"restore": {}}, "actor": you(), "driveItem": it, "times": {"recordedTime": ago(3700)}}),
    ]});
    let f = folder_feed(&reply, me(), now);
    assert_eq!(
        f.iter().map(|i| i.kind.as_str()).collect::<Vec<_>>(),
        ["edit", "share", "edit", "restore"]
    );
    // Without SharePoint's wording: the files list's.
    assert_eq!(f[0].time, "A few seconds ago");
    assert_eq!(f[3].time, "About an hour ago");
    assert!(f[0].at > f[1].at);
    assert!(folder_feed(&json!({}), me(), now).is_empty());
}

#[test]
fn item_feeds_take_any_of_the_time_fields() {
    let now = &clock::local_now();
    let ago = |s: i64| clock::rfc3339_in(&(now - jiff::SignedDuration::from_secs(s)));
    let reply = json!({"value": [
        {"action": {"create": {}}, "actor": randy(), "times": {"recordedDateTime": ago(100)}},
        {"action": {"share": {}}, "actor": randy(), "activityDateTime": ago(200)},
        {"action": {"delete": {}}, "actor": randy()},
        {"action": {"other": {}}, "actor": randy(), "activityDateTime": ago(300)},
    ]});
    let f = feed(&reply, me(), "x", now);
    assert_eq!(
        f.iter()
            .map(|i| (i.kind.as_str(), i.time.as_str()))
            .collect::<Vec<_>>(),
        [("create", "About a minute ago"), ("share", "3 minutes ago")]
    );
    assert_eq!(
        f[0].tip,
        tip(&clock::local(clock::parse_instant(&ago(100)).unwrap()), now)
    );
}

#[test]
fn comment_cards_without_a_time_or_a_name() {
    let now = &clock::local_now();
    let at = clock::rfc3339_in(now);
    let reply = json!({"d": {"results": [
        {"author": {"email": "a@x"}, "createdDate": at, "id": 7, "text": "hi", "modifiedDate": ""},
        {"author": {"email": "b@x"}, "text": "no time"},
    ]}});
    let cards = comment_cards(&reply, me(), now);
    assert_eq!(cards.len(), 1);
    assert_eq!(
        (
            cards[0].author.as_str(),
            cards[0].comment_id.as_str(),
            cards[0].mine,
            cards[0].edited
        ),
        ("Someone", "7", false, false)
    );
    assert!(cards[0].replies.is_empty());
    assert_eq!(id_of(&json!({})), "");
}

#[test]
fn groups_reach_back_through_the_year() {
    let local = |y: i16, m: i8, d: i8| {
        clock::local_single(jiff::civil::datetime(y, m, d, 9, 0, 0, 0)).unwrap()
    };
    let now = &local(2026, 11, 30); // a Monday
    assert_eq!(group(&local(2026, 11, 5), now), "This month");
    assert_eq!(group(&local(2026, 9, 5), now), "September");
}

// ---- The pane's calls ----------------------------------------------------

fn mint(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-sp", "token_type": "Bearer", "expires_in": 3600}),
    );
}

fn item(host: &str) -> DriveItem {
    DriveItem {
        id: "01ITEM".into(),
        drive_id: "b!drive".into(),
        name: "notes.txt".into(),
        kind: "txt".into(),
        modified: "2026-11-11T22:28:00Z".into(),
        web_url: format!("https://{host}/personal/a_b_com/Documents/notes.txt"),
        sp_site: format!("https://{host}/personal/a_b_com/"),
        sp_list: "{0E0A18F3-101B-4090-A53E-1E24C4D98EFD}".into(),
        sp_item: "{1dd3508e-41d2-4fb6-8358-d55e775d08eb}".into(),
        ..Default::default()
    }
}

fn comments_base(host: &str) -> String {
    format!("https://{host}/personal/a_b_com/_api/web/lists(@a1)/GetItemByUniqueId(@a2)/")
}

#[tokio::test]
async fn comments_are_read_with_their_replies() {
    let host = "ostd-item-comments.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let url = format!("{}GetComments()", comments_base(host));
    let at = clock::rfc3339_in(&clock::local_now());
    server.json(
        "GET",
        &url,
        200,
        json!({"d": {"results": [{"author": {"email": "ost-test1@x.com", "name": "OST Test 1"}, "createdDate": at, "id": "3", "text": "hello"}]}}),
    );
    let cards = comments(&item(host), me()).await.unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(
        (
            cards[0].author.as_str(),
            cards[0].text.as_str(),
            cards[0].mine
        ),
        ("You", "hello", true)
    );
    let sent = &server.requests_to(&url)[0];
    assert_eq!(sent.header("authorization"), Some("Bearer test-sp"));
    assert_eq!(
        sent.query("@a1").as_deref(),
        Some("'0E0A18F3-101B-4090-A53E-1E24C4D98EFD'")
    );
    assert_eq!(
        sent.query("@a2").as_deref(),
        Some("'1dd3508e-41d2-4fb6-8358-d55e775d08eb'")
    );
    assert_eq!(sent.query("$top").as_deref(), Some("25"));
    assert_eq!(sent.query("$filter").as_deref(), Some("NumReplies eq 10"));
    assert_eq!(
        sent.query("$expand").as_deref(),
        Some("replies,likedBy,replies/likedBy")
    );

    // An item SharePoint can't address has no comments to ask for.
    let before = server.requests().len();
    let bare = DriveItem {
        sp_item: String::new(),
        ..item(host)
    };
    assert_eq!(
        comments(&bare, me()).await.unwrap_err().to_string(),
        "No comments for this item"
    );
    let http = DriveItem {
        sp_site: format!("{}://x.sharepoint.com/a", "http"),
        ..item(host)
    };
    assert!(comments(&http, me()).await.is_err());
    assert_eq!(server.requests().len(), before);

    server.json("GET", &url, 500, json!({}));
    assert!(
        comments(&item(host), me())
            .await
            .unwrap_err()
            .to_string()
            .starts_with("SharePoint 500")
    );
}

#[tokio::test]
async fn comments_are_added_edited_replied_to_and_deleted() {
    let host = "ostd-item-edit.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let base = comments_base(host);
    server.json(
        "POST",
        &format!("{base}Comments()"),
        201,
        json!({"d": {"id": "9"}}),
    );
    server.on("PATCH", &format!("{base}Comments(9)"), |_| {
        Answer::status(204)
    });
    server.json(
        "POST",
        &format!("{base}Comments(9)/replies"),
        201,
        json!({"id": "10"}),
    );
    server.on("DELETE", &format!("{base}Comments(9)"), |_| {
        Answer::status(200)
    });

    add_comment(&item(host), "  First!  ").await.unwrap();
    edit_comment(&item(host), "9", " Edited ").await.unwrap();
    add_reply(&item(host), "9", "Thanks").await.unwrap();
    delete_comment(&item(host), "9").await.unwrap();

    let sent = server.requests_to(&base);
    assert_eq!(
        sent.iter()
            .map(|r| (r.method.as_str(), r.path()))
            .collect::<Vec<_>>(),
        [
            (
                "POST",
                "/personal/a_b_com/_api/web/lists(@a1)/GetItemByUniqueId(@a2)/Comments()"
                    .to_string()
            ),
            (
                "PATCH",
                "/personal/a_b_com/_api/web/lists(@a1)/GetItemByUniqueId(@a2)/Comments(9)"
                    .to_string()
            ),
            (
                "POST",
                "/personal/a_b_com/_api/web/lists(@a1)/GetItemByUniqueId(@a2)/Comments(9)/replies"
                    .to_string()
            ),
            (
                "DELETE",
                "/personal/a_b_com/_api/web/lists(@a1)/GetItemByUniqueId(@a2)/Comments(9)"
                    .to_string()
            ),
        ]
    );
    assert_eq!(
        sent[0].json(),
        json!({"__metadata": {"type": "Microsoft.SharePoint.Comments.comment"}, "text": "First!"})
    );
    assert_eq!(
        sent[0].header("content-type"),
        Some("application/json;odata=verbose")
    );
    assert_eq!(sent[1].json(), json!({"mentions": [], "text": "Edited"}));
    assert_eq!(
        sent[1].header("content-type"),
        Some("application/json;charset=UTF-8")
    );
    assert_eq!(sent[1].header("accept"), Some("application/json"));
    assert_eq!(sent[2].json(), json!({"text": "Thanks"}));
    assert_eq!(sent[3].header("authorization"), Some("Bearer test-sp"));

    // Refused before any request: an empty or too long text, a bad id.
    let n = server.requests().len();
    for e in [
        add_comment(&item(host), "   ").await,
        add_comment(&item(host), &"a".repeat(2001)).await,
    ] {
        assert_eq!(
            e.unwrap_err().to_string(),
            "Maximum character limit exceeded"
        );
    }
    assert!(add_comment(&item(host), &"é".repeat(2000)).await.is_ok());
    let n = n + 1;
    for e in [
        edit_comment(&item(host), "9)/x", "a").await,
        add_reply(&item(host), "", "a").await,
        delete_comment(&item(host), "-1").await,
    ] {
        assert_eq!(e.unwrap_err().to_string(), "Not a comment id");
    }
    assert!(edit_comment(&item(host), "9", "").await.is_err());
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn a_folders_activity_is_read_from_its_drive() {
    let host = "ostd-item-folder.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}");
    let at = clock::rfc3339_in(&clock::local_now());
    let root = format!("{site}/_api/v2.0/drives/b!d/root/activities");
    server.json(
        "GET",
        &root,
        200,
        json!({"value": [{"action": {"create": {}}, "actor": you(), "times": {"recordedTime": at},
            "driveItem": {"id": "a", "name": "new.txt", "parentReference": {"path": "/drives/b!d/root:"}}}]}),
    );
    let f = folder_activity(&site, "b!d", "", me()).await.unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].text, "You created <b>new.txt</b>");
    let r = &server.requests_to(&root)[0];
    assert_eq!(
        r.header("user-agent"),
        Some(super::super::client::TEAMS_WEB_UA)
    );
    assert_eq!(r.header("accept"), Some("application/json"));
    assert_eq!(r.query("$top").as_deref(), Some("25"));
    assert!(
        r.query("$expand")
            .unwrap()
            .starts_with("driveItem($select=id,name")
    );

    let folder = format!("{site}/_api/v2.0/drives/b!d/items/01F.x/activities");
    server.json("GET", &folder, 200, json!({"value": []}));
    assert!(
        folder_activity(&site, "b!d", "01F.x", me())
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(server.requests_to(&folder).len(), 1);

    let plain = format!("{}://x.sharepoint.com", "http");
    let n = server.requests().len();
    for (h, d, i) in [
        (plain.as_str(), "b!d", ""),
        (site.as_str(), "", ""),
        (site.as_str(), "b/d", ""),
        (site.as_str(), "b!d", "x?y"),
    ] {
        assert_eq!(
            folder_activity(h, d, i, me())
                .await
                .unwrap_err()
                .to_string(),
            "No activity for this folder"
        );
    }
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn the_pane_loads_activity_bell_comments_and_details() {
    let host = "ostd-item-load-my.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let now = clock::local_now();
    let ago = |s: i64| clock::rfc3339_in(&(&now - jiff::SignedDuration::from_secs(s)));
    let v2 = format!("https://{host}/_api/v2.0/drives/b!drive/items/01ITEM/activities");
    let v21 = format!("https://{host}/_api/v2.1/drives/b!drive/items/01ITEM/");
    let base = comments_base(host);
    server.json(
        "GET",
        &v2,
        200,
        json!({"value": [
            {"action": {"edit": {}}, "actor": randy(), "times": {"recordedTime": ago(600)}},
            {"action": {"comment": {}}, "actor": randy(), "times": {"recordedTime": ago(60)}}
        ]}),
    );
    server.json(
        "GET",
        &v21,
        200,
        json!({"createdDateTime": "2026-11-11T20:11:00Z",
            "parentReference": {"path": "/drives/b!drive/root:/Folder/Sub"},
            "notificationPreferences": [{"name": "Comments"}, {"name": "None"}]}),
    );
    server.json(
        "GET",
        &format!("{base}GetComments()"),
        200,
        json!({"d": {"results": [{"author": {"email": "r@x", "name": "Randy"}, "createdDate": ago(30), "id": "4", "text": "Look"}]}}),
    );
    server.json(
        "GET",
        &format!("{base}CommentsDisabled"),
        200,
        json!({"d": {"CommentsDisabled": true}}),
    );
    let d = load(&item(host), me()).await.unwrap();
    // The comment card replaces the comment activity, newest first.
    assert_eq!(
        d.activities
            .iter()
            .map(|a| (a.kind.as_str(), a.text.as_str()))
            .collect::<Vec<_>>(),
        [("comment", "Look"), ("edit", "Randy edited this file")]
    );
    assert!(!d.notify);
    assert!(d.comments_disabled);
    assert_eq!(d.type_text, "txt File");
    assert_eq!(d.path, ["My files", "Folder", "Sub", "notes.txt"]);
    let local = |s: &str| clock::local(clock::parse_instant(s).unwrap());
    assert_eq!(
        d.created,
        clock::format(&local("2026-11-11T20:11:00Z"), "%m/%d/%Y %I:%M %p")
    );
    assert_eq!(
        d.modified,
        clock::format(&local("2026-11-11T22:28:00Z"), "%-m/%-d/%Y %-I:%M %p")
    );
    // OneDrive's v2.x calls ask for plain JSON as Teams' web client.
    let acts = &server.requests_to(&v2)[0];
    assert_eq!(acts.header("accept"), Some("application/json"));
    assert_eq!(
        acts.header("user-agent"),
        Some(super::super::client::TEAMS_WEB_UA)
    );
    assert_eq!(
        server.requests_to(&v21)[0].query("$expand").as_deref(),
        Some("notificationPreferences")
    );
    let c = &server.requests_to(&format!("{base}GetComments()"))[0];
    assert_eq!(c.header("accept"), Some("application/json;odata=verbose"));
    assert_eq!(c.query("$filter"), None);
}

#[tokio::test]
async fn the_pane_keeps_its_defaults_when_sharepoint_says_little() {
    let host = "ostd-item-load-team.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    // Every call fails but the preferences, which leave the bell out.
    server.json(
        "GET",
        &format!("https://{host}/_api/v2.1/"),
        200,
        json!({"parentReference": {"path": "/drives/b!drive"}}),
    );
    let folder = DriveItem {
        is_folder: true,
        modified: String::new(),
        sp_site: format!("https://{host}/sites/T"),
        ..item(host)
    };
    let d = load(&folder, me()).await.unwrap();
    assert!(d.activities.is_empty());
    assert!(d.notify);
    assert!(!d.comments_disabled);
    assert_eq!(d.type_text, "Folder");
    assert_eq!(d.path, ["Documents", "notes.txt"]);
    assert_eq!((d.created.as_str(), d.modified.as_str()), ("", ""));
    assert_eq!(server.requests_to(&format!("https://{host}/")).len(), 4);

    // An item without a drive or SharePoint host: no request at all.
    let n = server.requests().len();
    for bad in [
        DriveItem {
            drive_id: String::new(),
            ..item(host)
        },
        DriveItem {
            sp_site: "ftp://x".into(),
            ..item(host)
        },
    ] {
        assert_eq!(
            load(&bad, me()).await.unwrap_err().to_string(),
            "No details for this item"
        );
    }
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn the_bell_is_set_through_the_activity_logger() {
    let host = "ostd-item-bell.sharepoint.com";
    let server = MockServer::start();
    let _client = server.sign_in();
    mint(&server);
    let site = format!("https://{host}/personal/a_b_com");
    server.json(
        "GET",
        &format!("{site}/_api/site/id"),
        200,
        json!({"d": {"Id": "site-1"}}),
    );
    server.json("GET", &format!("{site}/_api/web/id"), 500, json!({}));
    let logger = format!("{site}/_api/web/ActivityLogger/FeedbackDirect");
    server.json("POST", &logger, 200, json!({"d": {}}));
    let file = format!("{site}/Documents/Sub/notes.txt");
    set_notify(&item(host), &file, false).await.unwrap();
    set_notify(&item(host), &file, true).await.unwrap();
    let sent = server.requests_to(&logger);
    assert_eq!(sent.len(), 2);
    let body = sent[0].json();
    assert_eq!(body["ListId"], "0E0A18F3-101B-4090-A53E-1E24C4D98EFD");
    assert_eq!(
        body["ListItemUniqueId"],
        "1DD3508E-41D2-4FB6-8358-D55E775D08EB"
    );
    assert_eq!(body["Operation"], "NotificationPreferenceChanged");
    assert_eq!(body["AffectedResourceUrl"], file);
    assert_eq!(body["ItemType"], "File");
    let inner: Value = serde_json::from_str(body["json"].as_str().unwrap()).unwrap();
    assert_eq!(inner["NotificationPreference"], "None");
    assert_eq!(inner["SiteId"], "site-1");
    // The web's id couldn't be read: sent empty.
    assert_eq!(inner["WebId"], "");
    assert_eq!(inner["SiteUrl"], site);
    assert_eq!(inner["SourceRelativeUrl"], "Documents/Sub");
    assert_eq!(inner["SourceFileName"], "notes.txt");
    assert_eq!(inner["SourceFileExtension"], "txt");
    assert_eq!(inner["Canvas"], "DetailsPane");
    let on: Value = serde_json::from_str(sent[1].json()["json"].as_str().unwrap()).unwrap();
    assert_eq!(on["NotificationPreference"], "Comments");

    // The logger refuses: the error comes back.
    server.json(
        "POST",
        &logger,
        400,
        json!({"error": {"message": {"value": "Bad request"}}}),
    );
    let e = set_notify(&item(host), "elsewhere", true)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.ends_with("Bad request"), "{e}");
    let body = server.requests_to(&logger)[2].json();
    let inner: Value = serde_json::from_str(body["json"].as_str().unwrap()).unwrap();
    assert_eq!(
        (
            inner["SourceRelativeUrl"].as_str(),
            inner["SourceFileName"].as_str()
        ),
        (Some(""), Some(""))
    );
}
