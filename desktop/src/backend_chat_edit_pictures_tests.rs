// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An edit never saves a message without a picture its box shows
//! (TASK-1108): each edit way refuses it in Send's words and keeps what
//! the box held. (The open box's own check, before Done lets go of it:
//! desktop/tests/tst_compose_edit_picture.qml.)

use super::{edit_picture_lost, picture_lost_text, refused_edit_back};
use crate::compose_pictures::read;
use crate::edit_drafts;
use serde_json::json;
use teams_cli::api;

const SHOWN: &str = "<p>see <img src=\"https://x/a.gif\"></p>";

fn gif() -> serde_json::Value {
    json!({"src": "https://x/a.gif", "kind": "gif", "url": "https://x/a.gif",
        "title": "Party", "width": 200, "height": 100})
}

/// A picture the edit shows that no item names, or whose item can't be
/// read, refuses the edit with the words a refused Send has; one that is
/// named goes, and so does an edit without the picture.
#[test]
fn an_edit_that_would_lose_a_picture_is_refused_in_sends_words() {
    let sends = super::compose_loss(SHOWN, false, &[], "");
    assert_eq!(sends, Some(picture_lost_text()));
    assert_eq!(edit_picture_lost(SHOWN, &[]), sends);
    let bad = json!([{"src": "https://x/a.gif", "kind": "gif", "url": 5}]).to_string();
    assert_eq!(edit_picture_lost(SHOWN, &read(&bad)), sends);
    // A picture of the message the edit box can't take: its stand-in.
    let kept = format!("<p>a <img src=\"{}0\"></p>", api::messages::KEPT_PIC_SRC);
    assert_eq!(edit_picture_lost(&kept, &[]), sends);
    let named = read(&json!([gif()]).to_string());
    assert_eq!(edit_picture_lost(SHOWN, &named), None);
    assert_eq!(edit_picture_lost("<p>see</p>", &named), None);
    assert_eq!(edit_picture_lost("<p>see</p>", &[]), None);
}

/// Your message with a recorded clip ("OST TEST 263 edit tools", its clip
/// as Teams sends it): the edit box has nothing in it that refuses the edit
/// (TASK-1362: it had an empty frame for the clip).
#[test]
fn an_edit_of_a_message_with_a_clip_isnt_refused() {
    let m = json!({"id": "1795469892557", "messagetype": "RichText/Html",
        "content": "<p>&nbsp;</p><video src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d10-abc/views/video\" cardId=\"3fa8\" itemscope itemtype=\"http://schema.skype.com/AMSVideo\" data-duration=\"PT3S\" width=\"1280\" height=\"720\">Video-Clip</video><p>OST TEST 263 edit tools</p>",
        "from": "https://x/contacts/8:orgid:me", "imdisplayname": "OST Test 1",
        "amsreferences": ["0-wus-d10-abc"], "properties": {"importance": "", "files": "[]"}});
    let v = api::messages::message_view(&m, "8:orgid:me", "OST Test 1").expect("shows");
    assert!(v.edit_html.contains("OST TEST 263"), "{}", v.edit_html);
    let media = read(&serde_json::to_string(&v.edit_media).unwrap());
    assert_eq!(
        edit_picture_lost(&v.edit_html, &media),
        None,
        "{}",
        v.edit_html
    );
}

/// What the refused edit's box held is its message's edit draft: its
/// text, quote, every picture item as the box had it (the one that can't
/// be read too), importance and the rest Done sent.
#[test]
fn a_refused_edit_keeps_what_its_box_held() {
    let quote = Some(api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_mri: "8:orgid:a".into(),
        sender_name: "Ay".into(),
        preview: "the question".into(),
    });
    let media = json!([gif(), {"src": "bad", "kind": "gif", "url": 5}]).to_string();
    let extras = json!({"importance": "high", "subject": "Plan"}).to_string();
    let back = refused_edit_back(SHOWN.into(), &quote, media.clone(), &extras);
    let (chat, id) = ("19:edit-1108@thread.v2", "1797000001108");
    let _one = edit_drafts::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let refused = Err(anyhow::anyhow!("a picture would be lost"));
    assert!(edit_drafts::settle(chat, id, back, &refused), "told");
    let kept = edit_drafts::draft(chat, id).expect("kept");
    edit_drafts::drop_draft(chat, id);
    assert_eq!(kept.html, SHOWN);
    assert_eq!(kept.media, media);
    assert_eq!(kept.importance, "high");
    assert_eq!(kept.extras, extras);
    assert!(kept.quote.contains("1797900000001"), "{}", kept.quote);
}

/// The body of `name` in backend_chat.rs.
fn body_of(name: &str) -> &'static str {
    let src = include_str!("backend_chat.rs");
    let at = ["    pub fn ", "    fn "]
        .iter()
        .find_map(|p| src.find(&format!("{p}{name}(")))
        .unwrap_or_else(|| panic!("no fn {name}"));
    let b = &src[at..];
    &b[..b.find("\n    }\n").unwrap()]
}

/// `way` checks its pictures before `then`, and what it does when one
/// would be lost: `refuse`, then nothing more of the edit.
fn refuses(way: &str, check: &str, refuse: &str, then: &[&str]) {
    let b = body_of(way);
    let at = b
        .find(check)
        .unwrap_or_else(|| panic!("{way} doesn't check its pictures"));
    let refused = at
        + b[at..]
            .find(refuse)
            .unwrap_or_else(|| panic!("{way} doesn't keep a refused edit"));
    let ends = refused
        + b[refused..]
            .find("return;\n")
            .unwrap_or_else(|| panic!("{way} goes on after refusing"));
    for t in then {
        assert!(ends < b.find(t).unwrap(), "{way}: {t} before the check");
    }
}

#[test]
fn a_rich_edit_checks_its_pictures_first() {
    refuses(
        "edit_message_rich",
        "if let Some(why) = edit_picture_lost(&editor_html.to_string(), &media) {",
        ".refuse_edit(&id, why, editor_html, quote_json, media_json, \"\");",
        &["teams_html_with_media(", "message_action_kept("],
    );
}

#[test]
fn an_edit_with_extras_checks_its_pictures_first() {
    refuses(
        "edit_message_with",
        "if let Some(why) = edit_picture_lost(&editor_html.to_string(), &media) {",
        ".refuse_edit(&id, why, editor_html, quote_json, media_json, &extras);",
        &[
            "teams_html_with_media(",
            "set_busy(true)",
            "message_action_kept(",
        ],
    );
}

/// A scheduled message's: kept with where it goes, its time and options
/// (scheduled_back), so refused only once those are known; an edit whose
/// only content is the lost picture isn't taken for an empty one.
#[test]
fn a_scheduled_edit_checks_its_pictures_before_it_goes() {
    let b = body_of("edit_scheduled");
    assert!(
        b.contains("let lost = edit_picture_lost(&editor_html.to_string(), &media);"),
        "{b}"
    );
    assert!(
        b.contains("if html.trim().is_empty() && lost.is_none() {"),
        "{b}"
    );
    refuses(
        "edit_scheduled",
        "if let Some(why) = lost {",
        "self.edit_refused(went_to, row, back, why);",
        &["runtime().spawn(", "edit_draft("],
    );
}

/// A refused edit says why, is kept where its message is, and the person
/// is told where; none of it before the box let go (queued).
#[test]
fn a_refused_edit_is_kept_and_told() {
    let b = body_of("edit_refused");
    let at = |s: &str| b.find(s).unwrap_or_else(|| panic!("{s} not in {b}"));
    assert!(at(".queue(") < at("core_status(QString::from(why.as_str()));"));
    assert!(at("edit_drafts::settle(&chat, &message_id, back, &refused)") < at("edit_not_saved("));
    // (Kept only with a chat to keep it in.)
    let tell = at("let tell =");
    assert!(
        tell < at("!chat.is_empty() && ")
            && at("!chat.is_empty() && ") < at("edit_drafts::settle(")
    );
    assert!(body_of("refuse_edit").contains("self.edit_refused("));
}
