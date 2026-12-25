// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-1140: each kind of message without text, in the shapes Teams sends
//! (src/api/messages.rs captures, docs/spec/message-types.md §5b–§12).

use super::*;

const PICTURE_IN_P: &str = r#"<p><img itemtype="http://schema.skype.com/AMSImage" src="https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo" itemid="0-weu-d1-abc" width="10" height="20"></p>"#;
const GIF: &str = "<p>&nbsp;</p>\n<img src=\"https://media3.giphy.com/x/giphy.gif\" width=\"444\" height=\"250\" alt=\"Cat (GIF Image)\" style=\"height:auto; margin-top:4px; max-width:100%\">\n<p>&nbsp;</p>";
const STICKER: &str = r#"<img src="https://teams.public.onecdn.static.microsoft/evergreen-assets/stickerassets/clippy-250x250/en-us/Clippy_HelloThere.gif?v=5" height="180" alt="Clippy says &quot;Hello there&quot;" width="180" itemtype="http://schema.skype.com/Sticker">"#;
const VIDEO: &str = r#"<p>&nbsp;</p><video src="https://us-api.asm.skype.com/v1/objects/0-wus-d10-abc/views/video" cardId="3fa8" itemscope itemtype="http://schema.skype.com/AMSVideo" data-duration="PT3S" width="1280" height="720">Video-Clip</video>"#;
const CARD_SPAN: &str = r#"<p><span itemid="c1" itemscope="" itemtype="http://schema.skype.com/InputExtension"><span itemprop="cardId" content="c1"></span></span></p>"#;

fn words(kind: &str, content: &str, p: Option<serde_json::Value>, sender: &str) -> Option<Words> {
    toast_words_for(kind, content, p.as_ref(), sender)
}

fn text(w: Option<Words>) -> (String, bool) {
    let w = w.expect("words");
    (w.text, w.label)
}

#[test]
fn a_picture_a_sticker_and_a_video_get_teams_labels() {
    let me = "8:orgid:them";
    assert_eq!(
        text(words("RichText/Html", PICTURE_IN_P, None, me)),
        ("Sent an image".into(), true)
    );
    let bare = r#"<img itemtype="http://schema.skype.com/AMSImage" src="https://x/views/imgo">"#;
    assert_eq!(
        text(words("RichText/Html", bare, None, me)),
        ("Sent an image".into(), true)
    );
    // Teams has no sticker words: a sticker is an <img> to its toast.
    assert_eq!(
        text(words("RichText/Html", STICKER, None, me)),
        ("Sent an image".into(), true)
    );
    assert_eq!(
        text(words("RichText/Html", VIDEO, None, me)),
        ("🎥 Video".into(), true)
    );
}

#[test]
fn a_giphy_gif_is_teams_text_path_and_not_a_label() {
    assert_eq!(
        text(words("RichText/Html", GIF, None, "8:orgid:them")),
        ("📷 GIF".into(), false)
    );
}

#[test]
fn files_voice_and_location_come_from_the_properties_first() {
    let me = "8:orgid:them";
    // properties.files as Teams sends it: a JSON string.
    let files = serde_json::json!({ "files": "[{\"itemid\":\"1\",\"fileName\":\"Report.docx\"}]" });
    assert_eq!(
        text(words("RichText/Html", "", Some(files.clone()), me)),
        ("Sent a file".into(), true)
    );
    // A file wins over a picture in the same message (Teams' order).
    assert_eq!(
        text(words("RichText/Html", PICTURE_IN_P, Some(files), me)),
        ("Sent a file".into(), true)
    );
    // An empty files list is no file.
    let none = serde_json::json!({ "files": "[]" });
    assert_eq!(
        text(words("RichText/Html", "", Some(none), me)),
        ("Message has no preview".into(), false)
    );
    let voice = serde_json::json!({ "cards": "[{\"cardClientId\":\"c1\",\"contentType\":\"application/vnd.microsoft.card.audio\",\"content\":\"{}\"}]" });
    assert_eq!(
        text(words("RichText/Html", CARD_SPAN, Some(voice), me)),
        ("🎙 Audio message".into(), true)
    );
    let place = serde_json::json!({ "cards": "[{\"cardClientId\":\"bfb101ece45946be988be560a74322f2\",\"contentType\":\"application/vnd.microsoft.card.adaptive\"}]" });
    assert_eq!(
        text(words("RichText/Html", CARD_SPAN, Some(place), me)),
        ("📍 Location".into(), true)
    );
}

#[test]
fn a_bots_card_shows_its_summary_or_sent_a_card() {
    use base64::Engine;
    let swift = |json: &str| {
        let b64 = base64::engine::general_purpose::STANDARD.encode(json);
        format!("<URIObject type=\"SWIFT.1\"><Swift b64=\"{b64}\"/></URIObject>")
    };
    let with = swift(r#"{"type":"message/card","summary":"Build passed","attachments":[]}"#);
    assert_eq!(
        text(words("RichText/Media_Card", &with, None, "28:bot")),
        ("Build passed".into(), false)
    );
    let without = swift(r#"{"type":"message/card","attachments":[]}"#);
    assert_eq!(
        text(words("RichText/Media_Card", &without, None, "28:bot")),
        ("Sent a card".into(), false)
    );
    // A person's card with no text: Teams' no-preview words.
    assert_eq!(
        text(words("RichText/Media_Card", &without, None, "8:orgid:them")),
        ("Message has no preview".into(), false)
    );
}

#[test]
fn an_empty_message_has_no_preview_and_an_emoji_isnt_a_picture() {
    let me = "8:orgid:them";
    assert_eq!(
        text(words("RichText/Html", "<p>&nbsp;</p>", None, me)),
        ("Message has no preview".into(), false)
    );
    assert_eq!(
        text(words("Text", "", None, me)),
        ("Message has no preview".into(), false)
    );
    // An emoticon is no picture: without its alt, nothing to show.
    let emoji = r#"<p><img itemtype="http://schema.skype.com/Emoji" itemid="smile" src="https://x/smile.png"></p>"#;
    assert_eq!(
        text(words("RichText/Html", emoji, None, me)).0,
        "Message has no preview"
    );
    // On the wire it carries its character (§5c): Teams' toast text makes
    // an Emoji its alt and a CustomEmoji `:alt:` (module 754913), so the
    // emoticons are the text, not "no preview" (and not a label).
    let two = r#"<p><span class="animated-emoticon-20-smile"><img itemscope="" itemtype="http://schema.skype.com/Emoji" itemid="smile" src="https://x/20_f.png" title="Smile" alt="🙂" width="20" height="20"></span>&nbsp; <img itemtype="http://schema.skype.com/CustomEmoji" itemid="c1" src="https://x/c.png" alt="party&amp;co"></p>"#;
    assert_eq!(
        text(words("RichText/Html", two, None, me)),
        ("🙂 :party&co:".into(), false)
    );
    assert_eq!(
        super::emoji_text(r#"<img src="https://x/p.png" alt="photo">"#),
        ""
    );
}

#[test]
fn types_teams_gives_no_toast_get_no_words() {
    // Teams' long-poll filter: a non-Skype voice message, a recording, a
    // file object message never toast; OST keeps what it did (silent when
    // empty).
    let audio = r#"<URIObject type="Audio.1/Message.1" uri="https://x/v1/objects/0-a" duration_ms="12345"/>"#;
    for kind in [
        "RichText/Media_AudioMsg",
        "RichText/Media_CallRecording",
        "RichText/Media_GenericFile",
        "RichText/UriObject",
        "Control/Typing",
    ] {
        assert_eq!(words(kind, audio, None, "8:orgid:them"), None, "{kind}");
    }
}

/// Teams' string ids are computed from "namespace:readable_id"
/// (async-entry module 709638); the ones used here, checked.
#[test]
fn the_ids_are_teams_hashes_of_their_names() {
    fn key(s: &str) -> String {
        let mut h: u64 = 0;
        for c in s.chars() {
            h = (131 * h + c as u64) % 1_099_511_627_776;
        }
        let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
        let mut out = Vec::new();
        while h > 0 {
            out.push(digits[(h % 36) as usize]);
            h /= 36;
        }
        out.reverse();
        format!("k{}", String::from_utf8(out).unwrap())
    }
    for (name, id) in [
        ("toastNotifications:toast_messaging_sent_a_file", "keqwt76h"),
        (
            "toastNotifications:toast_messaging_sent_a_voice_message",
            "k7g9bobb5",
        ),
        (
            "toastNotifications:toast_messaging_sent_a_location_message",
            "k81fpiypm",
        ),
        (
            "toastNotifications:toast_messaging_sent_an_image",
            "kahnxyft0",
        ),
        (
            "toastNotifications:toast_messaging_sent_an_video",
            "kajf40thw",
        ),
        (
            "toastNotifications:toast_messaging_default_fallback",
            "kcqeg7ug",
        ),
        (
            "activity:activity_feed_message_preview_sent_a_card",
            "k3rxctdnm",
        ),
    ] {
        assert_eq!(key(name), id, "{name}");
    }
}

/// Today's text strip is html5ever's tokenizer: a `>` inside a quoted
/// value doesn't end the tag, so a picture whose alt has one is still a
/// message without text.
#[test]
fn a_picture_whose_alt_has_a_gt_is_still_without_text() {
    let pic = r#"<p><img itemtype="http://schema.skype.com/AMSImage" src="https://x/views/imgo" alt="a > b"></p>"#;
    assert_eq!(crate::api::strip_html(pic).trim(), "");
    assert_eq!(
        text(words("RichText/Html", pic, None, "8:orgid:them")),
        ("Sent an image".into(), true)
    );
}

/// The emoticons are read by the tokenizer: a `>` inside an alt, a
/// comment holding a picture tag, and two emoticons in one message come
/// out as a browser reads them (the hand scan cut the first tag at the
/// `>` inside the alt and let the rest leak into the text).
#[test]
fn emoticons_are_read_as_a_browser_reads_them() {
    let html = concat!(
        r#"<!-- <img itemtype="http://schema.skype.com/Emoji" alt="x"> --><p>"#,
        r#"<img itemtype="http://schema.skype.com/Emoji" itemid="gt" src="https://x/a.png" alt="a > b"> "#,
        r#"<img itemtype="http://schema.skype.com/CustomEmoji" itemid="c1" src="https://x/c.png" alt="cat"></p>"#,
    );
    assert_eq!(super::emoji_text(html), "a > b :cat:");
    assert_eq!(
        text(words("RichText/Html", html, None, "8:orgid:them")),
        ("a > b :cat:".into(), false)
    );
}
