// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The message requests against the local test server
//! (src/test_support.rs): reading pages and single messages, editing,
//! deleting, reactions, read state and the user properties behind them.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";
const CSA: &str = "https://teams.microsoft.com/api/csa/amer/api";

fn mint(server: &MockServer) {
    server.mint_tokens();
}

fn me() -> String {
    format!("8:orgid:{}", crate::test_support::ME_OID)
}

/// A chat message as the chat service sends it.
fn message(id: &str, from: &str, html: &str) -> serde_json::Value {
    json!({
        "id": id,
        "clientmessageid": format!("c{id}"),
        "messagetype": "RichText/Html",
        "contenttype": "Text",
        "content": html,
        "from": format!("{CHAT}/v1/users/ME/contacts/{from}"),
        "imdisplayname": "Ann",
        "conversationid": "19:x@thread.v2",
        "originalarrivaltime": "2026-11-01T10:00:00.000Z",
        "composetime": "2026-11-01T10:00:00.000Z",
    })
}

#[tokio::test]
async fn one_message_is_read_by_id() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/19%3Aone%40thread.v2/messages/1700"),
        200,
        message("1700", &me(), "<p>hello</p>"),
    );

    let m = read_message(&client, "19:one@thread.v2", "1700")
        .await
        .unwrap();
    assert_eq!(m.id, "1700");
    assert!(m.mine);
    assert_eq!(m.text, "hello");
    assert_eq!(
        server.requests()[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
}

#[tokio::test]
async fn a_message_teams_doesnt_show_or_a_missing_one_is_an_error() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Aone%40thread.v2/messages/");
    server.json(
        "GET",
        &url,
        200,
        json!({ "id": "1", "messagetype": "RichText/Media_MeetingObjects", "content": "" }),
    );
    let e = read_message(&client, "19:one@thread.v2", "1")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "not a message Teams shows");
    let shown = read_message_if_shown(&client, "19:one@thread.v2", "1").await;
    assert!(shown.unwrap().is_none());
    server.json("GET", &url, 404, json!({}));
    let e = read_message(&client, "19:one@thread.v2", "1")
        .await
        .unwrap_err();
    assert!(e.to_string().contains("HTTP 404"));
}

/// TASK-1262: gone, or in a chat you're no longer in, is an answer: you have
/// no such message. A refused token, a throttle or a failing service is none.
#[tokio::test]
async fn a_message_that_is_gone_is_told_from_one_that_couldnt_be_read() {
    let mut told = Vec::new();
    for status in [400, 401, 403, 404, 429, 500, 503] {
        let server = MockServer::start();
        let client = server.sign_in();
        let url = format!("{CHAT}/v1/users/ME/conversations/19%3Agone%40thread.v2/messages/1");
        server.json("GET", &url, status, json!({}));
        let read = read_message_if_shown(&client, "19:gone@thread.v2", "1").await;
        assert_eq!(server.requests_to(&url).len(), 1, "{status}");
        if read.is_ok_and(|m| m.is_none()) {
            told.push(status);
        }
    }
    assert_eq!(told, [403, 404]);
}

#[tokio::test]
async fn a_timeline_page_is_read_oldest_first_with_the_older_pages_token() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Apage%40thread.v2/messages");
    server.json(
        "GET",
        &url,
        200,
        json!({
            "messages": [
                message("1702", "8:orgid:a", "<p>third</p>"),
                message("1701", &me(), "<p>second</p>"),
                message("1700", "8:orgid:a", "<p>first</p>"),
            ],
            "_metadata": { "backwardLink": format!("{url}?syncState=abc%3D&pageSize=50") },
        }),
    );

    let page = read_timeline_page(&client, "19:page@thread.v2", 50, Some("prev"))
        .await
        .unwrap();
    let ids: Vec<&str> = page.messages.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["1700", "1701", "1702"]);
    assert_eq!(page.older.as_deref(), Some("abc="));
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("50"));
    assert_eq!(sent[0].query("syncState").as_deref(), Some("prev"));
    assert_eq!(sent[0].query("startTime").as_deref(), Some("1"));
    assert_eq!(
        sent[0].query("view").as_deref(),
        Some("msnp24Equivalent|supportsMessageProperties")
    );

    let newest = read_timeline(&client, "19:page@thread.v2", 20)
        .await
        .unwrap();
    assert_eq!(newest.len(), 3);
    assert_eq!(server.requests_to(&url)[1].query("syncState"), None);
}

#[tokio::test]
async fn a_chat_not_created_yet_opens_empty_but_others_fail() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", CHAT, 404, json!({}));
    let one = format!(
        "19:{}_99999999-0000-0000-0000-000000000001@unq.gbl.spaces",
        crate::test_support::ME_OID
    );
    let page = read_timeline_page(&client, &one, 50, None).await.unwrap();
    assert!(page.messages.is_empty() && page.older.is_none());
    assert!(
        read_timeline(&client, "48:notes", 50)
            .await
            .unwrap()
            .is_empty()
    );
    let e = read_timeline(&client, "19:group@thread.v2", 50)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("HTTP 404"));

    server.on("GET", CHAT, |_| Reply::text(200, "not json"));
    let e = read_timeline(&client, "19:group@thread.v2", 50)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("Messages reply"));
}

#[tokio::test]
async fn a_channel_page_keeps_others_deleted_posts_as_tombstones() {
    let server = MockServer::start();
    let client = server.sign_in();
    let mut gone = message("1801", "8:orgid:b", "");
    gone["properties"] = json!({ "deletetime": 1_800_000_000_000i64 });
    server.json(
        "GET",
        CHAT,
        200,
        json!({ "messages": [message("1800", "8:orgid:a", "<p>post</p>"), gone] }),
    );

    let channel = read_timeline(&client, "19:chan@thread.tacv2", 50)
        .await
        .unwrap();
    let ids: Vec<&str> = channel.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["1800", "1801"]);
    assert!(channel[1].deleted && !channel[1].mine);
    // A channel's page asks without supportsMessageProperties.
    assert_eq!(
        server.requests()[0].query("view").as_deref(),
        Some("msnp24Equivalent")
    );

    let chat = read_timeline(&client, "19:grp@thread.v2", 50)
        .await
        .unwrap();
    assert_eq!(chat.len(), 1);
}

#[tokio::test]
async fn images_come_only_from_teams_media_store() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo";
    let png = b"\x89PNG\r\n\x1a\n-a-picture".to_vec();
    let body = png.clone();
    server.on("GET", url, move |_| {
        Reply::bytes(200, "image/png", body.clone())
    });
    let svg_url = "https://us-api.asm.skype.com/v1/objects/0-wus-d1-svg/views/imgo";
    server.on("GET", svg_url, |_| {
        Reply::bytes(
            200,
            "image/png",
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec(),
        )
    });

    assert_eq!(fetch_image(&client, url).await.unwrap(), png);
    // Whatever the sender stored, only a raster picture reaches QML.
    assert!(fetch_image(&client, svg_url).await.is_err());
    assert_eq!(
        server.requests()[0].header("authorization"),
        Some("skype_token test-skype")
    );
    let e = fetch_image(&client, "https://example.com/x.png")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Not a Teams media URL");
    // Not over https (the scheme built, not written as a plain address).
    let plain = format!("{}://us-api.asm.skype.com/v1/objects/x", "http");
    assert!(fetch_image(&client, &plain).await.is_err());
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn who_reacted_is_paged_through_the_annotations_with_a_cursor() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!(
        "{CHAT}/v1/threads/19%3Ar%40thread.v2/messages/1700/annotations?filter=Type&value=heart&pageSize=100"
    );
    server.sequence(
        "GET",
        &url,
        vec![
            Reply::json(
                200,
                json!({"annotations": [{"mri": "8:orgid:p1"}, {"mri": "8:orgid:p2"}], "hasNext": true, "cursor": "c2"}),
            ),
            Reply::json(
                200,
                json!({"annotations": [{"mri": "8:orgid:p2"}, {"mri": me()}], "hasNext": false}),
            ),
        ],
    );
    remember_name("8:orgid:p1", "Pat One");
    remember_name("8:orgid:p2", "Pat Two");
    remember_name(&me(), "Me Myself");
    let users = reaction_users(&client, "19:r@thread.v2", "1700", "heart", &me())
        .await
        .unwrap();
    assert!(users.complete);
    let names: Vec<_> = users
        .people
        .iter()
        .map(|u| (u.name.as_str(), u.me))
        .collect();
    assert_eq!(
        names,
        [("Pat One", false), ("Pat Two", false), ("Me Myself", true)]
    );
    assert!(users.people.iter().all(|u| u.key == "heart"));
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].header("cursor"), None);
    assert_eq!(sent[1].header("cursor"), Some("c2"));
    assert_eq!(sent[1].method, "GET");
}

#[tokio::test]
async fn reactions_are_put_and_deleted_on_the_emotions_property() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("PUT", CHAT, 200, json!({}));
    server.json("DELETE", CHAT, 200, json!({}));

    let before = crate::clock::now_ms();
    set_reaction(&client, "19:r@thread.v2", "1700", "heart", true)
        .await
        .unwrap();
    set_reaction(&client, "19:r@thread.v2", "1700", "heart", false)
        .await
        .unwrap();

    let sent = server.requests();
    let url = format!(
        "{CHAT}/v1/users/ME/conversations/19%3Ar%40thread.v2/messages/1700/properties?name=emotions"
    );
    assert_eq!(
        (sent[0].method.as_str(), sent[0].url.as_str()),
        ("PUT", url.as_str())
    );
    let b = sent[0].json();
    assert_eq!(b["emotions"]["key"], "heart");
    assert!(b["emotions"]["value"].as_i64().unwrap() >= before);
    assert_eq!(sent[1].method, "DELETE");
    assert_eq!(sent[1].json(), json!({ "emotions": { "key": "heart" } }));

    server.json("PUT", CHAT, 403, json!({}));
    assert!(
        set_reaction(&client, "19:r@thread.v2", "1700", "like", true)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_html_edit_reads_the_original_and_puts_it_back_changed() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Ae%40thread.v2/messages/1700");
    let mut original = message("1700", &me(), "<p>old</p>");
    original["properties"] = json!({ "importance": "high", "mentions": "[]" });
    server.json("GET", &url, 200, original);
    server.json("PUT", &url, 200, json!({}));

    let mentions = [OutMention {
        kind: "http://schema.skype.com/Mention",
        itemid: 0,
        mri: "8:orgid:a".into(),
        mention_type: "person",
        display_name: "Ann".into(),
        app_id: String::new(),
    }];
    edit_message_html(
        &client,
        "19:e@thread.v2",
        "1700",
        "<p>new</p>",
        None,
        Some(&mentions),
    )
    .await
    .unwrap();

    let put = server
        .requests()
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    let b = put.json();
    assert_eq!(b["content"], "<p>new</p>");
    assert_eq!(b["clientmessageid"], "c1700");
    assert_eq!(b["properties"]["importance"], "high");
    let sent_mentions: serde_json::Value =
        serde_json::from_str(b["properties"]["mentions"].as_str().unwrap()).unwrap();
    assert_eq!(sent_mentions[0]["mri"], "8:orgid:a");
    assert_eq!(sent_mentions[0]["itemid"], "0");
    assert!(b["properties"]["edittime"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn a_plain_edit_escapes_the_text_and_keeps_the_quote() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Ae2%40thread.v2/messages/1701");
    let quoted = "<blockquote itemscope=\"\" itemtype=\"http://schema.skype.com/Reply\" itemid=\"1600\"><strong itemprop=\"mri\" itemid=\"8:orgid:a\">Ann</strong><span itemprop=\"time\" itemid=\"1600\"></span><p itemprop=\"preview\">earlier</p></blockquote>";
    server.json(
        "GET",
        &url,
        200,
        message("1701", &me(), &format!("{quoted}<p>old</p>")),
    );
    server.json("PUT", &url, 200, json!({}));

    edit_message(&client, "19:e2@thread.v2", "1701", "a < b & \"c\"\nnext")
        .await
        .unwrap();

    let put = server
        .requests()
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    let content = put.json()["content"].as_str().unwrap().to_string();
    assert!(
        content.ends_with("<p>a &lt; b &amp; &quot;c&quot;<br>next</p>"),
        "{content}"
    );
    assert!(content.contains("itemid=\"1600\""), "{content}");
    assert!(put.json()["properties"]["qtdMsgs"].is_string());

    server.json("GET", &url, 404, json!({}));
    assert!(
        edit_message(&client, "19:e2@thread.v2", "1701", "x")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_edit_with_extras_puts_the_chat_message() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Ae3%40thread.v2/messages/1702");
    server.json("GET", &url, 200, message("1702", &me(), "<p>old</p>"));
    server.json("PUT", &url, 200, json!({}));

    let extras = EditExtras {
        importance: Some("urgent".into()),
        ams_references: vec!["0-wus-clip".into()],
        ..Default::default()
    };
    edit_message_with(
        &client,
        "19:e3@thread.v2",
        "1702",
        "<p>new</p>",
        None,
        None,
        &extras,
    )
    .await
    .unwrap();

    let put = server
        .requests()
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    let b = put.json();
    assert_eq!(b["properties"]["importance"], "urgent");
    assert_eq!(b["amsreferences"], json!(["0-wus-clip"]));
}

#[tokio::test]
async fn a_cross_posted_posts_edit_goes_through_its_cross_post() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let chan = "19:own@thread.tacv2";
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Aown%40thread.tacv2/messages/1900");
    let mut original = message("1900", &me(), "<p>post</p>");
    original["conversationid"] = json!(chan);
    original["properties"] = json!({ "crossPostId": "abc123", "subject": "Hi" });
    server.json("GET", &url, 200, original);
    server.json(
        "GET",
        &format!("{CSA}/v1/teams/users/me/crossposts/abc123"),
        200,
        json!({ "successfulChannelIds": ["19:other@thread.tacv2", chan] }),
    );
    server.json(
        "PUT",
        &format!("{CSA}/v1/teams/users/me/crossposts/abc123"),
        200,
        json!({}),
    );

    edit_message_with(
        &client,
        chan,
        "1900",
        "<p>edited</p>",
        None,
        None,
        &EditExtras::default(),
    )
    .await
    .unwrap();

    let token = crate::api::teams::csa(&client).await.unwrap().1;
    let put = server
        .requests()
        .into_iter()
        .find(|r| r.method == "PUT")
        .unwrap();
    assert!(put.url.starts_with(CSA), "{}", put.url);
    assert_eq!(
        put.header("authorization"),
        Some(format!("Bearer {token}").as_str())
    );
    let b = put.json();
    // Its other channels first, then its own.
    assert_eq!(b["channelIds"], json!(["19:other@thread.tacv2", chan]));
    assert_eq!(b["originatingChannelId"], chan);
    assert_eq!(b["messageId"], "1900");
    assert_eq!(b["isAmsResourcesUpdated"], false);
    assert_eq!(
        b["message"]["conversationLink"],
        format!("conversation/{chan};messageid=1900")
    );
    assert_eq!(b["message"]["content"], "<p>edited</p>");
    assert!(b["message"].get("crossPostChannels").is_none());
    // The chat service's own PUT isn't used.
    assert!(server.requests_to(&url).iter().all(|r| r.method == "GET"));
}

#[tokio::test]
async fn a_post_given_other_channels_is_cross_posted_from_its_team() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let chan = "19:own2@thread.tacv2";
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Aown2%40thread.tacv2/messages/1901");
    server.json("GET", &url, 200, message("1901", &me(), "<p>post</p>"));
    server.json("POST", &format!("{CSA}/v1/teams/"), 200, json!({}));

    let extras = EditExtras {
        cross_channels: Some(vec![chan.to_string(), "19:b@thread.tacv2".to_string()]),
        team_id: "19:team@thread.tacv2".into(),
        post: true,
        subject: Some("Subject".into()),
        reply_permission: Some("AuthorAndOwners".into()),
        ..Default::default()
    };
    edit_message_with(&client, chan, "1901", "<p>edited</p>", None, None, &extras)
        .await
        .unwrap();

    let post = server
        .requests()
        .into_iter()
        .find(|r| r.method == "POST" && r.url.starts_with(CSA))
        .unwrap();
    assert_eq!(
        post.url,
        format!(
            "{CSA}/v1/teams/19%3Ateam%40thread.tacv2/channels/19%3Aown2%40thread.tacv2/posts/1901/crosspost"
        )
    );
    let b = post.json();
    assert_eq!(b["channelIds"], json!(["19:b@thread.tacv2"]));
    assert_eq!(b["parentChannelId"], chan);
    assert_eq!(b["message"]["properties"]["subject"], "Subject");
    assert_eq!(
        b["message"]["properties"]["replyPermission"],
        "AuthorAndOwners"
    );
    assert_eq!(b["message"]["postType"], "Standard");
}

#[tokio::test]
async fn cross_post_calls_report_csas_refusal() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    server.json(
        "POST",
        &format!("{CSA}/v1/teams/users/me/crossposts"),
        400,
        json!({ "error": "bad" }),
    );
    let e = new_cross_post(&client, &json!({}), "19:c@thread.tacv2", &[])
        .await
        .unwrap_err();
    assert!(e.to_string().starts_with("Cross-post: 400"), "{e:#}");

    // Throttled: with the wait it asked for, which an edit waits out
    // before it goes again (TASK-1179).
    server.on(
        "POST",
        &format!("{CSA}/v1/teams/users/me/crossposts"),
        |_| crate::test_support::Reply::status(429).header("Retry-After", "7"),
    );
    let e = new_cross_post(&client, &json!({}), "19:c@thread.tacv2", &[])
        .await
        .unwrap_err();
    let h = e.downcast_ref::<crate::api::client::HttpError>().unwrap();
    assert_eq!(
        (h.status, h.retry_after),
        (429, Some(std::time::Duration::from_secs(7)))
    );

    server.json(
        "POST",
        &format!("{CSA}/v1/teams/users/me/crossposts"),
        201,
        json!({ "parentMessageId": "2000" }),
    );
    let id = new_cross_post(
        &client,
        &json!({ "content": "<p>x</p>" }),
        "19:c@thread.tacv2",
        &["19:d@thread.tacv2".to_string()],
    )
    .await
    .unwrap();
    assert_eq!(id, "2000");
    let sent = server.requests_to(&format!("{CSA}/v1/teams/users/me/crossposts"));
    let b = sent.last().unwrap().json();
    assert_eq!(b["parentChannelId"], "19:c@thread.tacv2");
    assert_eq!(b["channelIds"], json!(["19:d@thread.tacv2"]));
    assert_eq!(b["amsStorageLocations"], json!({}));
    assert_eq!(b["message"]["content"], "<p>x</p>");

    // An empty answer names no post.
    server.on(
        "POST",
        &format!("{CSA}/v1/teams/users/me/crossposts"),
        |_| Reply::status(204),
    );
    assert_eq!(
        new_cross_post(&client, &json!({}), "19:c@thread.tacv2", &[])
            .await
            .unwrap(),
        ""
    );
}

#[tokio::test]
async fn a_cross_posts_channels_are_read_from_csa() {
    let server = MockServer::start();
    let client = server.sign_in();
    mint(&server);
    let url = format!("{CSA}/v1/teams/users/me/crossposts/cp1");
    server.json(
        "GET",
        &url,
        200,
        json!({ "successfulChannelIds": ["19:a@thread.tacv2", 5, "19:b@thread.tacv2"] }),
    );
    assert_eq!(
        cross_post_channels(&client, "cp1").await.unwrap(),
        ["19:a@thread.tacv2", "19:b@thread.tacv2"]
    );
    server.json("GET", &url, 200, json!({}));
    assert!(
        cross_post_channels(&client, "cp1")
            .await
            .unwrap()
            .is_empty()
    );
    server.json("GET", &url, 404, json!({}));
    assert!(cross_post_channels(&client, "cp1").await.is_err());
    let before = server.requests().len();
    let e = cross_post_channels(&client, "../x").await.unwrap_err();
    assert_eq!(e.to_string(), "Not a cross-post");
    assert_eq!(server.requests().len(), before);
}

#[tokio::test]
async fn deleting_is_a_soft_delete_and_undo_removes_the_delete_time() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("DELETE", CHAT, 200, json!({}));

    delete_message(&client, "19:d@thread.v2", "1700")
        .await
        .unwrap();
    undelete_message(&client, "19:d@thread.v2", "1700")
        .await
        .unwrap();

    let sent = server.requests();
    let base = format!("{CHAT}/v1/users/ME/conversations/19%3Ad%40thread.v2/messages/1700");
    assert_eq!(sent[0].url, format!("{base}?behavior=softDelete"));
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(sent[1].url, format!("{base}/properties?name=deletetime"));
    assert_eq!(sent[1].json(), json!({ "deletetime": null }));

    server.json("DELETE", CHAT, 404, json!({}));
    assert!(
        delete_message(&client, "19:d@thread.v2", "1700")
            .await
            .is_err()
    );
    assert!(
        undelete_message(&client, "19:d@thread.v2", "1700")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn reading_a_chat_writes_its_consumption_horizon() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("PUT", CHAT, 200, json!({}));
    let before = crate::clock::now_ms();
    mark_read(&client, "19:mr@thread.v2", "1750", "c1750")
        .await
        .unwrap();
    let sent = server.requests();
    assert_eq!(
        sent[0].url,
        format!(
            "{CHAT}/v1/users/ME/conversations/19%3Amr%40thread.v2/properties?name=consumptionhorizon"
        )
    );
    let h = sent[0].json()["consumptionhorizon"]
        .as_str()
        .unwrap()
        .to_string();
    let parts: Vec<&str> = h.split(';').collect();
    assert_eq!(parts[0], "1750");
    assert!(parts[1].parse::<i64>().unwrap() >= before);
    assert_eq!(parts[2], "c1750");
}

#[tokio::test]
async fn others_read_horizons_give_teams_seen_rule() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = "19:seen-0531@thread.v2";
    let thread = format!("{CHAT}/v1/threads/19%3Aseen-0531%40thread.v2");
    server.json(
        "GET",
        &format!("{thread}?view"),
        200,
        json!({ "members": [{ "id": me() }, { "id": "8:orgid:a" }, { "id": "8:orgid:b" }] }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
    );

    let rule = peer_read_horizon(&client, conv).await.unwrap();
    assert_eq!(
        rule,
        Some(SeenRule {
            read_to: 200,
            visible_from: 20
        })
    );
    assert_eq!(roster_size(conv), Some(3));
    // The members are kept: a second read asks only for the horizons.
    peer_read_horizon(&client, conv).await.unwrap();
    assert_eq!(server.requests_to(&format!("{thread}?view")).len(), 1);
}

#[tokio::test]
async fn a_member_without_a_horizon_means_no_seen() {
    let server = MockServer::start();
    let client = server.sign_in();
    let other = "99999999-0000-0000-0000-000000000002";
    let conv = format!("19:{}_{other}@unq.gbl.spaces", crate::test_support::ME_OID);
    server.json("GET", CHAT, 200, json!({ "consumptionhorizons": [] }));
    assert_eq!(peer_read_horizon(&client, &conv).await.unwrap(), None);
    // A 1:1's members come from its id.
    assert_eq!(server.requests().len(), 1);
    server.json("GET", CHAT, 500, json!({}));
    assert!(peer_read_horizon(&client, &conv).await.is_err());
}

/// TASK-0916: Teams 26334 reads a chat's read horizons only for a chat of 2
/// to 20 members, not a 1:1 with a bot, and only with your read receipts
/// on (its membersConsumptionHorizon resolver); OST asks for no other.
#[tokio::test]
async fn read_horizons_are_read_only_where_teams_reads_them() {
    let server = MockServer::start();
    let client = server.sign_in();
    let horizons = |conv: &str| {
        format!(
            "{CHAT}/v1/threads/{}/consumptionhorizons",
            crate::api::path_segment(conv)
        )
    };
    let members = |n: usize| {
        let mut m = vec![json!({ "id": me() })];
        m.extend((1..n).map(|i| json!({ "id": format!("8:orgid:m{i}") })));
        json!({ "members": m })
    };
    let group = |name: &str, n: usize| {
        let conv = format!("19:{name}@thread.v2");
        server.json(
            "GET",
            &format!("{CHAT}/v1/threads/{}?view", crate::api::path_segment(&conv)),
            200,
            members(n),
        );
        server.json(
            "GET",
            &horizons(&conv),
            200,
            json!({ "consumptionhorizons": [] }),
        );
        conv
    };
    let alone = group("alone-0916", 1);
    let twenty = group("twenty-0916", 20);
    let large = group("large-0916", 21);
    let bot = "19:bot-0916@thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{}?view", crate::api::path_segment(bot)),
        200,
        json!({ "members": [{ "id": me() }, { "id": "28:bot-0916" }] }),
    );
    // Rosters not yet known: each is read with the horizons, together (an
    // open's round no longer for it), and what Teams wouldn't use is dropped.
    for conv in [&alone, &twenty, &large, &bot.to_string()] {
        assert_eq!(peer_read_horizon(&client, conv).await.unwrap(), None);
        assert_eq!(server.requests_to(&horizons(conv)).len(), 1, "{conv}");
    }
    assert_eq!(roster_size(&large), Some(21));
    // Known (as Teams' store knows them): decided at once, and only the chat
    // of twenty is asked again.
    for conv in [&alone, &twenty, &large, &bot.to_string()] {
        assert_eq!(peer_read_horizon(&client, conv).await.unwrap(), None);
    }
    assert_eq!(server.requests_to(&horizons(&twenty)).len(), 2);
    for conv in [&alone, &large, &bot.to_string()] {
        assert_eq!(server.requests_to(&horizons(conv)).len(), 1, "{conv}");
    }

    // Read receipts turned off: none is read, the chat of twenty neither.
    crate::api::user_props::keep_in_this_test();
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/properties"),
        200,
        json!({ "readReceiptsEnabled": "false" }),
    );
    assert!(!read_receipts_enabled(&client).await.unwrap());
    assert_eq!(peer_read_horizon(&client, &twenty).await.unwrap(), None);
    assert_eq!(server.requests_to(&horizons(&twenty)).len(), 2);
    // (And no request to learn it: the preference as last read.)
    let props = format!("{CHAT}/v1/users/ME/properties");
    assert_eq!(server.requests_to(&props).len(), 1);
    // Another property saved here (Codex on #980): receipts are still off,
    // so still no read of the horizons and no Seen.
    server.json("PUT", &props, 200, json!({}));
    client
        .chat_request(
            reqwest::Method::PUT,
            &format!("{props}?name=messageDensity"),
            &json!({ "messageDensity": "compact" }),
        )
        .await
        .unwrap();
    assert_eq!(peer_read_horizon(&client, &twenty).await.unwrap(), None);
    assert_eq!(
        server.requests_to(&horizons(&twenty)).len(),
        2,
        "receipts read as on after another property was saved"
    );
    // Turned on here: read again, with no read of the preference.
    set_read_receipts_enabled(&client, true).await.unwrap();
    peer_read_horizon(&client, &twenty).await.unwrap();
    assert_eq!(server.requests_to(&horizons(&twenty)).len(), 3);
    assert_eq!(
        server
            .requests_to(&props)
            .iter()
            .filter(|r| r.method == "GET")
            .count(),
        1
    );
}

/// TASK-0916 (Codex on #980): the table of every rule Teams reads no read
/// horizons by, with the roster known or not and read receipts on, off or
/// not known yet (Teams takes that as on). A rule that needs no members
/// sends nothing at all, not even the roster read, so the open waits for
/// nothing; a members' rule sends nothing once the roster is known, and
/// with it unknown asks the roster and the horizons together (an open's
/// one round) and drops the horizons. No row keeps a Seen.
#[tokio::test]
async fn no_read_horizons_are_asked_where_teams_reads_none() {
    #[derive(Clone, Copy, Debug)]
    enum Receipts {
        On,
        Off,
        NotKnown,
    }
    // (chat, members, rule decided without the members, Teams reads them)
    struct Row {
        chat: String,
        members: Vec<String>,
        whatever_the_members: bool,
        read: bool,
    }
    let other = |i: usize| format!("8:orgid:m{i}");
    let group = |n: usize| {
        let mut m = vec![me()];
        m.extend((1..n).map(other));
        m
    };
    let rows = |tag: &str| {
        let one_on_one = format!(
            "19:{}_99999999-0000-0000-0000-0000000009{tag}@unq.gbl.spaces",
            crate::test_support::ME_OID
        );
        vec![
            ("your notes", "48:notes".to_string(), group(1), true, false),
            (
                "a chat being made",
                "newchat".to_string(),
                group(2),
                true,
                false,
            ),
            (
                "a preview thread",
                format!("19:tflfed:preview-t{tag}@thread.v2"),
                group(3),
                true,
                false,
            ),
            (
                "a channel",
                format!("19:ch-t{tag}@thread.tacv2"),
                group(3),
                true,
                false,
            ),
            (
                "a chat of one",
                format!("19:one-t{tag}@thread.v2"),
                group(1),
                false,
                false,
            ),
            (
                "a 1:1 with a bot",
                format!("19:bot-t{tag}@thread.v2"),
                vec![me(), "28:bot-0916".to_string()],
                false,
                false,
            ),
            (
                "over 20",
                format!("19:big-t{tag}@thread.v2"),
                group(21),
                false,
                false,
            ),
            (
                "a group of 20",
                format!("19:twenty-t{tag}@thread.v2"),
                group(20),
                false,
                true,
            ),
            (
                "a meeting's chat",
                format!("19:meeting_t{tag}@thread.v2"),
                group(3),
                false,
                true,
            ),
            ("a 1:1", one_on_one, Vec::new(), false, true),
        ]
        .into_iter()
        .map(|(name, chat, members, whatever_the_members, read)| {
            (
                name,
                Row {
                    chat,
                    members,
                    whatever_the_members,
                    read,
                },
            )
        })
        .collect::<Vec<_>>()
    };
    for (i, receipts) in [Receipts::On, Receipts::Off, Receipts::NotKnown]
        .into_iter()
        .enumerate()
    {
        for (j, roster_known) in [true, false].into_iter().enumerate() {
            // (Each its own server, so the preference as known is its own.)
            let server = MockServer::start();
            let client = server.sign_in();
            match receipts {
                Receipts::On => {
                    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "true")
                }
                Receipts::Off => {
                    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "false")
                }
                Receipts::NotKnown => {}
            }
            let tag = format!("{i}{j}");
            for (name, row) in rows(&tag) {
                let thread = format!("{CHAT}/v1/threads/{}", crate::api::path_segment(&row.chat));
                let horizons = format!("{thread}/consumptionhorizons");
                let roster = format!("{thread}?view");
                server.json(
                    "GET",
                    &roster,
                    200,
                    json!({ "members": row.members.iter().map(|m| json!({ "id": m })).collect::<Vec<_>>() }),
                );
                server.json("GET", &horizons, 200, json!({ "consumptionhorizons": [] }));
                // (The shared ids' rosters aren't kept: other tests use them.)
                let shared = row.chat == "48:notes" || row.chat == "newchat";
                if roster_known && !shared {
                    chat_member_ids(&client, &row.chat).await.unwrap();
                }
                let known = row.chat.ends_with("@unq.gbl.spaces") || (roster_known && !shared);
                let rosters_before = server.requests_to(&roster).len();
                keep_horizons_for_tests(
                    &row.chat,
                    json!({ "consumptionhorizons": [] }),
                    &me(),
                    Vec::new(),
                );
                let case = format!("{name}, receipts {receipts:?}, roster known {known}");

                assert_eq!(
                    peer_read_horizon(&client, &row.chat).await.unwrap(),
                    None,
                    "{case}"
                );

                let receipts_on = !matches!(receipts, Receipts::Off);
                let asked = server.requests_to(&horizons).len();
                let rosters = server.requests_to(&roster).len() - rosters_before;
                if row.whatever_the_members {
                    assert_eq!(asked, 0, "no consumptionhorizons request: {case}");
                    assert_eq!(rosters, 0, "no roster request: {case}");
                } else if !receipts_on {
                    // (A roster not known is read alone in the background,
                    // for the typing limit: the open doesn't wait for it.)
                    assert_eq!(asked, 0, "no consumptionhorizons request: {case}");
                } else if row.read {
                    assert_eq!(asked, 1, "{case}");
                } else if known {
                    assert_eq!(asked, 0, "no consumptionhorizons request: {case}");
                    assert_eq!(rosters, 0, "{case}");
                } else {
                    // (The members decide: asked together, the horizons dropped.)
                    assert_eq!((asked, rosters), (1, 1), "{case}");
                }
                if !(receipts_on && row.read) {
                    assert_eq!(kept_seen_rule(&row.chat), None, "a Seen kept: {case}");
                }
            }
        }
    }

    // Refused once ("You don't have access to this"): not asked again.
    let server = MockServer::start();
    let client = server.sign_in();
    let refused = "19:refused-t0916@thread.v2";
    let thread = format!("{CHAT}/v1/threads/{}", crate::api::path_segment(refused));
    server.json(
        "GET",
        &format!("{thread}?view"),
        200,
        json!({ "members": group(3).iter().map(|m| json!({ "id": m })).collect::<Vec<_>>() }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        403,
        json!({}),
    );
    assert_eq!(peer_read_horizon(&client, refused).await.unwrap(), None);
    let before = server.requests().len();
    assert_eq!(peer_read_horizon(&client, refused).await.unwrap(), None);
    assert_eq!(
        server.requests().len(),
        before,
        "no consumptionhorizons request: refused before"
    );
}

/// TASK-0916 (coordinator on #980): with read receipts off and the roster
/// not known, the open reads the roster alone, in the background, for the
/// typing limit: the open is answered while that read is held back, and
/// the chat's count is known once it answers. No horizons are asked.
#[tokio::test]
async fn receipts_off_reads_the_roster_alone_without_the_open_waiting() {
    let server = MockServer::start();
    let client = server.sign_in();
    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "false");
    let conv = "19:typing-limit-0916@thread.v2";
    let thread = format!("{CHAT}/v1/threads/{}", crate::api::path_segment(conv));
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let held = std::sync::Mutex::new((entered_tx, released));
    let members: Vec<serde_json::Value> = std::iter::once(me())
        .chain((1..21).map(|i| format!("8:orgid:m{i}")))
        .map(|m| json!({ "id": m }))
        .collect();
    server.on("GET", &format!("{thread}?view"), move |_| {
        let held = held.lock().unwrap();
        let _ = held.0.send(());
        let _ = held.1.recv_timeout(std::time::Duration::from_secs(30));
        Reply::json(200, json!({ "members": members }))
    });
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "consumptionhorizons": [] }),
    );

    let open = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        peer_read_horizon(&client, conv),
    )
    .await
    .expect("the open waited for the roster");
    assert_eq!(open.unwrap(), None);
    assert_eq!(
        roster_size(conv),
        None,
        "counted before the roster answered"
    );

    let bound = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while entered.try_recv().is_err() {
        assert!(std::time::Instant::now() < bound, "the roster wasn't read");
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    release.send(()).unwrap();
    while roster_size(conv).is_none() {
        assert!(
            std::time::Instant::now() < bound,
            "the roster's count wasn't noted"
        );
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(roster_size(conv), Some(21));
    assert!(
        server
            .requests_to(&format!("{thread}/consumptionhorizons"))
            .is_empty()
    );
}

/// TASK-0916: a chat's members changing while it is open moves its Seen as
/// Teams' (299105 `w`, over the current members): a newcomer with no read
/// horizon yet, or a 21st member, makes it go; the roster as it was brings
/// it back; a chat whose horizons weren't read is left as it is.
#[tokio::test]
async fn seen_follows_the_roster_while_a_chat_is_open() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = "19:roster-0916@thread.v2";
    let thread = format!("{CHAT}/v1/threads/19%3Aroster-0916%40thread.v2");
    let three = vec![me(), "8:orgid:a".to_string(), "8:orgid:b".to_string()];
    server.json(
        "GET",
        &format!("{thread}?view"),
        200,
        json!({ "members": three.iter().map(|m| json!({ "id": m })).collect::<Vec<_>>() }),
    );
    server.json(
        "GET",
        &format!("{thread}/consumptionhorizons"),
        200,
        json!({ "consumptionhorizons": [
            { "id": "8:orgid:a", "consumptionhorizon": "300;1;x", "messageVisibilityTime": 10 },
            { "id": "8:orgid:b", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 20 },
        ]}),
    );
    let rule = SeenRule {
        read_to: 200,
        visible_from: 20,
    };
    assert_eq!(peer_read_horizon(&client, conv).await.unwrap(), Some(rule));
    let mut four = three.clone();
    four.push("8:orgid:c".to_string());
    assert_eq!(seen_after_roster(conv, four), Some(None));
    assert_eq!(kept_seen_rule(conv), Some(None));
    assert_eq!(roster_size(conv), Some(4));
    assert_eq!(seen_after_roster(conv, three.clone()), Some(Some(rule)));
    let mut twenty_one = three.clone();
    twenty_one.extend((3..21).map(|i| format!("8:orgid:m{i}")));
    assert_eq!(seen_after_roster(conv, twenty_one), Some(None));
    assert_eq!(
        seen_after_roster("19:never-read-0916@thread.v2", three),
        None
    );
}

#[test]
fn teams_reads_no_read_horizons_for_notes_a_new_chat_or_a_preview() {
    let two = ["8:orgid:a".to_string(), "8:orgid:b".to_string()];
    assert!(reads_horizons("19:x@thread.v2", &two, true));
    assert!(!reads_horizons("19:x@thread.v2", &two, false));
    for id in [
        "48:notes",
        "newchat",
        "19:tflfed:preview-x@thread.v2",
        "19:c@thread.tacv2",
    ] {
        assert!(!reads_horizons(id, &two, true), "{id}");
    }
}

#[test]
fn teams_reads_no_read_horizons_for_an_old_channel() {
    let two = ["8:orgid:a".to_string(), "8:orgid:b".to_string()];
    let id = "19:horizons-old-channel@thread.skype";
    // Its id ends as a group chat's: only a team's list tells.
    assert!(reads_horizons(id, &two, true));
    crate::api::teams::remember_listed_channels(&[crate::api::teams::ListTeam {
        channels: vec![crate::api::teams::ListChannel {
            id: id.into(),
            ..Default::default()
        }],
        ..Default::default()
    }]);
    assert!(!reads_horizons(id, &two, true));
}

#[tokio::test]
async fn a_threads_modality_and_a_conversations_facts_are_read() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/19%3Am%40thread.tacv2"),
        200,
        json!({ "properties": { "chatModalityType": "PostReply" } }),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/19%3Am%40thread.tacv2"),
        200,
        json!({
            "properties": {
                "clearHistoryTime": "1790000000000",
                "consumptionhorizon": "1795;1795;c",
                "consumptionHorizonBookmark": "1793;1800;c",
            },
            "threadProperties": { "chatModalityType": "Conversational" },
        }),
    );

    assert_eq!(
        thread_modality(&client, "19:m@thread.tacv2")
            .await
            .unwrap()
            .as_deref(),
        Some("PostReply")
    );
    let facts = conversation_facts(&client, "19:m@thread.tacv2")
        .await
        .unwrap();
    assert_eq!(
        facts,
        ConversationFacts {
            cleared_ms: Some(1_790_000_000_000),
            modality: Some("Conversational".into()),
        }
    );
    // The bookmark set after the horizon is the read position.
    assert_eq!(
        my_read_horizon(&client, "19:m@thread.tacv2").await.unwrap(),
        Some(1793)
    );
    let (facts, pos) = conversation_state(&client, "19:m@thread.tacv2")
        .await
        .unwrap();
    assert_eq!(facts.modality.as_deref(), Some("Conversational"));
    assert_eq!(pos, Some(1793));
    for r in server.requests() {
        assert_eq!(r.query("view").as_deref(), Some("msnp24Equivalent"));
    }
}

#[tokio::test]
async fn empty_or_broken_conversation_replies() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        CHAT,
        200,
        json!({ "properties": { "chatModalityType": "" } }),
    );
    assert_eq!(
        thread_modality(&client, "19:n@thread.tacv2").await.unwrap(),
        None
    );
    assert_eq!(
        conversation_facts(&client, "19:n@thread.tacv2")
            .await
            .unwrap(),
        ConversationFacts::default()
    );
    assert_eq!(
        my_read_horizon(&client, "19:n@thread.tacv2").await.unwrap(),
        None
    );
    server.on("GET", CHAT, |_| Reply::text(200, "<html>"));
    assert!(
        format!(
            "{:#}",
            thread_modality(&client, "19:n@thread.tacv2")
                .await
                .unwrap_err()
        )
        .contains("Thread reply")
    );
    assert!(
        format!(
            "{:#}",
            conversation_facts(&client, "19:n@thread.tacv2")
                .await
                .unwrap_err()
        )
        .contains("Conversation reply")
    );
    assert!(
        format!(
            "{:#}",
            conversation_state(&client, "19:n@thread.tacv2")
                .await
                .unwrap_err()
        )
        .contains("Conversation reply")
    );
}

#[tokio::test]
async fn mark_all_read_and_unread_use_the_newest_message() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = format!("{CHAT}/v1/users/ME/conversations/19%3Alt%40thread.v2");
    server.json(
        "GET",
        &format!("{conv}?view"),
        200,
        json!({ "lastMessage": { "id": "1760", "clientmessageid": "cm_9" } }),
    );
    server.json("PUT", &conv, 200, json!({}));

    mark_chat_read_to_latest(&client, "19:lt@thread.v2")
        .await
        .unwrap();
    mark_chat_unread_from_latest(&client, "19:lt@thread.v2")
        .await
        .unwrap();

    let puts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PUT")
        .collect();
    assert_eq!(
        puts[0].url,
        format!("{conv}/properties?name=consumptionhorizon")
    );
    let h = puts[0].json()["consumptionhorizon"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(h.starts_with("1760;") && h.ends_with(";cm_9"), "{h}");
    assert_eq!(
        puts[1].url,
        format!("{conv}/properties?name=consumptionHorizonBookmark")
    );
    let b = puts[1].json()["consumptionHorizonBookmark"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(b.starts_with("1759;") && b.ends_with(";9"), "{b}");
}

// TASK-0707 (Codex on #486): Mark as read on a chat listed without its
// last message (only its AddMember) writes the horizon up to the message
// OST keeps for it, so it stays read after a restart.
#[tokio::test]
async fn a_chat_listed_empty_is_marked_read_up_to_its_kept_message() {
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap_or_default();
    let conv = format!("{CHAT}/v1/users/ME/conversations/19%3Aq%40thread.v2");
    server.json(
        "GET",
        &conv,
        200,
        json!({ "id": "19:q@thread.v2", "lastMessage": {},
        "properties": { "isemptyconversation": "True" } }),
    );
    server.json("PUT", &conv, 200, json!({}));
    crate::api::quiet_chats::note_pushed(
        "19:q@thread.v2",
        &json!({ "id": "1797060958665", "messagetype": "ThreadActivity/AddMember",
                 "content": "<addmember><initiator>8:orgid:someone</initiator></addmember>" }),
        &me,
    );
    mark_chat_read_to_latest(&client, "19:q@thread.v2")
        .await
        .unwrap();
    let puts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PUT")
        .collect();
    assert_eq!(puts.len(), 1);
    let h = puts[0].json()["consumptionhorizon"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(h.starts_with("1797060958665;"), "{h}");
    assert!(server.requests_to(&format!("{conv}/messages")).is_empty());
}

#[tokio::test]
async fn the_newest_message_must_be_there() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = format!("{CHAT}/v1/users/ME/conversations/");
    server.json("GET", &conv, 200, json!({}));
    let e = mark_chat_read_to_latest(&client, "19:e@thread.v2")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Chat has no messages");
    // (An id that isn't text is no id: the chat's messages list, empty
    // here, is asked instead.)
    server.json("GET", &conv, 200, json!({ "lastMessage": { "id": 5 } }));
    let e = mark_chat_read_to_latest(&client, "19:e@thread.v2")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Chat has no messages");
    // Without a client message id the message's own id stands in; an id
    // that isn't a time can't be marked unread.
    server.json("GET", &conv, 200, json!({ "lastMessage": { "id": "x" } }));
    let e = mark_chat_unread_from_latest(&client, "19:e@thread.v2")
        .await
        .unwrap_err();
    assert_eq!(e.to_string(), "Message id is not a time");
    assert!(server.requests().iter().all(|r| r.method == "GET"));
}

#[tokio::test]
async fn read_receipts_follow_the_user_property() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/properties");
    server.sequence(
        "GET",
        &url,
        vec![
            Reply::json(200, json!({ "readReceiptsEnabled": "False" })),
            Reply::json(200, json!({ "readReceiptsEnabled": "true" })),
            Reply::json(200, json!({})),
        ],
    );
    assert!(!read_receipts_enabled(&client).await.unwrap());
    assert!(read_receipts_enabled(&client).await.unwrap());
    // Missing means on, as Teams has it.
    assert!(read_receipts_enabled(&client).await.unwrap());

    server.json("PUT", &url, 200, json!({}));
    set_read_receipts_enabled(&client, false).await.unwrap();
    set_read_receipts_enabled(&client, true).await.unwrap();
    let puts: Vec<_> = server
        .requests()
        .into_iter()
        .filter(|r| r.method == "PUT")
        .collect();
    assert_eq!(puts[0].url, format!("{url}?name=readReceiptsEnabled"));
    assert_eq!(puts[0].json(), json!({ "readReceiptsEnabled": "false" }));
    assert_eq!(puts[1].json(), json!({ "readReceiptsEnabled": "true" }));

    server.on("GET", &url, |_| Reply::text(200, "x"));
    assert!(
        format!("{:#}", read_receipts_enabled(&client).await.unwrap_err())
            .contains("User properties reply")
    );
}

#[tokio::test]
async fn favorites_come_in_teams_order() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/properties"),
        200,
        json!({ "favorites": "{\"19:b@thread.v2\":2,\"48:notes\":1,\"19:a@thread.v2\":2}" }),
    );
    assert_eq!(
        favorites(&client).await.unwrap(),
        ["48:notes", "19:a@thread.v2", "19:b@thread.v2"]
    );
    server.json("GET", CHAT, 200, json!({ "favorites": "not json" }));
    assert!(favorites(&client).await.unwrap().is_empty());
    server.json("GET", CHAT, 401, json!({}));
    assert!(
        favorites(&client)
            .await
            .unwrap_err()
            .to_string()
            .contains("401 Unauthorized")
    );
}

#[tokio::test]
async fn unread_chats_follow_teams_rule() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations");
    server.json(
        "GET",
        &url,
        200,
        json!({ "conversations": [
            // Someone else wrote after your horizon.
            { "id": "19:u1@thread.v2", "lastMessage": { "id": "1800", "from": "x/contacts/8:orgid:a" },
              "properties": { "consumptionhorizon": "1700;1;c" } },
            // Read up to the newest.
            { "id": "19:u2@thread.v2", "lastMessage": { "id": "1800", "from": "x/contacts/8:orgid:a" },
              "properties": { "consumptionhorizon": "1800;1;c" } },
            // Not a chat.
            { "id": "48:notifications", "lastMessage": { "id": "1900" } },
            { "lastMessage": {} },
        ]}),
    );

    let states = chat_unread_states(&client).await.unwrap();
    assert_eq!(
        states,
        [
            ("19:u1@thread.v2".to_string(), true),
            ("19:u2@thread.v2".to_string(), false),
            ("48:notifications".to_string(), false),
        ]
    );
    assert_eq!(unread_chat_ids(&client).await.unwrap(), ["19:u1@thread.v2"]);
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("100"));
    assert_eq!(sent[0].query("view").as_deref(), Some("msnp24Equivalent"));

    server.json("GET", &url, 500, json!({}));
    assert!(unread_chat_ids(&client).await.is_err());
}

// TASK-0707: the unread chats come from every slice of conversations, not
// only the latest hundred (OST Test 2's "OST TEST 348 invite" and "Event
// group: Quarterly all-hands" were past them, read in OST and unread in
// Teams); a pushed change still reads just the first slice.
// TASK-0707: a group chat made for you is listed without its AddMember
// (isemptyconversation, no lastMessage), as OST Test 2's are. It reads as
// read until OST is told of its AddMember, live or by the CSA sync's
// delta, as Teams desktop is; then it's unread, as Teams shows it. OST
// never reads a chat's messages for it (Teams hides those it never learned).
#[tokio::test]
async fn a_chat_listed_empty_reads_by_the_message_it_was_told_of() {
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap_or_default();
    let url = format!("{CHAT}/v1/users/ME/conversations");
    server.json(
        "GET",
        &url,
        200,
        json!({ "conversations": [
        { "id": "19:quiet@thread.v2", "lastMessage": {},
          "properties": { "isemptyconversation": "True" } },
    ], "_metadata": {} }),
    );
    assert!(unread_chat_ids(&client).await.unwrap().is_empty());
    crate::api::quiet_chats::note_pushed(
        "19:quiet@thread.v2",
        &json!({ "id": "1797060958665", "messagetype": "ThreadActivity/AddMember",
                 "content": "<addmember><initiator>8:orgid:someone</initiator></addmember>",
                 "from": "x/contacts/19:quiet@thread.v2",
                 "originalarrivaltime": "2026-12-12T07:35:58.665Z" }),
        &me,
    );
    assert_eq!(
        unread_chat_ids(&client).await.unwrap(),
        ["19:quiet@thread.v2"]
    );
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !r.url.contains("/messages"))
    );
}

// Codex on #486: a chat a message loss's resync read back (made while OST
// was closed) can be older than the latest hundred, when more than a
// hundred other chats changed meanwhile. Its unread check reads on through
// the slices until it comes, and no further; a pushed change's check still
// reads the first slice only.
#[tokio::test]
async fn a_recovered_chat_past_the_latest_hundred_is_read_back() {
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap_or_default();
    let url = format!("{CHAT}/v1/users/ME/conversations");
    let made = "19:made-while-away@thread.v2";
    // 120 chats changed after it, the latest first: a hundred in the first
    // slice, twenty and then the recovered chat in the second, and an
    // older slice past it.
    let changed = |n: usize| {
        json!({ "id": format!("19:changed-{n}@thread.v2"),
                "lastMessage": { "id": format!("{}", 1900 - n), "from": "x/contacts/8:orgid:a" },
                "properties": { "consumptionhorizon": format!("{};1;c", 1900 - n) } })
    };
    let first = json!({
        "conversations": (0..100).map(changed).collect::<Vec<_>>(),
        "_metadata": { "backwardLink": format!("{url}?view=msnp24Equivalent&syncState=second") }
    });
    let mut older: Vec<serde_json::Value> = (100..120).map(changed).collect();
    older.push(json!({ "id": made, "lastMessage": {},
                       "properties": { "isemptyconversation": "True" } }));
    let second = json!({
        "conversations": older,
        "_metadata": { "backwardLink": format!("{url}?view=msnp24Equivalent&syncState=third") }
    });
    let third = json!({ "conversations": [changed(200)], "_metadata": {} });
    server.on("GET", &url, move |req| {
        Reply::json(
            200,
            match req.query("syncState").as_deref() {
                Some("second") => second.clone(),
                Some("third") => third.clone(),
                _ => first.clone(),
            },
        )
    });
    // Its AddMember, as the resync's push kept it.
    crate::api::quiet_chats::note_pushed(
        made,
        &json!({ "id": "1797300000001", "messagetype": "ThreadActivity/AddMember",
                 "content": "<addmember><initiator>8:orgid:someone</initiator></addmember>",
                 "from": format!("x/contacts/{made}"),
                 "originalarrivaltime": "2026-12-17T10:00:00.001Z" }),
        &me,
    );
    // A pushed change's check: the latest hundred, without it.
    let latest = chat_unread_states(&client).await.unwrap();
    assert_eq!(latest.len(), 100);
    assert!(latest.iter().all(|(id, _)| id != made));
    assert_eq!(server.requests_to(&url).len(), 1);
    // The recovered chat's: on to the slice that has it, unread.
    let wanted = std::collections::HashSet::from([made.to_string()]);
    let states = chat_unread_states_covering(&client, &wanted).await.unwrap();
    assert_eq!(states.len(), 121);
    assert!(states.contains(&(made.to_string(), true)));
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[2].query("syncState").as_deref(), Some("second"));
    // A chat no slice has: on to the last slice, and no further.
    let gone = std::collections::HashSet::from(["19:gone@thread.v2".to_string()]);
    let states = chat_unread_states_covering(&client, &gone).await.unwrap();
    assert_eq!(states.len(), 122);
    assert_eq!(server.requests_to(&url).len(), 6);
}

#[tokio::test]
async fn unread_chats_come_from_every_slice() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations");
    let back = format!("{url}?view=msnp24Equivalent&syncState=older1");
    let newer = json!({ "conversations": [
        { "id": "19:new@thread.v2", "lastMessage": { "id": "1800", "from": "x/contacts/8:orgid:a" },
          "properties": { "consumptionhorizon": "1700;1;c" } },
    ], "_metadata": { "backwardLink": back } });
    let older = json!({ "conversations": [
        { "id": "19:old@thread.v2", "lastMessage": { "id": "900", "from": "x/contacts/8:orgid:a" },
          "properties": { "consumptionhorizon": "800;1;c" } },
        // (A chat both slices hold is counted once.)
        { "id": "19:new@thread.v2", "lastMessage": { "id": "1800", "from": "x/contacts/8:orgid:a" },
          "properties": { "consumptionhorizon": "1700;1;c" } },
    ], "_metadata": {} });
    server.on("GET", &url, move |req| {
        Reply::json(
            200,
            if req.query("syncState").is_some() {
                older.clone()
            } else {
                newer.clone()
            },
        )
    });
    assert_eq!(
        unread_chat_ids(&client).await.unwrap(),
        ["19:new@thread.v2", "19:old@thread.v2"]
    );
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].query("syncState").as_deref(), Some("older1"));
    assert_eq!(sent[1].query("pageSize").as_deref(), Some("100"));
    assert_eq!(
        chat_unread_states(&client).await.unwrap(),
        [("19:new@thread.v2".to_string(), true)]
    );

    // An older slice failing keeps what the first one gave.
    let first = json!({ "conversations": [
        { "id": "19:new@thread.v2", "lastMessage": { "id": "1800", "from": "x/contacts/8:orgid:a" },
          "properties": { "consumptionhorizon": "1700;1;c" } },
    ], "_metadata": { "backwardLink": format!("{url}?syncState=broken") } });
    server.on("GET", &url, move |req| {
        if req.query("syncState").is_some() {
            Reply::json(500, json!({}))
        } else {
            Reply::json(200, first.clone())
        }
    });
    assert_eq!(
        unread_chat_ids(&client).await.unwrap(),
        ["19:new@thread.v2"]
    );
}

#[tokio::test]
async fn a_known_persons_name_needs_no_lookup() {
    let server = MockServer::start();
    let client = server.sign_in();
    remember_name("8:orgid:known-0531", "Known Person");
    assert_eq!(
        person_name(&client, "8:orgid:known-0531").await.as_deref(),
        Some("Known Person")
    );
    // Not a work user's MRI with an object id: nobody to ask.
    assert_eq!(person_name(&client, "28:bot-0531").await, None);
    assert_eq!(person_name(&client, "8:orgid:not-a-guid").await, None);
    assert!(server.requests().is_empty());
}

/// History details (TASK-0630): a call's cards are gathered across the
/// chat's pages, while pages still hold them (a transcript a page newer
/// than its recording), until the history ends.
#[tokio::test]
async fn a_calls_recap_is_gathered_across_older_pages() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Arec%40thread.v2/messages");
    let older = format!("{url}?syncState=older&pageSize=200");
    let rec = |call: &str| {
        format!(
            r#"<URIObject type="Video.2/CallRecording.1"><RecordingStatus status="Success" code="200"></RecordingStatus><Title>Call with Ann</Title><Identifiers><Id type="callId" value="{call}" /><Id type="AMSDocumentID" value="doc-{call}" /></Identifiers><RecordingContent contentTypes="Recording" timestamp="2026-12-12T09:22:20Z" duration="0:00:57.6" canVideoExpire="False"><item type="onedriveForBusinessVideo" uri="https://x-my.sharepoint.com/rec" driveId="b!d" driveItemId="01I" /></RecordingContent></URIObject>"#
        )
    };
    let transcript = r#"<URIObject type="Video.2/CallTranscript.1"><RecordingStatus status="Success" code="200"></RecordingStatus><Identifiers><Id type="callId" value="c3" /></Identifiers><RecordingContent contentTypes="Transcript" timestamp="2026-12-12T09:24:00Z" duration="0:00:57.6" /></URIObject>"#;
    let card = |id: &str, kind: &str, content: String| json!({ "id": id, "messagetype": kind, "content": content });
    let newest = json!({
        "messages": [
            message("4", "8:orgid:a", "<p>later</p>"),
            card("3", "RichText/Media_CallTranscript", transcript.to_string()),
        ],
        "_metadata": { "backwardLink": older },
    });
    let oldest = json!({
        "messages": [
            card("2", "RichText/Media_CallRecording", rec("c3")),
            card("1", "RichText/Media_CallRecording", rec("c1")),
        ],
        "_metadata": {},
    });
    server.on("GET", &url, move |r| {
        Reply::json(
            200,
            if r.query("syncState").as_deref() == Some("older") {
                oldest.clone()
            } else {
                newest.clone()
            },
        )
    });
    // Only on the older page.
    let r = call_recap(&client, "19:rec@thread.v2", "c1")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r.subject, "Call with Ann");
    assert_eq!(r.recordings[0].item_id, "01I");
    assert!(!r.transcript);
    assert_eq!(server.requests_to(&url).len(), 2);
    // Its transcript on the newest page, its recording on the older one:
    // both.
    let r = call_recap(&client, "19:rec@thread.v2", "c3")
        .await
        .unwrap()
        .unwrap();
    assert!(r.transcript);
    assert_eq!(r.recordings.len(), 1);
    assert_eq!(server.requests_to(&url).len(), 4);
    // Not in the chat at all: every page, then none.
    assert!(
        call_recap(&client, "19:rec@thread.v2", "c2")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(server.requests_to(&url).len(), 6);
}

/// TASK-0707: a message read from a chat made while OST was away, handed
/// to the push handling as the `NewMessage` push Trouter would have brought:
/// the chat is named, and it's unread when someone else added you.
#[test]
fn a_chat_read_after_a_message_loss_is_handled_as_its_push() {
    let chat = "19:00000000000000000000000000000002@thread.v2";
    let added = json!({
        "id": "1797309257720",
        "conversationid": chat,
        "conversationLink": format!("https://teams.microsoft.com/api/chatsvc/amer/v1/users/ME/conversations/{chat}"),
        "type": "Message",
        "messagetype": "ThreadActivity/AddMember",
        "content": "<addmember><eventtime>1797309257719</eventtime><initiator>8:orgid:someone</initiator></addmember>",
        "from": "https://teams.microsoft.com/api/chatsvc/amer/v1/users/ME/contacts/19:00000000000000000000000000000002@thread.v2",
        "originalarrivaltime": "2026-12-15T04:34:17.720Z"
    });
    let push = as_new_message_push(chat, &added, 7);
    let p = crate::event_hub::ChatPush::parse(&push);
    assert_eq!(p.conversation_ids(), [chat]);
    assert_eq!(p.unread_conversation_ids("8:orgid:me"), [chat]);
    // Marked as read back: the push handling lets the chat's read horizon
    // say whether it's unread (it may have been read elsewhere meanwhile),
    // and notifies nothing for it (Codex on #486).
    assert_eq!(recovered_push_session(&push), Some(7));
    // The service's own pushes aren't.
    let pushed = json!({"type": "EventMessage", "resourceType": "NewMessage", "resource": added});
    assert_eq!(recovered_push_session(&pushed.to_string()), None);
    assert_eq!(recovered_push_session("not json"), None);
}

// Codex on #486: a chat's page read back after a message loss keeps its
// AddMember before the chat stops being pending, not only when the push
// handling takes its pushes (OST may close in between), and only for the
// sign-in it was read in.
#[tokio::test]
async fn a_read_back_chats_addmember_is_kept_before_its_pushes_are_taken() {
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap_or_default();
    let chat = "19:readback-kept@thread.v2";
    let late = "19:readback-late@thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations"),
        200,
        json!({ "conversations": [
            { "id": chat, "lastMessage": {}, "properties": { "isemptyconversation": "True" } },
            { "id": late, "lastMessage": {}, "properties": { "isemptyconversation": "True" } },
        ], "_metadata": {} }),
    );
    let added = |chat: &str| {
        json!({ "id": "1797309257720", "conversationid": chat, "type": "Message",
                "messagetype": "ThreadActivity/AddMember",
                "content": "<addmember><initiator>8:orgid:someone</initiator></addmember>",
                "from": format!("x/contacts/{chat}"),
                "originalarrivaltime": "2026-12-15T04:34:17.720Z" })
    };
    let topic = json!({ "id": "1797309257730", "type": "Message", "messagetype": "RichText/Html",
                        "content": "<p>hello</p>", "from": "x/contacts/8:orgid:someone",
                        "originalarrivaltime": "2026-12-15T04:34:17.730Z" });
    assert!(unread_chat_ids(&client).await.unwrap().is_empty());
    // The page (newest first): the pushes come oldest first, each marked.
    let session = crate::auth::session();
    let pushes = recovered_pushes(chat, &[topic.clone(), added(chat)], &me, session);
    assert_eq!(pushes.len(), 2);
    assert!(pushes[0].contains("ThreadActivity/AddMember"));
    assert!(
        pushes
            .iter()
            .all(|p| recovered_push_session(p) == Some(session))
    );
    // None taken yet, and the chat already reads unread.
    assert_eq!(unread_chat_ids(&client).await.unwrap(), [chat]);
    // Read for a sign-in that has ended: nothing kept.
    recovered_pushes(late, &[added(late)], &me, session.wrapping_sub(1));
    assert_eq!(unread_chat_ids(&client).await.unwrap(), [chat]);
}

/// An open from a kept copy gives the chat's members as kept; they go into
/// the same decision as any others (TASK-0917 on TASK-0916): read receipts
/// switched off since the copy was kept read nothing (not the roster, not
/// the horizons) and keep no Seen, the kept horizons dropped with it.
#[tokio::test]
async fn kept_members_with_receipts_off_since_read_nothing_and_keep_no_seen() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = "19:kept-0917@thread.v2";
    let seg = crate::api::path_segment(conv);
    let horizons = format!("{CHAT}/v1/threads/{seg}/consumptionhorizons");
    let roster = format!("{CHAT}/v1/threads/{seg}?view");
    server.json("GET", &horizons, 200, json!({ "consumptionhorizons": [] }));
    let members: Vec<String> = vec![me(), "8:orgid:k1".into(), "8:orgid:k2".into()];
    // Kept as an earlier open read them: Ann has read 1700.
    keep_horizons_for_tests(
        conv,
        json!({ "consumptionhorizons": [{ "id": "8:orgid:k1", "consumptionhorizon": "1700;1700;c1700" }] }),
        &me(),
        members.clone(),
    );
    assert!(kept_seen_rule(conv).is_some());
    assert_eq!(kept_members(conv).as_deref(), Some(members.as_slice()));

    crate::api::user_props::keep_in_this_test();
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/properties"),
        200,
        json!({ "readReceiptsEnabled": "false" }),
    );
    assert!(!read_receipts_enabled(&client).await.unwrap());

    crate::api::chat::note_roster_versions([(conv, "7".to_string())]);
    let seen = peer_read_horizon_among(&client, conv, Some((members, "6/7")))
        .await
        .unwrap();
    assert_eq!(seen, None);
    assert!(server.requests_to(&horizons).is_empty());
    assert!(server.requests_to(&roster).is_empty());
    // The typing limit has the kept members' count at once: no roster read
    // in the background for it.
    assert_eq!(roster_size(conv), Some(3));
    // No Seen kept past it: a pushed receipt has nothing to move.
    assert_eq!(kept_seen_rule(conv), None);
    assert_eq!(kept_members(conv), None);
    assert_eq!(
        seen_after_receipt(conv, "8:orgid:k2", "1701;1701;c1701", None),
        None
    );
}

/// What this run knows of a chat's members comes before a kept copy's (which
/// may be the last run's): kept with 3, grown to 21 since (as a pushed roster
/// leaves it), an open from the kept copy reads nothing, keeps no Seen and
/// drops the kept horizons (TASK-0917 on TASK-0916).
#[tokio::test]
async fn members_known_now_come_before_the_kept_copys() {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = "19:grown-0917@thread.v2";
    let seg = crate::api::path_segment(conv);
    let horizons = format!("{CHAT}/v1/threads/{seg}/consumptionhorizons");
    let roster = format!("{CHAT}/v1/threads/{seg}?view");
    server.json("GET", &horizons, 200, json!({ "consumptionhorizons": [] }));
    let kept: Vec<String> = vec![me(), "8:orgid:g1".into(), "8:orgid:g2".into()];
    keep_horizons_for_tests(
        conv,
        json!({ "consumptionhorizons": [{ "id": "8:orgid:g1", "consumptionhorizon": "1700;1700;c1700" }] }),
        &me(),
        kept.clone(),
    );
    let mut now = vec![me()];
    now.extend((1..21).map(|i| format!("8:orgid:g{i}")));
    crate::api::chat::remember_members(conv, now);

    crate::api::chat::note_roster_versions([(conv, "7".to_string())]);
    let seen = peer_read_horizon_among(&client, conv, Some((kept, "6/7")))
        .await
        .unwrap();
    assert_eq!(seen, None);
    assert!(server.requests_to(&horizons).is_empty());
    assert!(server.requests_to(&roster).is_empty());
    assert_eq!(kept_seen_rule(conv), None);
    assert_eq!(roster_size(conv), Some(21));
}

/// A kept copy's members count only while the chat list gives the roster
/// version they were kept at (as Teams' store keeps a chat's `memberIds` by
/// it); else the roster is read with the horizons, and Seen goes by it.
/// `how`: "same", "changed" (the list gave another since), "unknown" (no
/// list version yet), "forgotten" (a pushed thread update) or
/// "forgotten-old" (a pushed thread update, then a chat-list answer asked
/// before it giving the old version again).
async fn kept_roster_at(how: &str) -> (usize, usize, Option<Vec<String>>) {
    let server = MockServer::start();
    let client = server.sign_in();
    let conv = format!("19:roster-{how}-0917@thread.v2");
    let seg = crate::api::path_segment(&conv);
    let horizons = format!("{CHAT}/v1/threads/{seg}/consumptionhorizons");
    let roster = format!("{CHAT}/v1/threads/{seg}?view");
    server.json("GET", &horizons, 200, json!({ "consumptionhorizons": [] }));
    server.json(
        "GET",
        &roster,
        200,
        json!({ "members": [{ "id": me() }, { "id": "8:orgid:new1" }] }),
    );
    let kept: Vec<String> = vec![me(), "8:orgid:old1".into(), "8:orgid:old2".into()];
    match how {
        "same" | "forgotten" | "forgotten-old" => {
            crate::api::chat::note_roster_versions([(conv.as_str(), "7".to_string())])
        }
        "changed" => {
            crate::api::chat::note_roster_versions([(conv.as_str(), "7".to_string())]);
            crate::api::chat::note_roster_versions([(conv.as_str(), "8".to_string())]);
        }
        _ => {}
    }
    if how.starts_with("forgotten") {
        crate::api::chat::forget_members(&conv);
    }
    if how == "forgotten-old" {
        crate::api::chat::note_roster_versions([(conv.as_str(), "7".to_string())]);
    }
    peer_read_horizon_among(&client, &conv, Some((kept, "6/7")))
        .await
        .unwrap();
    (
        server.requests_to(&horizons).len(),
        server.requests_to(&roster).len(),
        kept_members(&conv),
    )
}

#[tokio::test]
async fn a_kept_roster_of_the_lists_version_is_used() {
    let (h, r, members) = kept_roster_at("same").await;
    assert_eq!((h, r), (1, 0));
    assert_eq!(members.unwrap().len(), 3);
}

#[tokio::test]
async fn a_kept_roster_the_list_has_moved_past_is_read_again() {
    let (h, r, members) = kept_roster_at("changed").await;
    assert_eq!((h, r), (1, 1));
    let members = members.unwrap();
    assert_eq!(members.len(), 2);
    assert!(members.iter().any(|m| m == "8:orgid:new1"), "{members:?}");
}

#[tokio::test]
async fn a_kept_roster_without_a_list_version_is_read_again() {
    let (h, r, members) = kept_roster_at("unknown").await;
    assert_eq!((h, r), (1, 1));
    assert_eq!(members.unwrap().len(), 2);
}

#[tokio::test]
async fn a_kept_roster_of_a_forgotten_chat_is_read_again() {
    let (h, r, members) = kept_roster_at("forgotten").await;
    assert_eq!((h, r), (1, 1));
    assert_eq!(members.unwrap().len(), 2);
}

/// A chat-list answer asked before a pushed roster change can give the old
/// roster version again: once this run has seen the change, the kept copy's
/// roster doesn't count any more; the roster is read, with the new member.
#[tokio::test]
async fn a_kept_roster_of_a_forgotten_chat_is_read_again_though_the_old_list_comes_back() {
    let (h, r, members) = kept_roster_at("forgotten-old").await;
    assert_eq!((h, r), (1, 1));
    let members = members.unwrap();
    assert_eq!(members.len(), 2);
    assert!(members.iter().any(|m| m == "8:orgid:new1"), "{members:?}");
}

/// A roster read after a pushed change is still dropped when the chat list
/// later gives another roster version (a member added while another chat
/// was open, whose push forgets nothing here), as on main.
#[test]
fn a_roster_read_after_a_change_goes_when_the_list_gives_another_version() {
    let conv = "19:roster-after-forget-0917@thread.v2";
    crate::api::chat::note_roster_versions([(conv, "7".to_string())]);
    crate::api::chat::forget_members(conv);
    crate::api::chat::remember_members(conv, vec![me(), "8:orgid:eight".into()]);
    assert!(crate::api::chat::known_member_ids(conv).is_some());
    crate::api::chat::note_roster_versions([(conv, "9".to_string())]);
    assert_eq!(crate::api::chat::known_member_ids(conv), None);
}

const POLICIES: &str = "https://teams.microsoft.com/api/mt/amer/beta/users/effectivePolicies";

/// The middle tier's effective policies, as live ("{namespace}": {"value":
/// …}), with this `readReceiptsEnabledType` (None: left out).
fn receipts_policy(server: &MockServer, value: Option<&str>) {
    let mut policy = json!({ "createCustomEmojis": true });
    if let Some(v) = value {
        policy["readReceiptsEnabledType"] = json!(v);
    }
    server.json(
        "POST",
        POLICIES,
        200,
        json!({ "teamsMessagingPolicy": { "value": policy } }),
    );
}

/// The same policy read OST makes for the custom emoji and link previews.
async fn read_policy(client: &TeamsClient) {
    crate::api::custom_emoji::messaging_policy(client)
        .await
        .unwrap();
}

/// A chat with these members, whose other members (at most the first two)
/// have read up to 200; its read horizons' URL.
fn receipts_chat(server: &MockServer, chat: &str, members: &[String]) -> String {
    let thread = format!("{CHAT}/v1/threads/{}", crate::api::path_segment(chat));
    server.json(
        "GET",
        &format!("{thread}?view"),
        200,
        json!({ "members": members.iter().map(|m| json!({ "id": m })).collect::<Vec<_>>() }),
    );
    let horizons = format!("{thread}/consumptionhorizons");
    let read: Vec<_> = members
        .iter()
        .filter(|m| **m != me())
        .map(|m| json!({ "id": m, "consumptionhorizon": "200;1;x", "messageVisibilityTime": 10 }))
        .collect();
    server.json(
        "GET",
        &horizons,
        200,
        json!({ "consumptionhorizons": read }),
    );
    horizons
}

const READ_TO_200: SeenRule = SeenRule {
    read_to: 200,
    visible_from: 10,
};

fn group_of(n: usize) -> Vec<String> {
    let mut m = vec![me()];
    m.extend((1..n).map(|i| format!("8:orgid:m{i}")));
    m
}

/// TASK-1177: the messaging policy decides whose read receipts are on, as
/// Teams' resolver (receiptsEnabledType): "None" nobody's, "Everyone"
/// everybody's whatever the own switch says; "UserPreference", a value not
/// known, one left out, or a policy that couldn't be read: the own switch.
/// One policy read each, none made for the receipts.
#[tokio::test]
async fn read_receipts_follow_the_messaging_policy() {
    // (policy, whether it can be read, own switch, receipts on)
    let rows: [(Option<&str>, bool, Option<&str>, bool); 14] = [
        (Some("None"), true, Some("true"), false),
        (Some("None"), true, Some("false"), false),
        (Some("None"), true, None, false),
        (Some("Everyone"), true, Some("true"), true),
        (Some("Everyone"), true, Some("false"), true),
        (Some("Everyone"), true, None, true),
        (Some("UserPreference"), true, Some("true"), true),
        (Some("UserPreference"), true, Some("false"), false),
        (Some("UserPreference"), true, None, true),
        (Some("SomethingNew"), true, Some("false"), false),
        (Some("SomethingNew"), true, None, true),
        (None, true, Some("false"), false),
        (None, false, Some("false"), false),
        (None, false, None, true),
    ];
    for (i, (policy, readable, own, on)) in rows.into_iter().enumerate() {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        let case = format!("policy {policy:?} (read: {readable}), own switch {own:?}");
        if let Some(own) = own {
            crate::api::user_props::note_saved(&client, "readReceiptsEnabled", own);
        }
        if readable {
            receipts_policy(&server, policy);
            read_policy(&client).await;
        } else {
            server.json("POST", POLICIES, 500, json!({}));
            assert!(
                crate::api::custom_emoji::messaging_policy(&client)
                    .await
                    .is_err()
            );
        }
        let group = format!("19:policy-1177-{i}@thread.v2");
        let one = format!(
            "19:{}_99999999-0000-0000-0000-0000001177{i:02}@unq.gbl.spaces",
            crate::test_support::ME_OID
        );
        for (chat, members) in [
            (&group, group_of(3)),
            (&one, one_on_one_members(&one).unwrap()),
        ] {
            let horizons = receipts_chat(&server, chat, &members);
            let seen = peer_read_horizon(&client, chat).await.unwrap();
            let asked = server.requests_to(&horizons).len();
            assert_eq!(asked, usize::from(on), "read horizons asked, {case}");
            assert_eq!(seen, on.then_some(READ_TO_200), "Seen, {case}");
        }
        assert_eq!(server.requests_to(POLICIES).len(), 1, "{case}");
    }
}

/// TASK-1177: "Everyone" with the own switch off still asks nothing for a
/// chat that doesn't qualify: a 1:1 with a bot, a group over 20, a chat of
/// one, your notes, a channel; a group of 20 qualifies.
#[tokio::test]
async fn everyones_read_receipts_still_need_a_chat_that_qualifies() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "false");
    receipts_policy(&server, Some("Everyone"));
    read_policy(&client).await;
    for (chat, members, asks) in [
        ("19:twenty-1177@thread.v2", group_of(20), 1),
        ("19:large-1177@thread.v2", group_of(21), 0),
        ("19:alone-1177@thread.v2", group_of(1), 0),
        (
            "19:bot-1177@thread.v2",
            vec![me(), "28:bot-1177".to_string()],
            0,
        ),
        ("19:channel-1177@thread.tacv2", group_of(3), 0),
    ] {
        let horizons = receipts_chat(&server, chat, &members);
        // (Its roster known, as the chat list has it: decided at once.)
        chat_member_ids(&client, chat).await.unwrap();
        let seen = peer_read_horizon(&client, chat).await.unwrap();
        assert_eq!(server.requests_to(&horizons).len(), asks, "{chat}");
        assert_eq!(seen, (asks == 1).then_some(READ_TO_200), "{chat}");
    }
}

/// TASK-1263: Read by follows the whole rule Seen follows, decided before
/// the read horizons are asked for. None of the chats Teams doesn't read
/// them for has a list, and where receipts or the chat's kind decide it,
/// nothing at all is asked, its members neither.
#[tokio::test]
async fn read_by_is_asked_only_where_seen_is() {
    let bot = |n: usize| {
        let mut m = group_of(n);
        m.push("28:bot-1263".to_string());
        m
    };
    let one_with_a_bot = bot(1);
    // (Your policy, your own switch; what is asked: "" nothing, "members",
    // or "horizons" too, with the readers and the total then.)
    let rows = [
        (
            "your switch off",
            None,
            "false",
            "g1",
            group_of(3),
            "",
            None,
        ),
        (
            "on",
            None,
            "true",
            "g2",
            group_of(3),
            "horizons",
            Some((2, 2)),
        ),
        (
            "off, Everyone",
            Some("Everyone"),
            "false",
            "g3",
            group_of(3),
            "horizons",
            Some((2, 2)),
        ),
        (
            "on, None",
            Some("None"),
            "true",
            "g4",
            group_of(3),
            "",
            None,
        ),
        (
            "20 members",
            None,
            "true",
            "g5",
            group_of(20),
            "horizons",
            Some((19, 19)),
        ),
        (
            "21 members",
            None,
            "true",
            "g6",
            group_of(21),
            "members",
            None,
        ),
        ("alone", None, "true", "g7", group_of(1), "members", None),
        (
            "you and a bot",
            None,
            "true",
            "g8",
            one_with_a_bot,
            "members",
            None,
        ),
        (
            "a group with a bot",
            None,
            "true",
            "g9",
            bot(2),
            "horizons",
            Some((2, 2)),
        ),
        ("a channel", None, "true", "channel", group_of(3), "", None),
    ];
    for (case, policy, own, name, members, asks, list) in rows {
        let server = MockServer::start();
        server.mint_tokens();
        let client = server.sign_in();
        crate::api::user_props::note_saved(&client, "readReceiptsEnabled", own);
        if policy.is_some() {
            receipts_policy(&server, policy);
            read_policy(&client).await;
        }
        let kind = if name == "channel" { "tacv2" } else { "v2" };
        let chat = format!("19:{name}-1263@thread.{kind}");
        let horizons = receipts_chat(&server, &chat, &members);
        let before = server.requests().len();
        let got = crate::api::msgactions::readers(&client, &chat, 100)
            .await
            .unwrap();
        assert_eq!(got.map(|(who, total)| (who.len(), total)), list, "{case}");
        let read = server.requests_to(&horizons).len();
        assert_eq!(read, usize::from(asks == "horizons"), "horizons, {case}");
        let all = server.requests().len() - before;
        assert_eq!(all - read, usize::from(!asks.is_empty()), "members, {case}");
    }
}

/// TASK-1177: the policy comes after chats were opened. "None" takes every
/// Seen kept back, for a receipt or a roster change pushed since too, and
/// Read by asks nothing; read again as "Everyone", the next read asks.
#[tokio::test]
async fn a_policy_that_comes_later_takes_a_kept_seen_back() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:later-1177@thread.v2";
    let horizons = receipts_chat(&server, chat, &group_of(3));
    let asked = || server.requests_to(&horizons).len();
    assert_eq!(
        peer_read_horizon(&client, chat).await.unwrap(),
        Some(READ_TO_200)
    );
    receipts_policy(&server, Some("None"));
    read_policy(&client).await;
    assert_eq!(kept_seen_rule(chat), Some(None), "the kept Seen stayed");
    assert_eq!(
        seen_after_receipt(chat, "8:orgid:m1", "300;2;x", Some(10)),
        Some(None),
        "a pushed receipt brought Seen back"
    );
    assert_eq!(
        seen_after_roster(chat, group_of(3)),
        Some(None),
        "a roster change brought Seen back"
    );
    let readers = crate::api::msgactions::readers(&client, chat, 100)
        .await
        .unwrap();
    assert_eq!(readers, None, "Read by listed someone");
    assert_eq!(peer_read_horizon(&client, chat).await.unwrap(), None);
    assert_eq!(asked(), 1, "read horizons asked under None");

    receipts_policy(&server, Some("Everyone"));
    read_policy(&client).await;
    assert_eq!(
        peer_read_horizon(&client, chat).await.unwrap(),
        Some(READ_TO_200)
    );
    assert_eq!(asked(), 2);
}

/// TASK-1177: the policy is read while a chat's read horizons are on their
/// way: "None" then shows none of them.
#[tokio::test]
async fn a_policy_that_comes_during_the_read_drops_its_seen() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let chat = "19:during-1177@thread.v2";
    let horizons = receipts_chat(&server, chat, &group_of(3));
    chat_member_ids(&client, chat).await.unwrap();
    receipts_policy(&server, Some("None"));
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (
        std::sync::Mutex::new(entered_tx),
        std::sync::Mutex::new(released),
    );
    server.on("GET", &horizons, move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        let _ = released.lock().unwrap().recv();
        Reply::json(
            200,
            json!({ "consumptionhorizons": [
                { "id": "8:orgid:m1", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 10 },
                { "id": "8:orgid:m2", "consumptionhorizon": "200;1;x", "messageVisibilityTime": 10 },
            ]}),
        )
    });
    let policy = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        read_policy(&client).await;
        release.send(()).unwrap();
    };
    let (seen, ()) = tokio::join!(peer_read_horizon(&client, chat), policy);
    assert_eq!(seen.unwrap(), None, "Seen under None");
    assert_eq!(kept_seen_rule(chat), None);
}

/// TASK-1177: the policy is the account's: after another account signs in,
/// the first one's says nothing about it, and the first finds its own again.
#[tokio::test]
async fn a_receipts_policy_is_its_own_accounts() {
    let server = MockServer::start();
    server.mint_tokens();
    let first = server.sign_in();
    receipts_policy(&server, Some("None"));
    read_policy(&first).await;
    let mut other = crate::test_support::signed_in_config();
    other.set_identity(crate::identity::AccountIdentity::work(
        "99999999-0000-0000-0000-000000001177",
        Some(crate::test_support::TENANT.into()),
        Some("Other User".into()),
        Some("other.user@example.test".into()),
    ));
    let second = server.sign_in_with(other);
    let chat = "19:switch-1177@thread.v2";
    let mut members = group_of(3);
    members[0] = second.self_mri().unwrap();
    receipts_chat(&server, chat, &members);
    assert_eq!(
        peer_read_horizon(&second, chat).await.unwrap(),
        Some(READ_TO_200),
        "the first account's policy held the second's"
    );
    let first = server.sign_in();
    let chat = "19:switch-back-1177@thread.v2";
    receipts_chat(&server, chat, &group_of(3));
    assert_eq!(peer_read_horizon(&first, chat).await.unwrap(), None);
}

/// TASK-1177: a change of the policy is told once, and only when it turns
/// receipts on or off for the account (so the open chat asks no more than
/// it must); a failed read, or a reply without the messaging policy, leaves
/// what was known.
#[tokio::test]
async fn a_changed_receipts_policy_is_told_once() {
    use crate::api::receipts_policy::{ReceiptsPolicy, hides_seen, of, take_changed};
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    assert!(!take_changed(&client));
    for same in ["UserPreference", "Everyone", "UserPreference"] {
        receipts_policy(&server, Some(same));
        read_policy(&client).await;
        assert!(!take_changed(&client), "{same}: receipts were on already");
    }
    receipts_policy(&server, Some("None"));
    read_policy(&client).await;
    assert!(take_changed(&client));
    assert!(!take_changed(&client), "told twice");
    assert!(hides_seen());
    for (status, reply) in [
        (500, json!({})),
        (200, json!({})),
        (200, json!({ "policies": [] })),
        (200, json!({ "teamsMeetingPolicy": { "value": {} } })),
    ] {
        server.json("POST", POLICIES, status, reply.clone());
        let _ = crate::api::custom_emoji::messaging_policy(&client).await;
        assert_eq!(of(&me()), ReceiptsPolicy::Nobody, "{status} {reply}");
    }
    receipts_policy(&server, None);
    read_policy(&client).await;
    assert_eq!(of(&me()), ReceiptsPolicy::UserPreference);
    assert!(take_changed(&client) && !hides_seen());
}

/// With your own switch off, receipts are off under "UserPreference" and
/// under "None" alike; going into "None" and back is still told once each,
/// so the open chat drops a Read by list or a kept Seen drawn before, and
/// shows them again after (Codex on #1124).
#[tokio::test]
async fn going_into_none_is_told_with_your_own_switch_off() {
    use crate::api::receipts_policy::{hides_seen, take_changed};
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "false");
    receipts_policy(&server, Some("UserPreference"));
    read_policy(&client).await;
    assert!(
        !take_changed(&client),
        "off before, off now, nothing hidden"
    );
    receipts_policy(&server, Some("None"));
    read_policy(&client).await;
    assert!(take_changed(&client), "into None");
    assert!(hides_seen());
    assert!(!take_changed(&client), "told twice");
    receipts_policy(&server, Some("UserPreference"));
    read_policy(&client).await;
    assert!(take_changed(&client), "out of None");
    assert!(hides_seen(), "your own switch is still off");
    crate::api::user_props::note_saved(&client, "readReceiptsEnabled", "true");
    assert!(!hides_seen());
}
