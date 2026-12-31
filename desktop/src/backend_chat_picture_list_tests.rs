// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A box's picture list with one item that can't be read among readable
//! ones, down each way a message goes (TASK-1107): the readable pictures
//! go, and the message whose box shows the other one is refused in Send's
//! words, never sent without it.

use super::{ChatRust, Draft, FilesText, compose_loss, picture_lost_text};
use crate::compose_pictures::read;
use serde_json::json;
use teams_cli::api;

const CHAT: &str = "19:0123456789abcdef0123456789abcdef@thread.v2";
const CHANNEL: &str = "19:0123456789abcdef0123456789abcdef@thread.tacv2";
const PIC: &str = "0-wus-d10-0123456789abcdef0123456789abcdef";
const STICKER: &str = "https://teams.public.onecdn.static.microsoft/s.gif";

/// The box's list: an uploaded pasted picture with a fractional size, a
/// sticker whose title is null, and an item that can't be read (its
/// address isn't text).
fn list() -> String {
    json!([
        {"src": "file:///p1.png", "path": "file:///p1.png", "kind": "pasted", "id": PIC,
         "url": format!("https://us-api.asm.skype.com/v1/objects/{PIC}/views/imgo"),
         "width": 640.4, "height": 479.6, "file_size": 23_456},
        {"src": "file:///bad.gif", "kind": "gif", "url": 5},
        {"src": "file:///s1.png", "kind": "sticker", "url": STICKER, "title": null},
    ])
    .to_string()
}

/// The box with the two readable pictures.
const SHOWN: &str = "<p>see <img src=\"file:///p1.png\"> and <img src=\"file:///s1.png\"></p>";
/// The box with all three.
const SHOWN_BAD: &str = "<p>see <img src=\"file:///p1.png\"> and <img src=\"file:///s1.png\"> and <img src=\"file:///bad.gif\"></p>";

/// `html`, as it goes, has both readable pictures, the sizes rounded.
fn has_both(way: &str, html: &str) {
    assert!(html.contains(&format!("itemid=\"{PIC}\"")), "{way}: {html}");
    assert!(
        html.contains("width=\"640\" height=\"480\""),
        "{way}: {html}"
    );
    assert!(html.contains(STICKER), "{way}: {html}");
}

/// The check every way asks (send_refusal's and a channel post's
/// compose_loss, the upload step's lost_pictures): the message goes with
/// its readable pictures, and is refused in Send's words while the box
/// shows the one that can't be read.
#[test]
fn the_one_unreadable_picture_refuses_the_message_and_only_while_shown() {
    let media = read(&list());
    assert_eq!(compose_loss(SHOWN, false, &media, ""), None);
    assert_eq!(
        compose_loss(SHOWN_BAD, false, &media, ""),
        Some(picture_lost_text())
    );
    assert_eq!(api::messages::lost_pictures(SHOWN_BAD, &media), 1);
}

#[test]
fn a_rich_message_goes_with_its_readable_pictures() {
    let mut chat = ChatRust::showing_for_tests(CHAT);
    let raw: Vec<serde_json::Value> = serde_json::from_str(&list()).unwrap();
    let send = chat.rich_send(SHOWN.into(), raw.clone()).unwrap();
    // (Back in its box, it has the list as the box had it, all three.)
    let back = chat.rich_back(send.clone());
    assert_eq!(back.draft["media"], json!(raw));
    let (o, _) = chat.finish_rich(send, &read(&list())).expect("it goes");
    has_both("rich", &o.content);
    // A chat window's.
    let send = chat.window_send(CHAT.into(), SHOWN.into(), raw, None);
    let (o, _) = chat.finish_rich(send, &read(&list())).expect("it goes");
    has_both("window", &o.content);
}

#[test]
fn a_message_with_files_goes_with_its_readable_pictures() {
    let text = FilesText {
        html: SHOWN.into(),
        media: read(&list()),
        quote: None,
    };
    // (As send_files_in makes it.)
    let (html, _) = api::messages::teams_html_with_media(&text.html, &text.media);
    has_both("files", &html);
    // And back in its box with them when it doesn't go.
    let d = super::pictures_failed_files_draft("/tmp/a.txt", &text, "");
    assert_eq!(d["media"].as_array().unwrap().len(), 2, "{d}");
}

#[test]
fn a_clips_message_goes_with_its_readable_pictures() {
    let clip = json!({
        "id": "0-wus-d10-c11pc11pc11pc11pc11pc11pc11pc11p",
        "url": "https://us-api.asm.skype.com/v1/objects/0-wus-d10-c11pc11pc11pc11pc11pc11pc11pc11p/views/video",
        "duration": 12345, "width": 1280, "height": 720
    });
    let media = read(&list());
    let (html, _, id) = super::clip_send_html(&clip, SHOWN, &media).unwrap();
    has_both("clip", &html);
    assert_eq!(super::clip_ams_refs(id.clone(), &media), [id, PIC.into()]);
}

#[test]
fn a_channel_reply_goes_with_its_readable_pictures() {
    let media = read(&list());
    let (html, _) = api::messages::teams_html_with_media(SHOWN, &media);
    has_both("reply", &html);
    // Not taken (scheduled, refused): back in its thread's box with them.
    let reply = super::ThreadReply {
        channel: CHANNEL.into(),
        root: "1797900000009".into(),
        html: SHOWN.into(),
        quote: String::new(),
        also_channel: false,
        url_preview: None,
        url_preview_on_send: false,
        app_card: None,
        importance: String::new(),
        loop_component: None,
        schedule_ms: None,
        clip: None,
        clip_files: Vec::new(),
        clip_json: serde_json::Value::Null,
        session: 41,
    };
    let back = super::reply_back(&reply, &media);
    assert_eq!(back.draft["media"].as_array().unwrap().len(), 2);
    assert_eq!(back.draft["media"][1]["title"], "");
}

/// A kept draft in Teams' form (roamed to your other devices) keeps its
/// readable pictures too, whichever of its forms it has.
#[test]
fn a_roamed_draft_keeps_its_readable_pictures() {
    let raw: Vec<serde_json::Value> = serde_json::from_str(&list()).unwrap();
    let typed = Draft {
        html: SHOWN.into(),
        media: raw.clone(),
        ..Default::default()
    };
    has_both("draft", &super::super::draft_teams_form(&typed).0);
    let roamed = Draft {
        edit_html: SHOWN.into(),
        edit_media: raw,
        ..Default::default()
    };
    has_both("roamed", &super::super::draft_teams_form(&roamed).0);
}

/// Every place that is handed a box's picture list reads it through the
/// one reader, none as a whole: a new one that parses it itself fails
/// here.
#[test]
fn every_way_reads_the_list_through_the_one_reader() {
    let src = include_str!("backend_chat.rs");
    for name in [
        "send_clip",
        "edit_message_rich",
        "edit_message_with",
        "edit_scheduled",
        "send_chat_window_message",
        "send_chat_window_files_html",
        "send_channel_post_as",
        "send_thread_reply",
        "send_thread_clip",
        "send_refusal",
        "compose_too_large",
        "send_files_html",
        "send_thread_files_html",
        "send_rich_media",
    ] {
        let at = ["    pub fn ", "    pub(super) fn ", "    fn "]
            .iter()
            .find_map(|p| src.find(&format!("{p}{name}(")))
            .unwrap_or_else(|| panic!("no fn {name}"));
        let b = &src[at..];
        let b = &b[..b.find("\n    }\n").unwrap()];
        // (An edit with the pictures its message keeps, TASK-1398; the
        // check asks for either.)
        let edit = name.starts_with("edit_");
        assert!(
            edit || b.contains("compose_pictures::read(&media_json.to_string())"),
            "{name} reads its pictures itself"
        );
        assert_eq!(
            b.contains("compose_pictures::read_for_edit(&media_json.to_string(), "),
            edit || name == "send_refusal",
            "{name}: only an edit takes a kept picture"
        );
    }
    // (Typed or turbofished, a whole list parsed at once.)
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        let file = e.file_name().to_string_lossy().to_string();
        if !file.ends_with(".rs") || file.ends_with("_tests.rs") {
            continue;
        }
        let src = std::fs::read_to_string(e.path()).unwrap();
        for (i, _) in src.match_indices("ComposeMedia>") {
            let rest = &src[i..];
            let statement = &rest[..rest.find([';', '{']).unwrap_or(rest.len())];
            assert!(
                !statement.contains("serde_json::from_"),
                "{file}: {statement}"
            );
        }
    }
}
