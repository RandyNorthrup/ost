// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An edit never saves your message without a picture it had: a picture
//! the edit box can't take (an AMS picture without its id, or one that
//! isn't a Teams picture, such as one posted through Graph) stands in the
//! box as a frame, and Done sends it back as it came (TASK-1398). Deleting
//! the frame is your choice; the message itself shows as before.

use super::*;

/// No AMS id, an AMS id the box can't take, and a picture as Graph posts
/// one. (The chat shows neither AMS picture: an edit must not drop it
/// either.)
const CANT_TAKE: [&str; 3] = [
    r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image">"#,
    r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="320" height="180" itemtype="http://schema.skype.com/AMSImage" alt="image" itemid="id&amp;1">"#,
    r#"<img src="../hostedContents/1/$value" alt="chart">"#,
];

fn sent(content: &str) -> serde_json::Value {
    serde_json::json!({"id": "1797900000070", "messagetype": "RichText/Html", "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me"})
}

/// The same content as a scheduled message (scheduled.rs' captured drafts
/// stream, "OST TEST 91", with this content).
fn scheduled(content: &str) -> MessageView {
    let page = serde_json::json!({"drafts": [
        {"sequenceId": 2, "conversationid": "48:drafts", "draftType": "ScheduledDraft",
         "innerThreadId": "19:c@thread.v2", "draftDetails": {"sendAt": "1794326400000", "shouldCloneAmsReferences": true},
         "id": "1794321304556", "clientmessageid": "1327593053201991005", "messagetype": "RichText/Html",
         "content": content, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1",
         "composetime": "2026-11-10T14:50:52.3010000Z", "originalarrivaltime": "2026-11-10T14:50:52.3010000Z",
         "properties": {"mentions": "[]", "cards": "[]", "draftId": "1327593053201991005"}}
    ]});
    crate::api::scheduled::scheduled_from(&page, "8:orgid:me", "OST Test 1")
        .remove(0)
        .message
}

/// Both ways a message is edited: sent, and scheduled.
fn views(content: &str) -> [(&'static str, MessageView); 2] {
    [
        (
            "sent",
            view_of(&sent(content), "8:orgid:me", "Me").expect("shows"),
        ),
        ("scheduled", scheduled(content)),
    ]
}

#[test]
fn an_edit_sends_back_a_picture_it_cant_take() {
    for tag in CANT_TAKE {
        for content in [
            format!("<p>before {tag} after</p>"),
            format!("<p>OST TEST 90 scheduled {tag}</p>"),
        ] {
            for (way, v) in views(&content) {
                // Untouched: saved with the picture's own tag.
                assert!(
                    v.edit_html.contains(KEPT_PIC_SRC),
                    "{way} {tag}: {}",
                    v.edit_html
                );
                assert_eq!(
                    lost_pictures(&v.edit_html, &v.edit_media),
                    0,
                    "{way} {tag}: {}",
                    v.edit_html
                );
                let saved = teams_html_with_media(&v.edit_html, &v.edit_media).0;
                assert_eq!(saved.matches(tag).count(), 1, "{way}: {saved}");
                assert_eq!(saved.matches("<img").count(), 1, "{way}: {saved}");
                // A frame big enough to see.
                assert!(
                    v.edit_html.contains(r#"width="120" height="90""#)
                        || v.edit_html.contains(r#"width="240" height="135""#),
                    "{way} {tag}: {}",
                    v.edit_html
                );
                // With the frame deleted, it goes (the user's choice).
                let without: String = {
                    let i = v.edit_html.find("<img src=\"ost-kept:").unwrap();
                    let e = v.edit_html[i..].find('>').unwrap() + i + 1;
                    format!("{}{}", &v.edit_html[..i], &v.edit_html[e..])
                };
                assert_eq!(
                    lost_pictures(&without, &v.edit_media),
                    0,
                    "{way} {tag}: {without}"
                );
                let saved = teams_html_with_media(&without, &v.edit_media).0;
                assert!(!saved.contains("<img"), "{way}: {saved}");
                // The message shows as before: no frame, no mark.
                assert!(
                    !v.html.contains("ost-") && !v.html.contains("<!--"),
                    "{way} {tag}: {}",
                    v.html
                );
                assert!(!v.text.contains("ost-"), "{way} {tag}: {}", v.text);
            }
        }
    }
    // The message itself still shows the picture's alt text.
    let content = format!("<p>before {} after</p>", CANT_TAKE[2]);
    let v = view_of(&sent(&content), "8:orgid:me", "Me").unwrap();
    assert!(v.html.contains("chart"), "{}", v.html);
}

#[test]
fn pictures_an_edit_takes_still_go_untouched() {
    // (The message tests' own fixtures.)
    let ams = r#"<p>&nbsp;</p><img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="240" height="180" itemscope="image/png" itemtype="http://schema.skype.com/AMSImage" alt="Sticker image, hi" id="x_0-wus-d1-abc" itemid="0-wus-d1-abc"><p>&nbsp;</p>"#;
    let gif = r#"<p>&nbsp;</p>
    <img src="https://media3.giphy.com/media/v1.Y2lk/YRPBhd3vscg5Fxx1DQ/giphy.gif" width="444" height="250" alt="Pedro Pascal Laughing GIF by Crafture (GIF Image)" style="height:auto; margin-top:4px; max-width:100%">
    <p>&nbsp;</p>"#;
    let gif_amp = r#"<p><b>OST DIAG</b> bold <img src="https://media.giphy.com/media/abc/200.gif?cid=1&amp;rid=200.gif&amp;ct=g" width="200" height="100"></p>"#;
    let sticker = r#"<p>&nbsp;</p>
    <img src="https://teams.public.onecdn.static.microsoft/evergreen-assets/stickerassets/clippy-250x250/en-us/Clippy_HelloThere.gif?v=5" height="180" alt="Clippy says &quot;Hello there&quot;" width="180" itemtype="http://schema.skype.com/Sticker">
    <p>&nbsp;</p>"#;
    let ce = r#"<p>hi <span contenteditable="false"><img alt="ost-test" itemid="ost-test;0-wus-d1-ab" itemtype="http://schema.skype.com/CustomEmoji" src="https://gw/v1/objects/0-wus-d1-ab/views/imgt2_anim" style="width:20px;height:20px;"></span></p>"#;
    let png = SHARE_CONTACT_IDCARD_PNG.trim();
    let wire = format!(
        "<p><span title=\"ID card\" type=\"(idcard)\" class=\"animated-emoticon-20-idcard\" itemscope=\"Share_Contact_Card\"><img itemscope=\"\" itemtype=\"http://schema.skype.com/Emoji\" itemid=\"idcard\" src=\"data:image/png;base64,{png}\" title=\"ID card\" alt=\"\u{1FAAA}\" style=\"width:20px; height:20px\"></span><span itemtype=\"http://schema.skype.com/Mention\" itemscope=\"Share_Contact_Card\" itemid=\"0\">Randy Northrup</span>&nbsp; OST TEST 64 shared contact</p>"
    );
    let randy = "8:orgid:5050c9d6-b8a7-41f2-830a-0c51777b7dc3";
    let mentions = serde_json::json!([{"@type": "http://schema.skype.com/Mention", "itemid": 0, "mri": randy, "mentionType": "share-contact", "displayName": "Randy Northrup"}]).to_string();
    let loop_link = r#"<p>see <a href="https://loop.cloud.microsoft/p/abc" itemtype="http://schema.skype.com/FluidAutoEmbedLink">https://loop.cloud.microsoft/p/abc</a></p>"#;
    let mut rows: Vec<(&str, serde_json::Value)> = [
        ("picture", ams),
        ("GIF", gif),
        ("GIF with & in its address", gif_amp),
        ("sticker", sticker),
        ("custom emoji", ce),
        ("Loop link", loop_link),
    ]
    .into_iter()
    .map(|(n, c)| (n, sent(c)))
    .collect();
    let mut card = sent(&wire);
    card["properties"] = serde_json::json!({"mentions": mentions});
    rows.push(("contact card", card));
    for (name, m) in rows {
        let v = view_of(&m, "8:orgid:me", "Me").expect(name);
        assert!(!v.edit_html.is_empty(), "{name}");
        assert!(
            !v.edit_html.contains(KEPT_PIC_SRC),
            "{name}: {}",
            v.edit_html
        );
        assert_eq!(
            lost_pictures(&v.edit_html, &v.edit_media),
            0,
            "{name}: {}",
            v.edit_html
        );
    }
}
