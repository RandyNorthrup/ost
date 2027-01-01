// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::super::roam_step::{RoamStep, places_at_start, roam_step};
use super::super::*;
use super::*;

const CHAT: &str = "19:one-box@thread.v2";
const WIN: &str = "19:one-box@thread.v2;window";
const REPLY: &str = "19:ch@thread.tacv2;messageid=1797900000001";

/// A draft with everything one can hold, typed at `time`.
fn whole(text: &str, time: u64) -> Draft {
    Draft {
        text: text.into(),
        html: format!("<p><b>{text}</b></p>"),
        media: vec![json!({ "kind": "pasted", "path": "/tmp/a.png" })],
        time,
        quote: Some(api::messages::Quote {
            message_id: "1797900000000".into(),
            sender_mri: "8:orgid:aaaa".into(),
            sender_name: "OST Test 1".into(),
            preview: "quoted".into(),
        }),
        schedule_ms: 1_900_000_000_000,
        importance: "urgent".into(),
        ..Default::default()
    }
}

/// `d`, there at Teams as "7", in step at `synced`.
fn there(d: Draft, synced: u64) -> Draft {
    Draft {
        roam: Some(RoamState {
            id: "7".into(),
            client_message_id: "348".into(),
            synced,
            roamed_quote: None,
        }),
        ..d
    }
}

fn drafts(list: &[(&str, Draft)]) -> HashMap<String, Draft> {
    list.iter()
        .map(|(k, d)| (k.to_string(), d.clone()))
        .collect()
}

#[test]
fn a_key_says_its_box_and_its_chat() {
    assert_eq!(window_key(CHAT), WIN);
    for (key, chat, window) in [
        (CHAT, CHAT, false),
        (WIN, CHAT, true),
        (REPLY, REPLY, false),
        ("", "", false),
        (";window", ";window", false),
    ] {
        assert_eq!(draft_chat(key), chat, "{key}");
        assert_eq!(is_window_key(key), window, "{key}");
    }
    // Back to the box it was sent from first; never into the window's a
    // message of the main window's.
    assert_eq!(offered_keys(CHAT, true), [WIN, CHAT]);
    assert_eq!(offered_keys(CHAT, false), [CHAT]);
    assert_eq!(offered_keys(REPLY, false), [REPLY]);
}

/// The window opens or closes: the message goes to the other box whole, and
/// is in no second one; where that box has a message of its own, both stay
/// as they are.
#[test]
fn a_draft_moves_whole_or_not_at_all() {
    let mine = there(whole("typed first", 50), 60);
    for (from, to) in [(CHAT, WIN), (WIN, CHAT)] {
        let mut all = drafts(&[(from, mine.clone()), ("19:b@thread.v2", whole("b", 1))]);
        assert!(move_draft(&mut all, from, to));
        assert_eq!(
            all,
            drafts(&[(to, mine.clone()), ("19:b@thread.v2", whole("b", 1))])
        );
        // The older text never replaces the newer one, nor the other way.
        for other in [whole("newer", 90), whole("older", 10)] {
            let both = drafts(&[(from, mine.clone()), (to, other)]);
            let mut all = both.clone();
            assert!(!move_draft(&mut all, from, to));
            assert_eq!(all, both);
        }
    }
    // Nothing to move, no other box, another chat's box.
    let one = drafts(&[(CHAT, mine)]);
    for (from, to) in [
        (WIN, CHAT),
        (CHAT, CHAT),
        (CHAT, "19:b@thread.v2"),
        (CHAT, "19:b@thread.v2;window"),
    ] {
        let mut all = one.clone();
        assert!(!move_draft(&mut all, from, to), "{from} to {to}");
        assert_eq!(all, one);
    }
}

/// After a restart no window is open: its draft is the main window's again
/// where that has none, else each stays, and none is lost.
#[test]
fn a_start_gives_a_windows_draft_to_the_main_window_if_it_has_none() {
    let (a, b) = (whole("main's", 90), whole("window's", 50));
    let start = |list: &[(&str, Draft)], open: &[&str]| {
        let mut all = drafts(list);
        windows_at_start(&mut all, |c| open.contains(&c));
        all
    };
    let alone = [(WIN, b.clone())];
    assert_eq!(start(&alone, &[]), drafts(&[(CHAT, b.clone())]));
    let both = [(CHAT, a.clone()), (WIN, b.clone())];
    assert_eq!(start(&both, &[]), drafts(&both));
    let other = [("19:b@thread.v2", a), (WIN, b.clone())];
    assert_eq!(
        start(&other, &[]),
        drafts(&[other[0].clone(), (CHAT, b.clone())])
    );
    // Read again while the window is open, its box still has it.
    assert_eq!(start(&alone, &[CHAT]), drafts(&alone));
    assert_eq!(start(&alone, &["19:b@thread.v2"]), drafts(&[(CHAT, b)]));
}

/// Teams' one draft of a chat is the main window's, or the window's while
/// the main window has none; the chat's place there goes with it.
#[test]
fn one_of_a_chats_two_drafts_is_the_one_at_teams() {
    let (m, w) = (whole("main's", 90), whole("window's", 50));
    // (Post fields alone are no text for Teams.)
    let fields = Draft {
        post: Some(json!({ "subject": "Plans" })),
        ..Default::default()
    };
    for (list, at) in [
        (vec![], CHAT),
        (vec![(CHAT, m.clone())], CHAT),
        (vec![(WIN, w.clone())], WIN),
        (vec![(CHAT, m.clone()), (WIN, w.clone())], CHAT),
        (vec![(CHAT, fields), (WIN, w.clone())], WIN),
    ] {
        let all = drafts(&list);
        assert_eq!(roams_key(&all, CHAT), at, "{list:?}");
        assert_eq!(roams_key(&all, WIN), at, "{list:?}");
    }
    let place = |all: &HashMap<String, Draft>, key: &str| {
        let roam = all.get(key).and_then(|d| d.roam.clone());
        roam.map(|r| (r.id, r.client_message_id, r.synced))
    };
    let seven = |synced| Some(("7".to_string(), "348".to_string(), synced));

    // The window's was there; the main window's is written: it goes there.
    let mut all = drafts(&[(CHAT, m.clone()), (WIN, there(w.clone(), 60))]);
    assert_eq!(to_roam(&mut all, CHAT).as_deref(), Some(CHAT));
    assert_eq!(place(&all, CHAT), seven(0));
    assert_eq!(place(&all, WIN), None);
    // The window's typed on: nothing of it goes, and the place stays.
    let before = all.clone();
    assert_eq!(to_roam(&mut all, WIN), None);
    assert_eq!(all, before);
    // The main window's sent: the window's is the chat's there now.
    all.remove(CHAT);
    assert_eq!(to_roam(&mut all, CHAT).as_deref(), Some(WIN));
    // (Its place went with the sent one: the roaming slot has its id.)
    assert_eq!(place(&all, WIN), None);
    // Both gone: the one there goes too (none is left to say).
    all.remove(WIN);
    assert_eq!(to_roam(&mut all, WIN).as_deref(), Some(CHAT));
    // Its own place, kept as it is.
    let mut all = drafts(&[(CHAT, there(m, 95))]);
    assert_eq!(to_roam(&mut all, CHAT).as_deref(), Some(CHAT));
    assert_eq!(place(&all, CHAT), seven(95));
}

/// A place taken over from the other box's draft still has that one's text
/// at Teams. A list read before this one is saved there doesn't put that
/// text in its box, however late it was in step.
#[test]
fn the_other_boxes_text_never_replaces_this_one() {
    let mut all = drafts(&[
        (CHAT, whole("newer, in the window", 50)),
        (WIN, there(whole("older", 10), 70)),
    ]);
    to_roam(&mut all, CHAT);
    let theirs = api::drafts::Roamed {
        id: "7".into(),
        chat: CHAT.into(),
        reply_to: String::new(),
        client_message_id: "348".into(),
        content: "<p>older</p>".into(),
        mentions: String::new(),
        time_ms: 60,
        deleted: false,
    };
    let step = |r: api::drafts::Roamed| roam_step(all.get(CHAT), Some("7"), CHAT, &[r], |_| true);
    assert_eq!(step(theirs.clone()), RoamStep::Conflict(0));
    // (Deleted there: this one stays here.)
    let gone = api::drafts::Roamed {
        deleted: true,
        ..theirs
    };
    assert_eq!(step(gone), RoamStep::Cleared { remove: false });
}

/// The places at a start: one for a chat, by its chat's id, and the one of
/// the draft that is there.
#[test]
fn a_chat_has_one_place_at_a_start() {
    let slots = |list: &[(&str, Draft)]| {
        let mut slots = HashMap::new();
        places_at_start(&drafts(list), Vec::new(), &mut slots);
        let mut ids: Vec<(String, Option<String>)> =
            slots.into_iter().map(|(k, s)| (k, s.id)).collect();
        ids.sort();
        ids
    };
    let seven = vec![(CHAT.to_string(), Some("7".to_string()))];
    let w = there(whole("window's", 50), 60);
    assert_eq!(slots(&[(WIN, w.clone())]), seven);
    let mut m = there(whole("main's", 90), 95);
    assert_eq!(slots(&[(CHAT, m.clone()), (WIN, whole("w", 1))]), seven);
    // Never two: the main window's is the one there. (Many chats: the
    // drafts have no order.)
    m.roam.as_mut().unwrap().id = "8".into();
    let many: Vec<String> = (10..42).map(|n| format!("19:{n}@thread.v2")).collect();
    let both: Vec<(String, Draft)> = many
        .iter()
        .flat_map(|c| [(c.clone(), m.clone()), (window_key(c), w.clone())])
        .collect();
    let both: Vec<(&str, Draft)> = both.iter().map(|(k, d)| (k.as_str(), d.clone())).collect();
    let eights: Vec<_> = many
        .iter()
        .map(|c| (c.clone(), Some("8".to_string())))
        .collect();
    assert_eq!(slots(&both), eights);
}

/// The one function `name` of ChatBackend's.
fn body(name: &str) -> &'static str {
    let src = include_str!("backend_chat.rs");
    let at = ["    pub fn ", "    pub(super) fn ", "    fn ", "fn "]
        .iter()
        .find_map(|p| src.find(&format!("\n{p}{name}(")))
        .unwrap_or_else(|| panic!("no fn {name}"));
    let b = &src[at + 1..];
    let end = b.find("\n    }\n").into_iter().chain(b.find("\n}\n")).min();
    &b[..end.unwrap()]
}

/// What has the drafts by a box's key goes to Teams, and to the people's
/// names, by the chat's id.
#[test]
fn a_boxes_key_is_never_taken_for_a_chat() {
    let roam = body("roam_draft");
    assert!(roam.contains("let chat = draft_boxes::draft_chat(&at).to_string();"));
    assert!(roam.contains("let at = draft_boxes::roams_key(this.as_mut().drafts_mut(), &chat);"));
    let read = body("apply_roamed");
    assert!(read.contains("let at = draft_boxes::roams_key(self.as_mut().drafts_mut(), &chat);"));
    for b in [roam, read] {
        let b: String = b.split_whitespace().collect();
        for by_chat in [
            "get(&chat)",
            "get_mut(&chat)",
            "remove(&chat)",
            "insert(chat",
        ] {
            assert!(!b.contains(&format!("drafts_mut().{by_chat}")), "{by_chat}");
        }
    }
    let conflict = body("resolve_draft_conflict");
    assert!(conflict.contains("let chat = draft_boxes::draft_chat(&key).to_string();"));
    assert!(body("draft_json").contains("draft_boxes::draft_chat(&id)"));
    assert!(body("shown_quote").contains("draft_boxes::draft_chat(&key)"));
    let rows = body("publish_drafts");
    assert!(rows.contains("draft_row_name(chat, chats, &teams)"));
    assert!(rows.contains("\"window\": draft_boxes::is_window_key(&id)"));
    // A window's box says which it is by its key; the message goes to the
    // chat.
    assert!(body("window_box").contains("draft_boxes::draft_chat(&to).to_string()"));
    for send in [
        "send_chat_window_message",
        "send_chat_window_files",
        "send_chat_window_files_html",
    ] {
        let b = body(send);
        assert!(
            b.contains("let (chat, own_window) = window_box(chat_id);"),
            "{send}"
        );
        assert!(b.contains(".own_window = own_window;"), "{send}");
        assert!(!b.contains("chat_id.to_string()"), "{send}");
    }
}

/// A moved draft is written at once, and every other view of either box is
/// told: a call's chat pane shows the main window's draft, and would save
/// its older copy over the one that came back.
#[test]
fn both_boxes_views_hear_of_a_move() {
    let b = body("move_draft");
    let moved = b.find("draft_boxes::move_draft(").expect("moved");
    let written = b.find("save_drafts(").expect("written");
    let left = b.find("draft_arrived(from.clone())").expect("the one left");
    let taken = b
        .find("draft_arrived(to.clone())")
        .expect("the one it is in");
    assert!(moved < written && written < left && left < taken);
    // Sealed, nothing moves: the box is the account's before.
    assert!(b.find("if drafts_sealed()").expect("the seal") < moved);
}
