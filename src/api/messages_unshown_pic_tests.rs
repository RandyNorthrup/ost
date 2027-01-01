// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A picture the client can't show (an AMS picture without a usable id or
//! address) is shown as its text, never dropped, and never hides its
//! message, whichever way the message is read (TASK-1139).

use super::*;
use crate::test_support::{ME_OID, MockServer};
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";
const AMS: &str = "http://schema.skype.com/AMSImage";
const OBJ: &str = "https://us-api.asm.skype.com/v1/objects/0-wus-d1-0123abcd/views/imgo";

/// A picture Teams shows from AMS (`images`).
fn good() -> String {
    format!(
        r#"<img itemtype="{AMS}" src="{OBJ}" itemid="0-wus-d1-0123abcd" width="250" height="200" alt="image" style="vertical-align:bottom">"#
    )
}

/// AMS pictures the client can't show: (tag, its text). (Also the other
/// places that read a message's content: the chat list's preview, a
/// notification, Activity, the unread state.)
pub(crate) fn rejected() -> Vec<(String, &'static str)> {
    vec![
        // No itemid.
        (
            format!(
                r#"<img itemtype="{AMS}" src="{OBJ}" width="250" height="200" alt="the whiteboard">"#
            ),
            "the whiteboard",
        ),
        // An itemid that isn't an id, and no description.
        (
            format!(r#"<img itemtype="{AMS}" src="{OBJ}" itemid="id&amp;1" alt="">"#),
            "Image",
        ),
        // Not at an AMS address (never fetched: it would carry our token);
        // a description with markup in it stays text.
        (
            format!(
                r#"<img itemtype="{AMS}" src="https://example.com/x.png" itemid="0-wus-d1-0123abcd" alt="&lt;b&gt;bold&lt;/b&gt; &amp; &quot;q&quot;">"#
            ),
            "&lt;b&gt;bold&lt;/b&gt; &amp; &quot;q&quot;",
        ),
    ]
}

fn raw(id: &str, from: &str, html: &str) -> serde_json::Value {
    json!({
        "id": id,
        "clientmessageid": format!("c{id}"),
        "messagetype": "RichText/Html",
        "contenttype": "Text",
        "content": html,
        "from": format!("{CHAT}/v1/users/ME/contacts/{from}"),
        "imdisplayname": "Ann",
        "conversationid": "19:odd@thread.v2",
        "originalarrivaltime": "2026-12-25T10:00:00.000Z",
        "composetime": "2026-12-25T10:00:00.000Z",
    })
}

/// All a view draws as HTML: its head and its parts.
fn drawn(v: &MessageView) -> String {
    let mut out = v.html.clone();
    for p in &v.flow {
        out.push_str(&p.html);
    }
    out
}

/// Nothing of a picture's address or id is drawn or linked.
fn nothing_fetched(html: &str) {
    for bad in [
        "<img",
        "<a ",
        "asm.skype.com",
        "example.com",
        "0-wus-d1",
        "id&amp;1",
        "itemid",
    ] {
        assert!(!html.contains(bad), "{bad} in {html}");
    }
}

/// The predicate is exactly what `images` and `media` take, both ways:
/// a tag it says is shown is in one of them; one it says isn't is in
/// neither and is drawn as its text.
#[test]
fn shown_as_a_picture_is_what_images_and_media_take() {
    let gif = r#"<img src="https://media4.giphy.com/media/abc/giphy.gif" alt="wave" width="200" height="150">"#;
    let sticker = r#"<img itemtype="http://schema.skype.com/Sticker" src="https://teams.public.onecdn.static.microsoft/evergreen-assets/stickers/a.png" alt="hi">"#;
    let mut table: Vec<(String, bool)> =
        vec![(good(), true), (gif.into(), true), (sticker.into(), true)];
    table.extend(rejected().into_iter().map(|(t, _)| (t, false)));
    for (tag, shown) in &table {
        let html = format!("<p>{tag}</p>");
        let taken = !inline_images(&html).is_empty() || !message_media(&html).is_empty();
        // (sanitize_core holds a tag without its angle brackets.)
        let inner = &tag[1..tag.len() - 1];
        assert_eq!(shown_as_picture(inner), *shown, "{tag}");
        assert_eq!(shown_as_picture(tag), *shown, "{tag}");
        assert_eq!(taken, *shown, "{tag}");
        let clean = sanitize_html(&html);
        assert!(!clean.contains("<img"), "{clean}");
        assert_eq!(
            super::super::strip_html(&clean).trim().is_empty(),
            *shown,
            "{clean}"
        );
    }
}

/// A message of only such a picture shows, as its text: escaped, "Image"
/// without a description, nothing fetched or linked. Next to a good
/// picture, both show where they were written.
#[test]
fn a_picture_the_client_cant_show_is_its_text() {
    for (tag, text) in rejected() {
        let v = view_of(
            &raw("1", "8:orgid:a", &format!("<p>{tag}</p>")),
            "8:orgid:me",
            "",
        )
        .expect("shown");
        assert!(v.images.is_empty() && v.media.is_empty());
        let html = drawn(&v);
        assert!(html.contains(text), "{text} not in {html}");
        nothing_fetched(&html);
        assert_eq!(v.text, super::super::strip_html(text));

        let v = view_of(
            &raw(
                "2",
                "8:orgid:a",
                &format!("<p>before</p><p>{tag}</p><p>{}</p><p>after</p>", good()),
            ),
            "8:orgid:me",
            "",
        )
        .expect("shown");
        assert_eq!(v.images.len(), 1);
        assert_eq!(super::super::strip_html(&v.html).trim(), "before");
        let parts: Vec<String> = v
            .flow
            .iter()
            .map(|p| match p.pic {
                Some(k) => format!("pic{k}"),
                None => super::super::strip_html(&p.html).trim().to_string(),
            })
            .collect();
        assert_eq!(
            parts,
            [super::super::strip_html(text).as_str(), "pic0", "after"]
        );
    }
}

/// Your own message with one still edits as before: the edit form keeps
/// its marker (what the edit does with it isn't this change's).
#[test]
fn the_edit_form_still_sees_the_picture() {
    let (tag, _) = &rejected()[0];
    let html = format!("<p>{tag}</p>");
    let (marked, pics) = sanitize_core(&html, &[], true, false);
    assert_eq!(pics.len(), 1);
    assert!(marked.contains(&pic_marker(0)));
    assert!(!marked.contains("the whiteboard"));
}

fn odd(id: &str) -> serde_json::Value {
    raw(id, "8:orgid:a", &format!("<p>{}</p>", rejected()[0].0))
}

/// 1: a chat's page and the chat reader's messages (threads, export).
#[tokio::test]
async fn a_page_keeps_it() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{CHAT}/v1/users/ME/conversations/19%3Aodd%40thread.v2/messages");
    server.json(
        "GET",
        &url,
        200,
        json!({"messages": [raw("3", "8:orgid:a", "<p>third</p>"), odd("2"), raw("1", "8:orgid:a", "<p>first</p>")], "_metadata": {}}),
    );
    let page = read_timeline_page(&client, "19:odd@thread.v2", 50, None)
        .await
        .unwrap();
    let ids: Vec<&str> = page.messages.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "3"]);
    assert_eq!(page.messages[1].text, "the whiteboard");

    let rows = super::super::chat::read_messages_data(&client, "19:odd@thread.v2", 3)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1].content, "the whiteboard");
}

/// 3: one message read by id; and a search hit, whose row is filled from
/// it (find's rows; the search page's rows read it the same way).
#[tokio::test]
async fn one_read_by_id_and_a_search_hit_have_it() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/19%3Aodd%40thread.v2/messages/2"),
        200,
        odd("2"),
    );
    let m = read_message(&client, "19:odd@thread.v2", "2")
        .await
        .unwrap();
    assert_eq!(m.text, "the whiteboard");

    let mut found = super::super::find::Found {
        hits: vec![super::super::find::Hit {
            id: "2".into(),
            text: "cut short".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    super::super::find::fill_texts(&client, "19:odd@thread.v2", &mut found).await;
    assert_eq!(found.hits[0].text, "the whiteboard");
}

/// 4 and 5: a scheduled message and another device's draft (both from the
/// drafts list, both yours).
#[test]
fn a_scheduled_message_and_a_roamed_draft_keep_it() {
    let me = format!("8:orgid:{ME_OID}");
    let mut scheduled = raw("1794321304556", &me, &format!("<p>{}</p>", rejected()[1].0));
    scheduled["innerThreadId"] = json!("19:c@thread.v2");
    scheduled["draftDetails"] = json!({"sendAt": "1794326400000"});
    let mut draft = raw("1794321304557", &me, &format!("<p>{}</p>", rejected()[0].0));
    draft["draftType"] = json!("RegularDraft");
    draft["innerThreadId"] = json!("19:c@thread.v2");
    scheduled["draftType"] = json!("ScheduledDraft");
    let page = json!({"drafts": [scheduled, draft.clone()]});

    let s = super::super::scheduled::scheduled_from(&page, &me, "OST Test 1");
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].message.text, "Image");

    let r = super::super::drafts::roamed_from(&page);
    assert_eq!(r.len(), 1);
    // (As the desktop takes a roamed draft in: its message's view.)
    let v = message_view(&draft, &me, "OST Test 1").expect("a draft");
    assert!(v.mine);
    assert_eq!(v.text, "the whiteboard");
}
