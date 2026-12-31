// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! No edit that saves today is refused, and none takes anything out
//! (TASK-1398): every form the edit box gets a message in, from the
//! message tests' own fixtures, through the box's own export (the HTML
//! Done sends), saved untouched and with one word more. Each must pass the
//! picture check Done asks (lost_pictures) and send every picture its
//! edit form had. Called from rich_text's one Qt test (one thread).

use teams_cli::api::messages::{self, CONTACT_CARD_SRC, ComposeMedia, IMAGE_SRC, MessageView};

/// `html` as the edit box holds it, exported as Done sends it, with
/// `word` typed at its end when it isn't empty.
fn exported(html: &str, word: &str) -> String {
    let steps = match word {
        "" => String::new(),
        w => format!("end;type: {w}"),
    };
    super::tests::edit_steps(html, &steps).0
}

/// The edit form as ComposeBox.setMessage puts it in the box: a mention in
/// Teams' colour, and Theme.messageHtml's contact-card icon (OST's own
/// file) and headings.
fn as_the_box_holds_it(v: &MessageView) -> String {
    v.edit_html
        .replace(
            "<a href=\"mention",
            "<a style=\"color:#5B5FC7; text-decoration:none\" href=\"mention",
        )
        .replace(
            &format!("src=\"{CONTACT_CARD_SRC}\""),
            "style=\"vertical-align: middle\" src=\"qrc:/qt/qml/com/ost/desktop/assets/icons/contact-card-inline-light.svg\"",
        )
}

fn mine(content: &str, props: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"id": "1797900000060", "messagetype": "RichText/Html", "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me", "properties": props})
}

/// The pictures an edit sends of `html` (Teams' `<img>`s, in order).
fn sent_pictures(html: &str, media: &[ComposeMedia]) -> usize {
    messages::teams_html_with_media(html, media)
        .0
        .matches("<img")
        .count()
}

pub(super) fn every_edit_form_saves_as_it_came() {
    // (From messages.rs' text_after_a_picture_stays_after_it_and_edits_keep_pictures.)
    let c = r#"<p>Look <span title="Surprised" type="(surprised)" class="animated-emoticon-20-surprised" itemscope=""><img itemscope="" itemtype="http://schema.skype.com/Emoji" itemid="surprised" src="https://statics.teams.cdn.office.net/x/20_f.png" title="Surprised" alt="😮" style="width:20px; height:20px"></span></p><p>&nbsp;</p>
    <img src="https://media1.giphy.com/media/abc/giphy.gif" width="444" height="250" alt="Cat Dance (GIF Image)" style="height:auto; margin-top:4px; max-width:100%">
    <p>&nbsp;</p><p>after it</p>"#;
    let with_mention = r#"<p>Hi <span itemtype="http://schema.skype.com/Mention" itemscope="" itemid="0">Randy</span>&nbsp;<span itemtype="http://schema.skype.com/Mention" itemscope="" itemid="1">Northrup</span>&nbsp;and <readonly class="skipProofing" itemtype="http://schema.skype.com/Mention" spellcheck="false"><span itemtype="http://schema.skype.com/Mention" itemscope itemid="2">OST test channel</span></readonly></p>"#;
    let mentions = serde_json::json!([
        {"@type": "http://schema.skype.com/Mention", "itemid": 0, "mri": "8:orgid:r", "mentionType": "person", "displayName": "Randy"},
        {"@type": "http://schema.skype.com/Mention", "itemid": 1, "mri": "8:orgid:r", "mentionType": "person", "displayName": "Northrup"},
        {"@type": "http://schema.skype.com/Mention", "itemid": 2, "mri": "19:c@thread.tacv2", "mentionType": "channel", "displayName": "OST test channel"}
    ]).to_string();
    let with_mention_props = serde_json::json!({"mentions": mentions});
    let ams = r#"<p>&nbsp;</p><img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="240" height="180" itemscope="image/png" itemtype="http://schema.skype.com/AMSImage" alt="Sticker image, hi" id="x_0-wus-d1-abc" itemid="0-wus-d1-abc"><p>&nbsp;</p>"#;
    let mixed = r#"<p>&nbsp;</p><img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="240" height="180" itemtype="http://schema.skype.com/AMSImage" alt="Sticker image, hi" itemid="0-wus-d1-abc"><p>&nbsp;</p><p>wow</p><p>&nbsp;</p><img src="https://media1.giphy.com/media/abc/giphy.gif" width="444" height="250" alt="Cat (GIF Image)"><p>&nbsp;</p>"#;
    // (From gifs_and_stickers_are_media.)
    let gif = r#"<p>&nbsp;</p>
    <img src="https://media3.giphy.com/media/v1.Y2lk/YRPBhd3vscg5Fxx1DQ/giphy.gif" width="444" height="250" alt="Pedro Pascal Laughing GIF by Crafture (GIF Image)" style="height:auto; margin-top:4px; max-width:100%">
    <p>&nbsp;</p>"#;
    let sticker = r#"<p>&nbsp;</p>
    <img src="https://teams.public.onecdn.static.microsoft/evergreen-assets/stickerassets/clippy-250x250/en-us/Clippy_HelloThere.gif?v=5" height="180" alt="Clippy says &quot;Hello there&quot;" width="180" itemtype="http://schema.skype.com/Sticker">
    <p>&nbsp;</p>"#;
    let ce = r#"<p>hi <span contenteditable="false"><img alt="ost-test" itemid="ost-test;0-wus-d1-ab" itemtype="http://schema.skype.com/CustomEmoji" src="https://gw/v1/objects/0-wus-d1-ab/views/imgt2_anim" style="width:20px;height:20px;"></span></p>"#;
    // (From messages_compose_media_tests: a GIF whose address has "&".)
    let gif_amp = r#"<p><b>OST DIAG</b> bold <img src="https://media.giphy.com/media/abc/200.gif?cid=1&amp;rid=200.gif&amp;ct=g" width="200" height="100"></p>"#;
    // (From shared_contacts_read_and_send_as_teams_does: "OST TEST 64".)
    let png = include_str!("../../src/api/share_contact_idcard.b64").trim();
    let wire = format!(
        "<p><span title=\"ID card\" type=\"(idcard)\" class=\"animated-emoticon-20-idcard\" itemscope=\"Share_Contact_Card\"><img itemscope=\"\" itemtype=\"http://schema.skype.com/Emoji\" itemid=\"idcard\" src=\"data:image/png;base64,{png}\" title=\"ID card\" alt=\"\u{1FAAA}\" style=\"width:20px; height:20px\"></span><span itemtype=\"http://schema.skype.com/Mention\" itemscope=\"Share_Contact_Card\" itemid=\"0\">Randy Northrup</span>&nbsp; OST TEST 64 shared contact</p>"
    );
    let randy = "8:orgid:5050c9d6-b8a7-41f2-830a-0c51777b7dc3";
    let mentions = serde_json::json!([{"@type": "http://schema.skype.com/Mention", "itemid": 0, "mri": randy, "mentionType": "share-contact", "displayName": "Randy Northrup"}]).to_string();
    let contact_props = serde_json::json!({"mentions": mentions});
    // (From teams_formatting_reads_as_teams_shows_it: Teams' code block,
    // "OST TEST 68".)
    let code = "<p>OST TEST 68 code block:</p>\r\n<p></p>\r\n<p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"x_codeBlockEditor-1b8c\">\r\n&nbsp;</p>\r\n<pre class=\"language-plaintext\" itemid=\"codeBlockEditor-1b8c\"><code>let x = 1;\nlet y = x &lt; 2;</code></pre>";
    // (A reply as Teams desktop writes it, quote and all: the quote tests'
    // fixture.)
    let quote = "<p>\n<blockquote itemscope itemtype=\"http://schema.skype.com/Reply\" itemid=\"1795382862995\"><strong itemprop=\"mri\" itemid=\"8:orgid:4287e791-1b98-4963-8b94-281c50472683\">OST Test 1</strong><span itemprop=\"time\" itemid=\"1795382862995\"></span><p itemprop=\"preview\">OST TEST channel Agent OST TEST 206: create a weekly status report for this channel</p></blockquote>\n\n\n<p>Hi <span itemscope itemtype=\"http://schema.skype.com/Mention\" itemid=\"0\">OST Test 1</span>, here's this week's status report — since the channel launched today, it's a quiet note:</p>\n\n\n<p><span title=\"Page\" type=\"(1f4c4_pagefacingup)\" class=\"animated-emoticon-20-1f4c4_pagefacingup\" itemscope><img itemscope itemtype=\"http://schema.skype.com/Emoji\" itemid=\"1f4c4_pagefacingup\" src=\"https://statics.teams.cdn.office.net/evergreen-assets/personal-expressions/v2/assets/emoticons/1f4c4_pagefacingup/default/20_f.png\" title=\"Page\" alt=\"📄\" style=\"width:20px;height:20px\" /></span> <a href=\"https://scnetsolutions.sharepoint.com/:fl:/r/sites/OSTTEST206agentI/Shared%20Documents/OST%20TEST%20channel/Generated%20Docs/Weekly%20Status%20Report%20%E2%80%94%20Week%20of%20Nov%2017%E2%80%9322,%202026.loop?d=w84f81467346c4a1e868204716bccb9e1&amp;csf=1&amp;web=1&amp;nav=cz0lMkZzaXRlcyUyRk9TVFRFU1QyMDZhZ2VudEkmZD1iIWtVbnUwSkVJMmtHV0FKclFzWjZxRkx4ZnpqTUp0ZUpDaHRGZERXaGtIRE9EWFZhdnZCWXNSTE82THU5MlhadkUmZj0wMVI0RUFLQ1RIQ1Q0SUkzQlVEWkZJTkFRRU9GVjRaT1BCJmM9JTJGJmZsdWlkPTEmcD0lNDBmbHVpZHglMkZsb29wLXBhZ2UtY29udGFpbmVy\" itemtype=\"http://schema.skype.com/FluidAutoEmbedLink\" title=\"https://scnetsolutions.sharepoint.com/:fl:/r/sites/osttest206agenti/shared%20documents/ost%20test%20channel/generated%20docs/weekly%20status%20report%20%e2%80%94%20week%20of%20nov%2017%e2%80%9322,%202026.loop?d=w84f81467346c4a1e868204716bccb9e1&amp;csf=1&amp;web=1&amp;nav=cz0lmkzzaxrlcyuyrk9tvfrfu1qymdzhz2vudekmzd1iiwtvbnuwskvjmmthv0fkclfzwjzxrkx4znpqtup0zupdahrgzerxagtire9ewfzhdnzcwxnste82thu5mlhadkumzj0wmvi0ruflq1riq1q0sukzqlvewkzjtkfrru9gvjrat1bcjmm9jtjgjmzsdwlkptemcd0lndbmbhvpzhglmkzsb29wlxbhz2uty29udgfpbmvy\">Weekly Status Report — Week of Nov 17–22, 2026</a></p>\n\n\n<p>To set up a recurring weekly routine, what day and time would you like the report posted? (e.g., \"every Monday at 9 AM\")</p>\n\n</p>";
    // (From post_edit_as_teams_post_composer: a post with its subject.)
    let post = "<p>Plain post for the edit test.</p>";
    // (From edit_keeps_or_drops_clips_and_loops_as_teams: "OST TEST 263
    // edit tools"; the clip is editClip's, never the box's.)
    let video = "<video src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d10-abc/views/video\" cardId=\"3fa8\" itemscope itemtype=\"http://schema.skype.com/AMSVideo\" data-duration=\"PT3S\" width=\"1280\" height=\"720\">Video-Clip</video>";
    let none = serde_json::json!({});
    let rows: Vec<(&str, serde_json::Value)> = vec![
        ("emoticon, GIF and text", mine(c, none.clone())),
        ("mentions", mine(with_mention, with_mention_props)),
        ("picture", mine(ams, none.clone())),
        ("several pictures", mine(mixed, none.clone())),
        ("GIF", mine(gif, none.clone())),
        ("GIF with & in its address", mine(gif_amp, none.clone())),
        ("sticker", mine(sticker, none.clone())),
        ("custom emoji", mine(ce, none.clone())),
        ("contact card", mine(&wire, contact_props)),
        ("Teams' code block", mine(code, none.clone())),
        ("Teams' reply with its quote", mine(quote, none.clone())),
        (
            "post with a subject",
            mine(
                post,
                serde_json::json!({"subject": "OST TEST 265 plain post"}),
            ),
        ),
        (
            "picture without an id",
            mine(
                r#"<p>a <img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image"> b</p>"#,
                none.clone(),
            ),
        ),
        (
            "picture as Graph posts one",
            mine(
                r#"<p>a <img src="../hostedContents/1/$value" alt="chart"> b</p>"#,
                none.clone(),
            ),
        ),
        (
            "clip",
            mine(&format!("<p>&nbsp;</p>{video}<p>&nbsp;</p>"), none.clone()),
        ),
        (
            "clip and text",
            mine(
                &format!("<p>&nbsp;</p>{video}<p>OST TEST 263 edit tools</p>"),
                none.clone(),
            ),
        ),
        (
            "clip and a picture the box can't take",
            mine(
                &format!(
                    r#"<p>&nbsp;</p>{video}<p>a <img src="../hostedContents/1/$value" alt="chart"> b</p>"#
                ),
                none.clone(),
            ),
        ),
        (
            "alt with > and a quote",
            mine(
                r#"<p>a <img src="https://example.invalid/p.png" alt='say "hi" > ok' width="64" height="48"> b <img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" alt="a > b" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" itemid="0-wus-d1-abc"> c</p>"#,
                none,
            ),
        ),
    ];
    for (name, m) in rows {
        let mut v = messages::message_view(&m, "8:orgid:me", "Me").expect(name);
        // (A clip alone leaves the box empty: the clip is editClip's.)
        assert!(
            !v.edit_html.is_empty() || !v.videos.is_empty(),
            "{name}: no edit form"
        );
        assert!(
            !v.edit_media.iter().any(|e| e.url.contains("<video")),
            "{name}: a clip in the box: {:?}",
            v.edit_media
        );
        for cached in [false, true] {
            if cached {
                // (Its AMS pictures as the client shows them: a cached
                // file's address, here one that is gone.)
                for e in v
                    .edit_media
                    .iter_mut()
                    .filter(|e| e.src.starts_with(IMAGE_SRC))
                {
                    let file = format!("file:///nonexistent/{}.png", &e.src[IMAGE_SRC.len()..]);
                    v.edit_html = v.edit_html.replace(&e.src, &file);
                    e.src = file;
                }
            }
            let held = as_the_box_holds_it(&v);
            let want = sent_pictures(&held, &v.edit_media);
            assert!(
                want >= v.edit_html.matches("<img").count().min(1),
                "{name}: {held}"
            );
            for word in ["", "more"] {
                let out = exported(&held, word);
                assert_eq!(
                    messages::lost_pictures(&out, &v.edit_media),
                    0,
                    "{name} ({word:?}): refused\n{held}\n{out}"
                );
                assert_eq!(
                    sent_pictures(&out, &v.edit_media),
                    want,
                    "{name} ({word:?}): a picture went missing\n{out}"
                );
                if !word.is_empty() {
                    assert!(out.contains(word), "{name}: {out}");
                }
            }
        }
    }
}
