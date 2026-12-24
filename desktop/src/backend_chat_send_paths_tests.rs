// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What each send path takes of what the box shows (0.6.5): a chat's own
//! window, a box with files, an app's card alone. Whatever the box shows
//! either goes with the message, or Send says why not and the box keeps it
//! (the QML side: desktop/tests/tst_compose_send.qml).

use super::ChatRust;
use teams_cli::api;

const CHAT: &str = "19:0123456789abcdef0123456789abcdef@thread.v2";
const OTHER: &str = "19:fedcba9876543210fedcba9876543210@thread.v2";
const PIC: &str = "0-wus-d10-0123456789abcdef0123456789abcdef";

fn quote() -> api::messages::Quote {
    api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_mri: "8:orgid:00000000-0000-0000-0000-00000000000a".into(),
        sender_name: "Ay".into(),
        preview: "the question".into(),
        ..Default::default()
    }
}

/// A pasted picture as the box has it, and as it is once uploaded.
fn pasted(uploaded: bool) -> api::messages::ComposeMedia {
    api::messages::ComposeMedia {
        src: "file:///home/u/.cache/ost/paste/p1.png".into(),
        kind: "pasted".into(),
        title: "image".into(),
        width: 640,
        height: 480,
        path: "file:///home/u/.cache/ost/paste/p1.png".into(),
        id: if uploaded { PIC.into() } else { String::new() },
        url: if uploaded {
            format!("https://us-api.asm.skype.com/v1/objects/{PIC}/views/imgo")
        } else {
            String::new()
        },
        file_size: if uploaded { 23_456 } else { 0 },
        ..Default::default()
    }
}
const BOX_HTML: &str =
    "<p>see <img src=\"file:///home/u/.cache/ost/paste/p1.png\" width=\"640\" height=\"480\"></p>";

/// The body of `name` in backend_chat.rs (a method or a free function).
fn body_of(name: &str) -> String {
    let src = include_str!("backend_chat.rs");
    let at = [
        format!("    pub fn {name}("),
        format!("    pub(super) fn {name}("),
        format!("    fn {name}("),
        format!("pub(super) fn {name}("),
    ]
    .iter()
    .find_map(|p| src.find(p.as_str()))
    .unwrap();
    let b = &src[at..];
    let end = b
        .find("\n    }\n")
        .into_iter()
        .chain(b.find("\n}\n"))
        .min()
        .unwrap();
    b[..end].to_string()
}

/// A chat window's message that couldn't go is offered to the boxes first,
/// whatever the main window shows: the window's box takes it; only if none
/// does is it its chat's kept draft.
#[test]
fn a_chat_windows_message_that_couldnt_go_goes_back_to_its_window() {
    assert!(super::offered_to_boxes(true, false));
    assert!(super::offered_to_boxes(false, true));
    assert!(!super::offered_to_boxes(false, false));
    let b = body_of("rich_failed");
    assert!(b.contains("let window = send.window;"), "{b}");
    let offer = b.find("if offered_to_boxes(back.open, window) {").unwrap();
    let hand = b.find(".hand_back(&back.chat").unwrap();
    let draft = b.find("drafts.insert(back.chat.clone(), draft);").unwrap();
    assert!(offer < hand && hand < draft);
}

/// The bug a chat window had (F9): its message's HTML made straight from
/// the box, the pasted picture not uploaded, goes as an empty picture.
#[test]
fn a_pasted_picture_not_uploaded_goes_as_an_empty_picture() {
    let (html, _) = api::messages::teams_html_with_media(BOX_HTML, &[pasted(false)]);
    assert!(html.contains("<img src=\"\""), "{html}");
    let (html, _) = api::messages::teams_html_with_media(BOX_HTML, &[pasted(true)]);
    assert!(!html.contains("src=\"\""), "{html}");
    assert!(html.contains(&format!("itemid=\"{PIC}\"")), "{html}");
}

/// A chat window's message goes as the main window's rich message: what
/// its box set is taken at Send (none left for another send), its
/// pictures uploaded first (send_rich_as), then sent to the window's chat
/// whatever the main window shows, with its quote and delivery option.
#[test]
fn a_chat_windows_message_goes_with_its_pictures_uploaded() {
    let mut chat = ChatRust::showing_for_tests(OTHER);
    chat.next_importance = "urgent".into();
    chat.next_app_card = Some(api::link_unfurl::AppCard {
        url: "https://example.com/card".into(),
        app_id: "app-1".into(),
        ..Default::default()
    });
    let send = chat.window_send(
        CHAT.into(),
        BOX_HTML.into(),
        vec![serde_json::to_value(pasted(false)).unwrap()],
        Some(quote()),
    );
    assert!(send.window);
    assert_eq!(send.chat, CHAT);
    assert!(chat.next_importance.is_empty() && chat.next_app_card.is_none());
    // (The upload's references, set for this message.)
    chat.next_ams_refs = vec![PIC.into()];
    let (o, schedule) = chat.finish_rich(send, &[pasted(true)]).expect("it goes");
    assert_eq!(schedule, None);
    assert_eq!(o.conversation_id, CHAT);
    assert_eq!(o.importance, "urgent");
    assert_eq!(
        o.quote.as_ref().map(|q| q.message_id.as_str()),
        Some("1797900000001")
    );
    assert!(
        o.content.contains(&format!("itemid=\"{PIC}\"")),
        "{}",
        o.content
    );
    assert!(!o.content.contains("src=\"\""), "{}", o.content);
    assert_eq!(o.ams_references, vec![PIC.to_string()]);
    assert!(o.app_card.is_some());
}

/// The window's send is the rich message's: through send_rich_as, which
/// uploads the pictures before anything goes.
#[test]
fn a_chat_windows_message_is_sent_through_the_picture_upload() {
    let src = include_str!("backend_chat.rs");
    let body = |name: &str| {
        let at = src
            .find(&format!("    pub fn {name}("))
            .or_else(|| src.find(&format!("    pub(super) fn {name}(")))
            .unwrap();
        let b = &src[at..];
        b[..b.find("\n    }\n").unwrap()].to_string()
    };
    let w = body("send_chat_window_message");
    assert!(w.contains(".window_send("), "{w}");
    assert!(w.contains("self.send_rich_as(send, media);"), "{w}");
    assert!(!w.contains("teams_html_with_media"), "{w}");
    assert!(!w.contains("submit_outgoing"), "{w}");
    let r = body("send_rich_as");
    let up = r.find("upload_compose_pictures_or(").unwrap();
    assert!(up < r.find("finish_rich(").unwrap());
}
