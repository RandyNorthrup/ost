// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-1140: a pushed message without text carries Teams' toast words
//! (api::no_text) to the banner and the call's chat bubble; deleted and
//! edited messages never do, and the chat still turns unread.

use super::*;

fn push(resource: serde_json::Value) -> String {
    let mut r = serde_json::json!({
        "id": "1798190000000",
        "conversationLink": "https://x/v1/users/ME/conversations/19:a_b@unq.gbl.spaces",
        "from": "https://x/v1/users/ME/contacts/8:orgid:them",
        "imdisplayname": "Them",
    });
    for (k, v) in resource.as_object().unwrap() {
        r[k] = v.clone();
    }
    serde_json::json!({ "eventMessages": [{ "resourceType": "NewMessage", "resource": r }] })
        .to_string()
}

fn one(resource: serde_json::Value) -> PushedMessage {
    let got = message_events(&push(resource));
    assert_eq!(got.len(), 1, "one message event");
    got.into_iter().next().unwrap()
}

const PICTURE_IN_P: &str = r#"<p><img itemtype="http://schema.skype.com/AMSImage" src="https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo" itemid="0-weu-d1-abc" width="10" height="20"></p>"#;

#[test]
fn a_picture_without_text_carries_teams_words() {
    let m = one(serde_json::json!({ "messagetype": "RichText/Html", "content": PICTURE_IN_P }));
    assert_eq!((m.text.as_str(), m.label), ("Sent an image", true));
}

/// What a message is goes before its text (a picture with words, read in
/// Teams' own banner on 2026-12-28: "Sent an image"); its own text is kept
/// for an @mention's banner and the bubble.
#[test]
fn a_label_goes_before_the_text() {
    let picture = PICTURE_IN_P.replace("<p><img", "<p>look <img");
    let files = serde_json::json!({ "files": "[{\"itemid\":\"1\",\"fileName\":\"Report.docx\"}]" });
    let voice = serde_json::json!({ "cards": "[{\"contentType\":\"application/vnd.microsoft.card.audio\"}]" });
    let place =
        serde_json::json!({ "cards": "[{\"cardClientId\":\"bfb101ece45946be988be560a74322f2\"}]" });
    let none = serde_json::json!({});
    for (content, properties, words) in [
        (picture.as_str(), &none, "Sent an image"),
        ("<p>look <video src=\"x\"></video></p>", &none, "🎥 Video"),
        ("<p>look</p>", &files, "Sent a file"),
        ("<p>look</p>", &voice, "🎙 Audio message"),
        ("<p>look</p>", &place, "📍 Location"),
    ] {
        let m = one(serde_json::json!({
            "messagetype": "RichText/Html", "content": content, "properties": properties,
        }));
        assert_eq!((m.text.as_str(), m.label), (words, true), "{content}");
        assert_eq!((m.own_text.as_str(), m.bubble.as_str()), ("look", "look"));
    }
    // A GIF is written into the text, an emoticon is text.
    let gif = r#"<p>look <img src="https://media1.giphy.com/media/a/giphy.gif"></p>"#;
    let smile = r#"<p>look <img itemtype="http://schema.skype.com/Emoji" src="https://x/s.png" alt="🙂"></p>"#;
    for (content, words) in [(gif, "look 📷 GIF"), (smile, "look 🙂")] {
        let m = one(serde_json::json!({ "messagetype": "RichText/Html", "content": content }));
        assert_eq!((m.text.as_str(), m.label), (words, false));
    }
}

/// Teams shows a forward and a message to everyone by other toast types,
/// whose banner is the text; an edit isn't announced by what it is.
#[test]
fn a_forward_a_message_to_everyone_and_an_edit_keep_their_text() {
    let picture = PICTURE_IN_P.replace("<p><img", "<p>look <img");
    let everyone = serde_json::json!([{
        "itemid": 0, "mri": "19:A_b@unq.gbl.spaces", "mentionType": "everyone",
    }]);
    for properties in [
        serde_json::json!({ "forwardTemplateId": "1" }),
        serde_json::json!({ "mentions": everyone.to_string() }),
        serde_json::json!({ "edittime": "1798190000500" }),
    ] {
        let m = one(serde_json::json!({
            "messagetype": "RichText/Html", "content": picture, "properties": properties,
        }));
        assert_eq!((m.text.as_str(), m.label), ("look", false), "{properties}");
    }
    // Someone else's name in it changes nothing; a template id that is
    // null is no forward.
    let someone = serde_json::json!([{ "itemid": 0, "mri": "8:orgid:x", "mentionType": "person" }]);
    for properties in [
        serde_json::json!({ "mentions": someone.to_string() }),
        serde_json::json!({ "forwardTemplateId": null }),
    ] {
        let m = one(serde_json::json!({
            "messagetype": "RichText/Html", "content": picture, "properties": properties,
        }));
        assert_eq!(
            (m.text.as_str(), m.label),
            ("Sent an image", true),
            "{properties}"
        );
    }
}

/// The call's chat bubble has Teams' own words for it: a file, a voice
/// message and a location have a name, a picture, a video and an empty
/// message get no bubble (calling-app `onChatServiceEvent`).
#[test]
fn the_bubble_names_a_file_and_is_silent_for_a_picture() {
    let files = serde_json::json!({ "files": "[{\"itemid\":\"1\",\"fileName\":\"Report.docx\"}]" });
    let voice = serde_json::json!({ "cards": "[{\"contentType\":\"application/vnd.microsoft.card.audio\"}]" });
    let place =
        serde_json::json!({ "cards": "[{\"cardClientId\":\"bfb101ece45946be988be560a74322f2\"}]" });
    let none = serde_json::json!({});
    let edited = serde_json::json!({ "edittime": "1798190000500" });
    let gif = r#"<p><img src="https://media1.giphy.com/media/a/giphy.gif"></p>"#;
    for (content, properties, words) in [
        ("", &files, "Sent a file"),
        ("", &voice, "🎙 Audio message"),
        ("", &place, "📍 Location"),
        ("<p>look</p>", &files, "look"),
        (gif, &none, "📷 GIF"),
        (PICTURE_IN_P, &none, ""),
        ("<p><video src=\"x\"></video></p>", &none, ""),
        ("<p>&nbsp;</p>", &none, ""),
        ("<p>&nbsp;</p>", &edited, ""),
    ] {
        let m = one(serde_json::json!({
            "messagetype": "RichText/Html", "content": content, "properties": properties,
        }));
        assert_eq!(m.bubble, words, "{content} {properties}");
    }
}

#[test]
fn an_empty_message_has_no_preview() {
    let m = one(serde_json::json!({ "messagetype": "RichText/Html", "content": "<p>&nbsp;</p>" }));
    assert_eq!(
        (m.text.as_str(), m.label),
        ("Message has no preview", false)
    );
}

#[test]
fn a_file_only_message_without_content_is_still_a_message() {
    // (ASSUMED shape: no content, or null, and the file in properties.files.)
    let files = "[{\"itemid\":\"1\",\"fileName\":\"Report.docx\"}]";
    for content in [
        None,
        Some(serde_json::Value::Null),
        Some(serde_json::json!("")),
    ] {
        let mut r =
            serde_json::json!({ "messagetype": "RichText/Html", "properties": { "files": files } });
        if let Some(c) = content {
            r["content"] = c;
        }
        let m = one(r);
        assert_eq!((m.text.as_str(), m.label), ("Sent a file", true));
    }
}

#[test]
fn a_deleted_message_never_gets_words() {
    // deletetime at the top level, and under properties.
    let top = push(
        serde_json::json!({ "messagetype": "RichText/Html", "content": "", "deletetime": "1798190000500" }),
    );
    assert!(message_events(&top).is_empty());
    let props = push(
        serde_json::json!({ "messagetype": "RichText/Html", "content": "", "properties": { "deletetime": "1798190000500" } }),
    );
    assert!(message_events(&props).is_empty());
    let pic = push(
        serde_json::json!({ "messagetype": "RichText/Html", "content": PICTURE_IN_P, "properties": { "deletetime": 1798190000500_i64 } }),
    );
    assert!(message_events(&pic).is_empty());
}

#[test]
fn an_edit_stays_silent_even_when_it_takes_the_text_away() {
    // Skype's edit form: no event at all, as before.
    let skype = push(
        serde_json::json!({ "messagetype": "RichText/Html", "content": "", "skypeeditedid": "1798180000000" }),
    );
    assert!(message_events(&skype).is_empty());
    // An edit naming its time: no words; its empty text keeps it silent.
    let m = one(
        serde_json::json!({ "messagetype": "RichText/Html", "content": "<p>&nbsp;</p>", "properties": { "edittime": "1798190000500" } }),
    );
    assert_eq!((m.text.as_str(), m.label), ("", false));
}

#[test]
fn types_teams_doesnt_toast_stay_as_they_were() {
    // A non-Skype voice message: no words, silent when empty, as before.
    let audio = r#"<URIObject type="Audio.1/Message.1" uri="https://x/v1/objects/0-a" duration_ms="12345"/>"#;
    let m = one(serde_json::json!({ "messagetype": "RichText/Media_AudioMsg", "content": audio }));
    assert_eq!(m.text, "");
    // Another RichText type with text keeps its text (and its banner).
    let m = one(
        serde_json::json!({ "messagetype": "RichText/Media_GenericFile", "content": "<p>see this</p>" }),
    );
    assert_eq!(m.text, "see this");
}

#[test]
fn a_push_without_text_makes_the_chat_unread() {
    // (0.6.5's unread_conversation_ids_in: the sender decides, not the text.)
    for content in ["", "<p>&nbsp;</p>", PICTURE_IN_P] {
        let json = push(serde_json::json!({ "messagetype": "RichText/Html", "content": content }));
        assert_eq!(
            unread_conversation_ids(&json, "8:orgid:me"),
            vec!["19:a_b@unq.gbl.spaces".to_string()],
            "{content:?}"
        );
    }
}

/// A pushed message with a picture the client can't show is toasted as any
/// picture is, alone or with words (whose text the chat bubble and an
/// @mention's banner keep), and turns its chat unread (TASK-1139).
#[test]
fn a_picture_the_client_cant_show_still_notifies_and_turns_the_chat_unread() {
    for (tag, _) in crate::api::messages::unshown_pic_tests::rejected() {
        let alone = format!("<p>{tag}</p>");
        let m = one(serde_json::json!({ "messagetype": "RichText/Html", "content": alone }));
        assert_eq!((m.text.as_str(), m.label), ("Sent an image", true), "{tag}");
        let with = format!("<p>look {tag}</p>");
        let m = one(serde_json::json!({ "messagetype": "RichText/Html", "content": with }));
        assert_eq!((m.text.as_str(), m.label), ("Sent an image", true), "{tag}");
        assert_eq!(
            (m.own_text.as_str(), m.bubble.as_str()),
            ("look", "look"),
            "{tag}"
        );
        let json = push(serde_json::json!({ "messagetype": "RichText/Html", "content": alone }));
        assert_eq!(
            unread_conversation_ids(&json, "8:orgid:me"),
            vec!["19:a_b@unq.gbl.spaces".to_string()],
            "{tag}"
        );
    }
}
