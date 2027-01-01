// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which box a draft is in (TASK-1112). One unsent message lives in one box:
//! a chat open in a window of its own (the chat menu's Open in new window)
//! has two, that window's and the main window's, and each keeps a draft of
//! its own. The main window's is kept under the chat's id, as ever; the
//! window's under "{chat};window" ([`window_key`]). What names the chat or
//! goes to Teams takes the chat out of a key ([`draft_chat`]).
//!
//! Teams keeps one draft for a chat, whichever box wrote it, and shows it in
//! both; so the same message can be sent twice there. OST doesn't, on
//! purpose. The one draft Teams' service takes for a chat is the main
//! window's, or the window's while the main window has none ([`roams_key`]).

use super::{Draft, HashMap, chat::post_fields_only};

/// What the key of a draft in a chat's own window ends with.
const WINDOW: &str = ";window";

/// The key of the draft in `chat`'s own window.
pub(super) fn window_key(chat: &str) -> String {
    format!("{chat}{WINDOW}")
}

/// Whether `key` is a draft's in a chat's own window.
pub(super) fn is_window_key(key: &str) -> bool {
    key.strip_suffix(WINDOW).is_some_and(|c| !c.is_empty())
}

/// The chat (or a channel post's reply key) the draft `key` is written to.
pub(super) fn draft_chat(key: &str) -> &str {
    if is_window_key(key) {
        &key[..key.len() - WINDOW.len()]
    } else {
        key
    }
}

/// The boxes a message to `chat` that didn't go is offered to, by their
/// drafts' keys, first to last: the one it was sent from (`own_window`: the
/// chat's own window), then the main window's. A message of the main
/// window's is never put in the other one.
pub(super) fn offered_keys(chat: &str, own_window: bool) -> Vec<String> {
    let main = chat.to_string();
    if own_window {
        vec![window_key(chat), main]
    } else {
        vec![main]
    }
}

/// Whether the draft `key` of `all` has something in it for Teams.
fn written(all: &HashMap<String, Draft>, key: &str) -> bool {
    all.get(key).is_some_and(|d| !post_fields_only(d))
}

/// The key of the draft Teams has for the chat of `key`: the main window's,
/// or its own window's while the main window has none.
pub(super) fn roams_key(all: &HashMap<String, Draft>, key: &str) -> String {
    let chat = draft_chat(key);
    let window = window_key(chat);
    if !written(all, chat) && written(all, &window) {
        window
    } else {
        chat.to_string()
    }
}

/// The draft to save at Teams now that the one of `key` changed: its key,
/// with the chat's place there ([`Draft::roam`]) in it and in no other. None
/// for a window's while the main window's is the one there.
///
/// A place that was the other draft's is there with that one's text, so this
/// one counts as changed since: a list read before it is saved never puts
/// the other's text, sent perhaps, in its box.
pub(super) fn to_roam(all: &mut HashMap<String, Draft>, key: &str) -> Option<String> {
    let at = roams_key(all, key);
    if is_window_key(key) && !is_window_key(&at) && written(all, &at) {
        return None;
    }
    let other = if is_window_key(&at) {
        draft_chat(&at).to_string()
    } else {
        window_key(&at)
    };
    let place = all.get_mut(&other).and_then(|d| d.roam.take());
    if let Some(d) = all.get_mut(&at)
        && d.roam.is_none()
    {
        d.roam = place.map(|r| super::RoamState { synced: 0, ..r });
    }
    Some(at)
}

/// The draft `from` moved whole to `to`, the same chat's other box: only
/// where that has none, so nothing is written over. Whether it moved.
pub(super) fn move_draft(all: &mut HashMap<String, Draft>, from: &str, to: &str) -> bool {
    if from == to || draft_chat(from) != draft_chat(to) || all.contains_key(to) {
        return false;
    }
    match all.remove(from) {
        Some(d) => {
            all.insert(to.to_string(), d);
            true
        }
        None => false,
    }
}

/// The drafts just read: a start opens no chat's own window, so a draft left
/// in one is the main window's again, where that has none for the chat. Else
/// it stays the window's, with its own row in Drafts, and is there when the
/// window opens. One whose window is `open` (the same account signed in
/// again while OST runs) is still in that window's box.
pub(super) fn windows_at_start(all: &mut HashMap<String, Draft>, open: impl Fn(&str) -> bool) {
    let left: Vec<String> = all.keys().filter(|k| is_window_key(k)).cloned().collect();
    for key in left {
        let chat = draft_chat(&key).to_string();
        if !open(&chat) {
            move_draft(all, &key, &chat);
        }
    }
}

#[cfg(test)]
#[path = "backend_draft_boxes_tests.rs"]
mod tests;
