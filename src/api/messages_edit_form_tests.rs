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
    // A picture whose id isn't one stays as it came (TASK-1398): a stand-in
    // in the box, nothing loaded, its tag sent back unchanged. A marker
    // with no picture has no tag: its edit can't be saved (lost_pictures).
    assert!(
        !html.contains("imgo") && !html.contains("ost-pic:"),
        "{html}"
    );
    assert!(
        html.contains(&format!(r#"<img src="{KEPT_PIC_SRC}2""#))
            && html.contains(&format!(r#"<img src="{KEPT_PIC_SRC}9""#)),
        "{html}"
    );
    let (sent, _) = teams_html_with_media(&html, &media);
    assert!(sent.contains(&format!("<{}>", pics[2])), "{sent}");
    assert_eq!(lost_pictures(&html, &media), 1);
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
        [
            ("sticker", "", "Cat"),
            ("kept", "", ""),
            ("kept", "", ""),
            ("custom", "party;doc-1", "party")
        ]
    );
}

/// Your own message's pictures the edit box can't take as its own: an AMS
/// picture without an id or with other characters in it, and a picture in
/// a form OST shows only as its alt text (as Graph posts one,
/// `../hostedContents/1/$value`). Saved untouched or with a word more,
/// each goes back exactly as it came; the message shows as before; the
/// box loads nothing for it; and only an edit of that message takes it.
#[test]
fn an_edit_never_takes_a_picture_out_unsaid() {
    let m = |c: &str| serde_json::json!({"id": "1797900000040", "messagetype": "RichText/Html", "content": c, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me"});
    let rows = [
        r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image">"#,
        r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image" itemid="id&amp;1">"#,
        r#"<img src="../hostedContents/1/$value" alt="chart" style="width:300px">"#,
        r#"<img src="https://example.invalid/p.png" alt="from another app">"#,
    ];
    // (Its stand-in's size: the picture's, fitted into 240 x 180; one
    // without a size a frame of 120 x 90, never a dot.)
    let sizes = [
        r#"width="240" height="135""#,
        r#"width="240" height="135""#,
        r#"width="120" height="90""#,
        r#"width="120" height="90""#,
    ];
    for (tag, size) in rows.into_iter().zip(sizes) {
        let content = format!("<p>before {tag} after</p>");
        let v = view_of(&m(&content), "8:orgid:me", "Me").expect("shows");
        // Shown as before: no stand-in, no marker.
        assert!(
            !v.html.contains("ost-") && !v.html.contains("<!--"),
            "{tag}: {}",
            v.html
        );
        // The box loads nothing for it: its only picture is the stand-in.
        assert!(v.edit_html.contains(KEPT_PIC_SRC), "{tag}: {}", v.edit_html);
        assert!(v.edit_html.contains(size), "{tag}: {}", v.edit_html);
        for src in v.edit_html.split("src=\"").skip(1) {
            assert!(src.starts_with("ost-"), "{tag}: {}", v.edit_html);
        }
        assert_eq!(v.edit_media.len(), 1, "{tag}");
        assert_eq!(
            (v.edit_media[0].kind.as_str(), v.edit_media[0].id.as_str()),
            ("kept", "1797900000040")
        );
        // Untouched, and with a word more: the tag goes back as it came.
        for edited in [
            v.edit_html.clone(),
            v.edit_html.replace("after", "after more"),
        ] {
            assert_eq!(lost_pictures(&edited, &v.edit_media), 0, "{tag}");
            let (sent, _) = teams_html_with_media(&edited, &v.edit_media);
            assert!(sent.contains(&v.edit_media[0].url), "{tag}: {sent}");
            assert!(v.edit_media[0].url.contains("src="), "{tag}");
            assert!(!sent.contains(KEPT_PIC_SRC), "{tag}: {sent}");
        }
    }
}

/// A kept picture's tag goes back only when it is one `<img>` as the
/// sanitiser's tokenizer reads it: anything else isn't sent (its edit is
/// refused instead of carrying other HTML).
#[test]
fn a_kept_picture_is_one_img_and_nothing_else() {
    let kept = |url: &str| ComposeMedia {
        src: format!("{KEPT_PIC_SRC}0"),
        kind: "kept".into(),
        url: url.into(),
        ..Default::default()
    };
    let html = format!(r#"<p><img src="{KEPT_PIC_SRC}0"></p>"#);
    // (A tag with a parse error a browser still reads as one picture: a
    // reference without its ";", a repeated attribute.)
    for ok in [
        r#"<img src="https://a/p.png" alt="a > b">"#,
        r#"<img src="../hostedContents/1/$value" />"#,
        r#"<img src="https://a/p.png" alt="AT&amp T">"#,
        r#"<img src="https://a/p.png?a=1&copy=3" alt="x">"#,
        r#"<img src="https://a/p.png" alt="x" alt="y">"#,
    ] {
        assert_eq!(lost_pictures(&html, &[kept(ok)]), 0, "{ok}");
        assert_eq!(compose_media_html(&kept(ok)), ok, "{ok}");
    }
    for bad in [
        "",
        r#"<img src="x" onerror="alert(1)">"#,
        r#"<img src="x" onerror="a" onerror="b">"#,
        r#"<img src="x" alt="y" ONERROR="a">"#,
        r#"<img src="javascript:alert(1)">"#,
        r#"<img src="a"><img src="b">"#,
        r#"<img src="a">text"#,
        r#"<script>x</script>"#,
        r#"<img src="a"><!-- c -->"#,
        r#"<a href="x">"#,
    ] {
        assert_eq!(lost_pictures(&html, &[kept(bad)]), 1, "{bad}");
        assert_eq!(compose_media_html(&kept(bad)), "", "{bad}");
    }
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
/// one (TASK-1362). That picture goes back as it came, and the clip stays.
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
        let m = with_clip(&content);
        let v = view_of(&m, "8:orgid:me", "OST Test 1").expect("shows");
        let why = format!("{content}: {} | {:?}", v.edit_html, v.edit_media);
        assert_eq!(v.videos.len(), 1, "{why}");
        assert_eq!(
            v.edit_html.matches(KEPT_PIC_SRC).count(),
            stand_ins,
            "{why}"
        );
        assert_eq!(
            v.edit_media.iter().filter(|e| e.kind == "kept").count(),
            stand_ins,
            "{why}"
        );
        assert!(!v.edit_html.contains("video"), "{why}");
        assert_eq!(lost_pictures(&v.edit_html, &v.edit_media), 0, "{why}");
        let (html, _) = teams_html_with_media(&v.edit_html, &v.edit_media);
        let mut b = edit_body(&m, &html, None, 1);
        apply_edit_extras(&mut b, &m, &EditExtras::default());
        let saved = b["content"].as_str().unwrap();
        assert_eq!(saved.matches(CLIP).count(), 1, "{why}: {saved}");
        assert_eq!(saved.matches(other).count(), stand_ins, "{why}: {saved}");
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

/// A `>` inside a picture's quoted alt doesn't cut its tag: the picture
/// the box can't take is kept once, whole, and its edit sends the tag as it
/// came, alt included (before the quote-aware reader it was cut at that
/// `>` and its edit refused).
#[test]
fn a_greater_than_in_an_alt_keeps_the_picture_whole_for_its_edit() {
    let tag = r#"<img src="https://example.invalid/p.png" alt="a > b">"#;
    let m = serde_json::json!({"id": "1797900000041", "messagetype": "RichText/Html", "content": format!("<p>see {tag} end</p>"), "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me"});
    let v = view_of(&m, "8:orgid:me", "Me").expect("shows");
    let why = format!("{} | {:?}", v.edit_html, v.edit_media);
    assert_eq!(v.edit_html.matches(KEPT_PIC_SRC).count(), 1, "{why}");
    assert_eq!(v.edit_media.len(), 1, "{why}");
    assert_eq!(v.edit_media[0].kind, "kept", "{why}");
    assert_eq!(lost_pictures(&v.edit_html, &v.edit_media), 0, "{why}");
    let (sent, _) = teams_html_with_media(&v.edit_html, &v.edit_media);
    assert!(sent.contains(tag), "{why}: {sent}");
    assert_eq!(sent.matches("<img").count(), 1, "{why}: {sent}");
}

/// A picture whose tag is still cut short (a quote never closed: the
/// reader ends it at its first `>`, so the kept tag isn't one whole `<img>`):
/// the edit is refused rather than sending it altered; with its stand-in
/// removed, the edit goes.
#[test]
fn a_cut_picture_refuses_its_edit_until_its_stand_in_goes() {
    let m = serde_json::json!({"id": "1797900000041", "messagetype": "RichText/Html", "content": r#"<p>see <img src="https://example.invalid/p.png" alt="a > b> end</p>"#, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me"});
    let v = view_of(&m, "8:orgid:me", "Me").expect("shows");
    assert!(v.edit_html.contains(KEPT_PIC_SRC), "{}", v.edit_html);
    assert_eq!(v.edit_media[0].kind, "kept");
    assert_eq!(
        lost_pictures(&v.edit_html, &v.edit_media),
        1,
        "{:?}",
        v.edit_media
    );
    let at = v.edit_html.find("<img").unwrap();
    let end = at + v.edit_html[at..].find('>').unwrap() + 1;
    let without = format!("{}{}", &v.edit_html[..at], &v.edit_html[end..]);
    assert_eq!(lost_pictures(&without, &v.edit_media), 0, "{without}");
}

/// Every picture an edit form keeps, wherever it stands and however the
/// message came: in the middle of its paragraph, at its end or alone, from a
/// chat's page (bare) or as a scheduled draft (with its properties,
/// composetime and clientmessageid, through scheduled_from). Each is kept,
/// once, and sent back as it came.
#[test]
fn a_kept_picture_stays_wherever_it_stands() {
    let tags = [
        r#"<img src="../hostedContents/1/$value" alt="chart">"#,
        r#"<img src="https://example.invalid/p.png" alt="from another app" width="64" height="48">"#,
        r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image">"#,
        r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image" itemid="id&amp;1">"#,
    ];
    let bare = |c: &str| serde_json::json!({"id": "1794321304556", "messagetype": "RichText/Html", "content": c, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1"});
    // (scheduled.rs' captured drafts stream, "OST TEST 91", with this
    // content.)
    let draft = |c: &str| {
        serde_json::json!({"sequenceId": 2, "conversationid": "48:drafts", "draftType": "ScheduledDraft",
         "innerThreadId": "19:c@thread.v2", "draftDetails": {"sendAt": "1794326400000", "shouldCloneAmsReferences": true},
         "id": "1794321304556", "clientmessageid": "1327593053201991005", "messagetype": "RichText/Html",
         "content": c, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1",
         "composetime": "2026-11-10T14:50:52.3010000Z", "originalarrivaltime": "2026-11-10T14:50:52.3010000Z",
         "properties": {"mentions": "[]", "cards": "[]", "draftId": "1327593053201991005"}})
    };
    for tag in tags {
        for content in [
            format!("<p>before {tag} after</p>"),
            format!("<p>OST TEST 90 scheduled {tag}</p>"),
            format!("<p>{tag}</p>"),
        ] {
            let views = [
                (
                    "bare",
                    view_of(&bare(&content), "8:orgid:me", "OST Test 1")
                        .unwrap_or_else(|| panic!("not shown: {content}")),
                ),
                (
                    "scheduled",
                    crate::api::scheduled::scheduled_from(
                        &serde_json::json!({"drafts": [draft(&content)]}),
                        "8:orgid:me",
                        "OST Test 1",
                    )
                    .remove(0)
                    .message,
                ),
            ];
            for (way, v) in views {
                let why = format!("{way} {content}: {} | {:?}", v.edit_html, v.edit_media);
                assert_eq!(v.edit_html.matches(KEPT_PIC_SRC).count(), 1, "{why}");
                assert_eq!(v.edit_media.len(), 1, "{why}");
                assert_eq!(v.edit_media[0].kind, "kept", "{why}");
                assert_eq!(v.edit_media[0].id, "1794321304556", "{why}");
                assert_eq!(lost_pictures(&v.edit_html, &v.edit_media), 0, "{why}");
                let (sent, _) = teams_html_with_media(&v.edit_html, &v.edit_media);
                assert_eq!(sent.matches("<img").count(), 1, "{why}: {sent}");
                // The tag itself, byte for byte.
                assert!(sent.contains(tag), "{why}: {sent}");
                assert!(!sent.contains(KEPT_PIC_SRC), "{why}: {sent}");
            }
        }
    }
}

/// An edit that keeps a picture as it came and was cut off (OST closed on
/// its way) is known as saved at the next start: its print, made before it
/// went, is the saved message's (TASK-1179). The kept picture is stamped
/// with its message in both.
#[test]
fn an_edit_that_kept_a_picture_reads_as_saved_after_a_restart() {
    const ME: &str = "8:orgid:me";
    let read = |content: &str| {
        let m = serde_json::json!({
            "id": "1797900000050", "messagetype": "RichText/Html",
            "from": format!("https://x/contacts/{ME}"), "content": content, "properties": {},
        });
        view_of(&m, ME, "").unwrap()
    };
    let before = read(r#"<p>old <img src="../hostedContents/1/$value" alt="chart"></p>"#);
    assert_eq!(before.edit_media.len(), 1, "{}", before.edit_html);
    assert_eq!(before.edit_media[0].kind, "kept");
    let boxed = before.edit_html.replace("old", "new");
    let (sent, people) = teams_html_with_media(&boxed, &before.edit_media);
    let made = |sent: &str| {
        let none = EditExtras::default();
        edited_print(&before, sent, None, Some(&people), &none, ME).unwrap()
    };
    assert_eq!(made(&sent), shown_print(&read(&sent)));
    // Without the picture it's another message.
    assert_ne!(made("<p>new </p>"), shown_print(&read(&sent)));
}

/// What the chat service made of two edits (read back from it on
/// 2026-12-31, ids replaced): line breaks of its own between the tags, also
/// inside a list and after a `<br>`. Both were saved, and read so. An edit
/// that left something else is still another message.
#[test]
fn an_edit_reads_as_saved_with_the_services_own_line_breaks() {
    const ME: &str = "8:orgid:me";
    let read = |content: &str| {
        let m = serde_json::json!({
            "id": "1797900000050", "messagetype": "RichText/Html",
            "from": format!("https://x/contacts/{ME}"), "content": content,
            "properties": { "mentions": "[]" },
        });
        view_of(&m, ME, "").unwrap()
    };
    let none = EditExtras::default();

    let before = read("<p>old</p>");
    let list = |two: &str| {
        let editor = format!(
            "<ul><li><p>one</p></li><li><p>{two}</p></li></ul><ol><li><p>three</p></li></ol>"
        );
        let (sent, people) = teams_html_with_media(&editor, &[]);
        edited_print(&before, &sent, None, Some(&people), &none, ME).unwrap()
    };
    let kept = "<ul>\r\n<li>\r\n<p>one</p>\r\n</li><li>\r\n<p>two</p>\r\n</li></ul>\r\n<ol>\r\n<li>\r\n<p>three</p>\r\n</li></ol>";
    assert_eq!(list("two"), shown_print(&read(kept)), "the list");
    assert_ne!(list("2"), shown_print(&read(kept)), "another word in it");
    assert_ne!(list("two"), shown_print(&read(&kept.replace("ol>", "ul>"))));

    // (The same after a code block: its text is in the flow.)
    let code = "<pre class=\"language-rust\"><code>fn main() {\n}</code></pre>";
    let sent = format!("{code}<ul><li><p>one</p></li></ul>");
    let kept = read(&format!(
        "{code}\r\n<ul>\r\n<li>\r\n<p>one</p>\r\n</li></ul>"
    ));
    assert!(kept.flow.iter().any(|p| p.html.contains("\r\n")));
    let print = edited_print(&before, &sent, None, Some(&[]), &none, ME).unwrap();
    assert_eq!(print, shown_print(&kept), "after a code block");

    let quote = "<blockquote itemscope=\"\" itemtype=\"http://schema.skype.com/Reply\" itemid=\"1797900000040\">\r\n<strong itemprop=\"mri\" itemid=\"8:orgid:me\">OST Test 3</strong><span itemprop=\"time\" itemid=\"1797900000040\"></span>\r\n<p itemprop=\"preview\">the quoted words</p>\r\n</blockquote>\r\n";
    let before = read(&format!("{quote}<p>my answer</p>"));
    assert!(before.quote.is_some());
    let plain =
        |text: &str| edited_print(&before, &plain_content(text), None, None, &none, ME).unwrap();
    let kept = read(&format!(
        "{quote}<p>two<br>\r\nlines &amp; &lt;b&gt;not bold&lt;/b&gt;</p>"
    ));
    assert_eq!(plain("two\nlines & <b>not bold</b>"), shown_print(&kept));
    assert_ne!(plain("two lines & <b>not bold</b>"), shown_print(&kept));
    assert_ne!(plain("two\n\nlines & <b>not bold</b>"), shown_print(&kept));
}

/// Only what shows nothing is evened out: a space between words or before
/// a tag inside a line stays, a hard one too, and code is left as it is.
#[test]
fn only_spaces_that_show_nothing_are_evened_out() {
    for (html, even) in [
        ("<p>a  b\r\nc</p>\r\n<p>d</p>", "<p>a b c</p><p>d</p>"),
        (
            "<p>\r\n a <b>b</b> c <br />\r\n d </p>",
            "<p>a <b>b</b> c<br />d</p>",
        ),
        ("<p>a<b>b</b></p>", "<p>a<b>b</b></p>"),
        ("<p> <b> a</b></p>", "<p><b>a</b></p>"),
        ("<p><img src=\"x\"> a</p>", "<p><img src=\"x\"> a</p>"),
        (
            "<p>\u{a0} a\u{a0}\u{a0}b</p>",
            "<p>\u{a0} a\u{a0}\u{a0}b</p>",
        ),
        (
            "<pre><code>a\n  b </code></pre>\r\n<p>c</p>",
            "<pre><code>a\n  b </code></pre><p>c</p>",
        ),
        ("<p title=\"a > b\">c  d", "<p title=\"a > b\">c d"),
        ("a <", "a <"),
    ] {
        assert_eq!(evened(html), even, "{html}");
    }
}

/// Reading a message's tags stays linear whatever is written: `<a=">"`
/// over and over with no unquoted `>` after it (every `>` inside a closed
/// quote, so no tag has a real end) is read about once per reader, not
/// once per tag (coordinator on #978: 24 KB was 48 million steps a
/// reader). Counted in bytes read, not time.
#[test]
fn reading_tags_is_linear_on_unclosed_quotes() {
    let body = r#"<a=">""#.repeat(4000);
    let content = format!("<p>x{body}");
    let m = serde_json::json!({"id": "1794321304556", "messagetype": "RichText/Html", "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1"});
    super::super::TAG_END_STEPS.with(|n| n.set(0));
    let _ = view_of(&m, "8:orgid:me", "OST Test 1");
    let steps = super::super::TAG_END_STEPS.with(std::cell::Cell::get);
    assert!(
        steps < 40 * content.len() as u64,
        "{steps} bytes read for {} bytes",
        content.len()
    );
}

/// A comment is never read as a quoted value: `<!-- a="x -->` ends at its
/// own `>`, and the text after it shows.
#[test]
fn a_comment_with_a_quote_hides_nothing_after_it() {
    let content = r#"<p>a <!-- b="x --> visible text " more</p>"#;
    let m = serde_json::json!({"id": "1794321304556", "messagetype": "RichText/Html", "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1"});
    let v = view_of(&m, "8:orgid:me", "OST Test 1").expect("shows");
    assert!(v.text.contains("visible text"), "{}", v.text);
    assert!(v.text.contains("more"), "{}", v.text);
    assert!(!v.text.contains("--"), "{}", v.text);
}

/// A `>` or a quote inside a picture's quoted attribute doesn't end its
/// tag: a picture the box can't take is kept whole and sent back byte for
/// byte, and a Teams picture with such an alt is still shown as a picture
/// (Codex on #978).
#[test]
fn a_greater_than_in_a_quoted_value_keeps_the_tag_whole() {
    assert_eq!(
        super::super::TagEnds::default().end(r#"<img alt="a > b" src="x">"#),
        Some(24)
    );
    assert_eq!(
        super::super::TagEnds::default().end(r#"<img alt='say "hi" > ok' src="x">"#),
        Some(32)
    );
    assert_eq!(super::super::TagEnds::default().end("<p don't>x"), Some(8));
    assert_eq!(
        super::super::TagEnds::default().end(r#"<img alt="never closed>x"#),
        Some(22)
    );
    for tag in [
        r#"<img src="../hostedContents/1/$value" alt="a > b" width="64" height="48">"#,
        r#"<img src="https://example.invalid/p.png" alt='say "hi" > ok' width="64" height="48">"#,
    ] {
        let content = format!("<p>before {tag} after</p>");
        let m = serde_json::json!({"id": "1794321304556", "messagetype": "RichText/Html", "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1"});
        let v = view_of(&m, "8:orgid:me", "OST Test 1").expect("shows");
        let why = format!(
            "{content}: {} | {:?} | {}",
            v.edit_html, v.edit_media, v.html
        );
        assert!(
            v.text.contains("before") && v.text.contains("after"),
            "{why}"
        );
        assert!(!v.text.contains("width="), "{why}");
        assert_eq!(v.edit_media.len(), 1, "{why}");
        assert_eq!(v.edit_media[0].kind, "kept", "{why}");
        assert_eq!(lost_pictures(&v.edit_html, &v.edit_media), 0, "{why}");
        let (sent, _) = teams_html_with_media(&v.edit_html, &v.edit_media);
        assert!(sent.contains(tag), "{why}: {sent}");
        assert_eq!(sent.matches("<img").count(), 1, "{why}: {sent}");
    }
    // A Teams picture whose alt has a `>` before its id: shown and edited
    // as the Teams picture it is.
    let ams = r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" alt="a > b" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" itemid="0-wus-d1-abc">"#;
    let m = serde_json::json!({"id": "1794321304556", "messagetype": "RichText/Html", "content": format!("<p>x {ams} y</p>"), "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1"});
    let v = view_of(&m, "8:orgid:me", "OST Test 1").expect("shows");
    assert_eq!(v.images.len(), 1, "{}", v.html);
    assert_eq!(v.images[0].id, "0-wus-d1-abc");
    assert!(!v.text.contains("itemid"), "{}", v.text);
    assert_eq!(v.edit_media.len(), 1, "{:?}", v.edit_media);
    assert_eq!(v.edit_media[0].kind, "image");
}
