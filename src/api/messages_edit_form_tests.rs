// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Your message in the edit box, for what the other tests don't put in
//! it: a Loop link Teams unfurled, a sticker, a picture whose id can't be
//! used, a marker with no picture, a custom emoji and a shared contact's
//! icon.

use super::*;

#[test]
fn the_edit_box_keeps_links_stickers_emoji_and_contact_icons() {
    let sticker = "https://teams.public.onecdn.static.microsoft/evergreen-assets/stickers/cat.png";
    let pics = vec![
        r#"a href="https://loop.cloud.microsoft/p/abc" itemtype="http://schema.skype.com/FluidAutoEmbedLink""#
            .to_string(),
        format!(r#"img src="{sticker}" itemtype="http://schema.skype.com/Sticker" alt="Cat""#),
        r#"img src="https://us-api.asm.skype.com/v1/objects/0-x/views/imgo" itemtype="http://schema.skype.com/AMSImage" itemid="bad id!""#
            .to_string(),
    ];
    let marked = format!(
        r#"<p>see <img src="{p}0"> and <img src="{p}1"><img src="{p}2"><img src="{p}9"><img src="{CUSTOM_EMOJI_SRC}doc-1" alt="party"><img src="{CONTACT_CARD_SRC}"></p>"#,
        p = PIC_SRC
    );
    let (html, media) = edit_form(&marked, &pics, &[]);
    // The Loop link goes back as its address.
    assert!(
        html.contains(
            r#"<a href="https://loop.cloud.microsoft/p/abc">https://loop.cloud.microsoft/p/abc</a>"#
        ),
        "{html}"
    );
    // The sticker at Teams' size.
    assert!(
        html.contains(&format!(
            r#"<img src="{sticker}" width="180" height="180">"#
        )),
        "{html}"
    );
    // A picture whose id isn't one: a stand-in (the edit is refused while
    // it's there); a marker with no picture: dropped.
    assert!(
        !html.contains("imgo") && !html.contains("ost-pic:"),
        "{html}"
    );
    // The custom emoji and the contact's icon stay as they are.
    assert!(html.contains(&format!(
        r#"<img src="{CUSTOM_EMOJI_SRC}doc-1" alt="party">"#
    )));
    assert!(html.contains(&format!(r#"<img src="{CONTACT_CARD_SRC}">"#)));
    let kinds: Vec<(&str, &str, &str)> = media
        .iter()
        .map(|m| (m.kind.as_str(), m.id.as_str(), m.title.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [("sticker", "", "Cat"), ("custom", "party;doc-1", "party")]
    );
}

#[test]
fn mentions_in_the_edit_box_keep_their_kind() {
    let span = |t: &str| format!(r#"<span class="mention" itemtype="x">{t}</span>"#);
    let mentions = |list: &[(&str, &str)]| {
        list.iter()
            .map(|(m, k)| (m.to_string(), k.to_string()))
            .collect::<Vec<_>>()
    };
    // A person whose name carries markup: one link, still a pick.
    let html = format!("<p>{}</p>", span("<b>Ann</b> Lee"));
    assert_eq!(
        mentions_as_tokens(&html, &mentions(&[("8:orgid:a", "person")])),
        r#"<p><a href="mention:8:orgid:a#e0"><b>Ann</b> Lee</a></p>"#
    );
    // Everyone and a shared contact: one link each, by their own scheme.
    let html = format!("<p>{} {}</p>", span("Everyone"), span("Bob Smith"));
    assert_eq!(
        mentions_as_tokens(
            &html,
            &mentions(&[
                ("19:x@thread.v2", "everyone"),
                ("8:orgid:b", "share-contact")
            ])
        ),
        r#"<p><a href="mention-everyone:19:x@thread.v2">Everyone</a> <a href="mention-contact:8:orgid:b">Bob Smith</a></p>"#
    );
    // A mention with no entry left: just its text.
    let html = format!("<p>{}</p>", span("Cy"));
    assert_eq!(mentions_as_tokens(&html, &[]), "<p>Cy</p>");
}

#[test]
fn a_quotes_preview_reads_lists_as_teams_does() {
    assert_eq!(
        quote_preview(
            "<p>Plan:</p><ol><li>one</li><li>two</li></ol><ul><li>milk</li></ul><li>loose</li>after"
        ),
        "Plan: 1. one 2. two \u{2022} milk loose after"
    );
}

#[test]
fn a_legacy_transcript_shows_only_in_a_one_to_one_chat() {
    let transcript = |conv: &str| {
        serde_json::json!({"id": "1", "messagetype": "RichText/Media_CallTranscript",
            "conversationid": conv, "content": "<URIObject/>",
            "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:a",
            "originalarrivaltime": "2026-12-01T10:00:00.000Z"})
    };
    let v = message_view(&transcript("19:a_b@unq.gbl.spaces"), "8:orgid:me", "Me").unwrap();
    assert_eq!(v.kind, "event");
    assert_eq!(
        v.event.as_ref().map(|e| e.kind.as_str()),
        Some("Transcript")
    );
    assert!(message_view(&transcript("19:group@thread.v2"), "8:orgid:me", "Me").is_none());
}

#[test]
fn a_lone_angle_bracket_is_text_and_nothing_repeats() {
    // A `<` that opens no tag stays text; one cut off at the end drops.
    // Either way what came before it shows once.
    assert_eq!(quote_preview("a < b"), "a < b");
    assert_eq!(quote_preview("text <b unterminated"), "text");
    // The compose box's HTML going out keeps it once too.
    let (html, _) = teams_html_with_media("<p>a</p>b <c", &[]);
    assert_eq!(html.matches("b ").count(), 1, "{html}");
}

/// A recorded clip as Teams sends it ("OST TEST 263 edit tools", ost-test1's
/// own chat, 2026-11-24).
const CLIP: &str = "<video src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d10-abc/views/video\" cardId=\"3fa8\" itemscope itemtype=\"http://schema.skype.com/AMSVideo\" data-duration=\"PT3S\" width=\"1280\" height=\"720\">Video-Clip</video>";

/// Your own message with `content`, which has [`CLIP`] in it.
fn with_clip(content: &str) -> serde_json::Value {
    serde_json::json!({"id": "1795469892557", "messagetype": "RichText/Html", "content": content,
        "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1", "amsreferences": ["0-wus-d10-abc"],
        "properties": {"importance": "", "files": "[]"}})
}

/// A recorded clip is never a picture the edit box can't take: the box has
/// no stand-in for it, alone, with text, or next to a picture that does get
/// one (TASK-1362).
#[test]
fn a_clip_is_never_a_kept_picture() {
    let other = r#"<img src="../hostedContents/1/$value" alt="chart">"#;
    for (content, stand_ins) in [
        (format!("<p>&nbsp;</p>{CLIP}<p>&nbsp;</p>"), 0),
        (
            format!("<p>&nbsp;</p>{CLIP}<p>OST TEST 263 edit tools</p>"),
            0,
        ),
        (format!("<p>&nbsp;</p>{CLIP}<p>a {other} b</p>"), 1),
    ] {
        let v = view_of(&with_clip(&content), "8:orgid:me", "OST Test 1").expect("shows");
        let why = format!("{content}: {} | {:?}", v.edit_html, v.edit_media);
        assert_eq!(v.videos.len(), 1, "{why}");
        assert_eq!(
            v.edit_html.matches(KEPT_PIC_SRC).count(),
            stand_ins,
            "{why}"
        );
        assert_eq!(
            lost_pictures(&v.edit_html, &v.edit_media),
            stand_ins,
            "{why}"
        );
        assert!(!v.edit_html.contains("video"), "{why}");
    }
}

/// Text and a clip, the text edited and saved: nothing refuses the edit,
/// and the clip is still in the message, where it was (TASK-1362).
#[test]
fn an_edited_text_keeps_the_clip_above_it() {
    let m = with_clip(&format!(
        "<p>&nbsp;</p>{CLIP}<p>OST TEST 263 edit tools</p>"
    ));
    let v = view_of(&m, "8:orgid:me", "OST Test 1").expect("shows");
    let edited = v.edit_html.replace("edit tools", "edited text");
    assert!(edited.contains("OST TEST 263 edited text"), "{edited}");
    assert_eq!(lost_pictures(&edited, &v.edit_media), 0, "{edited}");
    let (html, _) = teams_html_with_media(&edited, &v.edit_media);
    let mut b = edit_body(&m, &html, None, 1);
    apply_edit_extras(&mut b, &m, &EditExtras::default());
    let saved = b["content"].as_str().unwrap();
    assert_eq!(saved.matches(CLIP).count(), 1, "{saved}");
    assert!(
        saved.find(CLIP) < saved.find("OST TEST 263 edited text"),
        "{saved}"
    );
    assert!(!saved.contains("<img"), "{saved}");
    assert_eq!(b["amsreferences"], serde_json::json!(["0-wus-d10-abc"]));
}
