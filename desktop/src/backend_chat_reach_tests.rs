// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which threads `channel_action` sends a team's or channel's op for
//! (GitHub #614: a legacy team's `@thread.skype` thread).

use super::channel_action_reaches;
use crate::backend::{channel_keeps_tombstones, has_chat_row, typing_goes_to};
use serde_json::json;
use std::collections::HashSet;
use teams_cli::event_hub::ListChange;

/// The synthetic legacy team from GitHub #614.
const LEGACY: &str = "19:0123456789abcdef0123456789abcdef@thread.skype";
/// A legacy team's other channel.
const LEGACY_CHANNEL: &str = "19:fedcba9876543210fedcba9876543210@thread.skype";
/// A group chat with the same suffix, which no team lists.
const CHAT: &str = "19:00112233445566778899aabbccddeeff@thread.skype";

fn teams() -> serde_json::Value {
    json!([
        {"id": "0f0e0d0c-0b0a-0908-0706-050403020100", "name": "Old team", "thread_id": LEGACY,
         "channels": [{"id": LEGACY, "name": "General", "general": true},
                      {"id": LEGACY_CHANNEL, "name": "Plans"}]},
        {"id": "1f0e0d0c-0b0a-0908-0706-050403020100", "name": "New team",
         "thread_id": "19:abc@thread.tacv2",
         "channels": [{"id": "19:abc@thread.tacv2", "name": "General", "general": true}]}
    ])
}

#[test]
fn a_legacy_teams_hide_all_leave_and_general_hide_reach_the_service() {
    let t = teams();
    for op in ["hide-all", "team-leave", "hide", "show", "team-archive"] {
        assert!(
            channel_action_reaches(op, LEGACY, &t),
            "{op} on the legacy team"
        );
    }
    assert!(channel_action_reaches("hide", LEGACY_CHANNEL, &t));
}

#[test]
fn a_chat_with_the_legacy_suffix_isnt_a_team() {
    let t = teams();
    for op in ["hide-all", "team-leave", "hide"] {
        assert!(
            !channel_action_reaches(op, CHAT, &t),
            "{op} on a group chat"
        );
    }
    // Nor anything when the team list hasn't loaded.
    assert!(!channel_action_reaches("hide-all", LEGACY, &json!([])));
    assert!(!channel_action_reaches(
        "hide-all",
        LEGACY,
        &serde_json::Value::Null
    ));
}

#[test]
fn new_teams_and_all_teams_ops_are_unchanged() {
    let t = teams();
    assert!(channel_action_reaches(
        "hide-all",
        "19:abc@thread.tacv2",
        &t
    ));
    // A new team's thread needn't be listed yet (a team just made).
    assert!(channel_action_reaches(
        "hide-all",
        "19:new@thread.tacv2",
        &json!([])
    ));
    // Ops about all your teams or a chat's notifications carry no team thread.
    assert!(channel_action_reaches("create-team", "", &t));
    assert!(channel_action_reaches("chat-notify-mute", CHAT, &t));
    assert!(!channel_action_reaches("hide-all", "", &t));
}

/// Joining a team is about no thread of yours: each of its steps is sent,
/// looking a private team's up too (TASK-0797).
#[test]
fn joining_a_team_needs_no_thread() {
    for op in ["team-join-code", "team-join-info", "team-join"] {
        assert!(channel_action_reaches(op, "", &json!([])), "{op}");
    }
}

/// A group chat made in Skype has the same suffix (TASK-1317). Once the chat
/// list has named it, it has a row there, gets your typing, keeps no
/// tombstones, and a push of it that is shown at once reads no list; a team's
/// old channel stays a channel in all four.
#[test]
fn a_skype_group_the_list_names_is_treated_as_a_chat() {
    const GROUP: &str = "19:1317desktopgroup@thread.skype";
    const CHANNEL: &str = "19:1317desktopchannel@thread.skype";
    teams_cli::test_support::chat_list_names_skype_group(GROUP);
    let set = |id: &str| HashSet::from([id.to_string()]);
    let list_read = |id: &str| {
        let push = [(id.to_string(), ListChange::Message)];
        super::push_list_read(&push, &set(id), &set(id), &HashSet::new())
    };
    for (id, chat) in [
        (GROUP, true),
        (CHANNEL, false),
        ("19:a@thread.v2", true),
        ("19:a@thread.tacv2", false),
        ("48:calllogs", false),
    ] {
        assert_eq!(has_chat_row(id), chat, "{id}: a row");
    }
    for (id, chat) in [(GROUP, true), (CHANNEL, false)] {
        assert_eq!(typing_goes_to(id, 3), chat, "{id}: your typing");
        assert_eq!(
            channel_keeps_tombstones(id, false),
            !chat,
            "{id}: tombstones"
        );
        assert_eq!(list_read(id) == super::ListRead::None, chat, "{id}: a push");
    }
}
