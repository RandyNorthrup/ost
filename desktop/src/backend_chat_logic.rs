// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Chat domain's decisions, apart from its Qt glue (backend_chat.rs),
//! so they're unit-tested.

use std::collections::HashSet;

use serde_json::{Value, json};
use teams_cli::{api::messages::MessageView, calling::outgoing};

/// The next message's delivery option as Teams sends it: "high" or
/// "urgent", anything else none ("").
pub(crate) fn delivery_option(asked: &str) -> String {
    if asked == "high" || asked == "urgent" {
        asked.to_string()
    } else {
        String::new()
    }
}

/// Every channel's id in the teams list (`teamsJson`: [{channels: [{id}]}]).
pub(crate) fn team_channel_ids(teams: &Value) -> HashSet<String> {
    teams
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|t| t["channels"].as_array().into_iter().flatten())
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect()
}

/// Modern channel IDs stand on their own; only legacy IDs need the teams list.
pub(crate) fn is_channel_conversation(id: &str, teams: impl FnOnce() -> Value) -> bool {
    id.ends_with("@thread.tacv2")
        || (id.ends_with("@thread.skype") && team_channel_ids(&teams()).contains(id))
}

/// A post's other channels as the composer chose them: channels only (a
/// legacy `@thread.skype` one when the teams list names it), not the
/// post's own.
pub(crate) fn cross_post_targets(chosen: Vec<String>, origin: &str, teams: &Value) -> Vec<String> {
    chosen
        .into_iter()
        .filter(|c| c != origin && is_channel_conversation(c, || teams.clone()))
        .collect()
}

/// The unread conversations, with the channels the teams list marks unread
/// added (each once, after the others).
pub(crate) fn with_unread_channels(mut unread: Vec<String>, teams: &Value) -> Vec<String> {
    for t in teams.as_array().into_iter().flatten() {
        for c in t["channels"].as_array().into_iter().flatten() {
            if c["unread"] == json!(true)
                && let Some(id) = c["id"].as_str()
                && !unread.iter().any(|u| u == id)
            {
                unread.push(id.to_string());
            }
        }
    }
    unread
}

/// The communities shown unread (`communitiesJson`: [{id, unread}]).
pub(crate) fn unread_community_ids(communities: &[Value]) -> Vec<String> {
    communities
        .iter()
        .filter(|c| c["unread"] == json!(true))
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect()
}

/// Mark these channels read in the teams list; whether any changed.
pub(crate) fn clear_channel_unread(teams: &mut Value, ids: &[String]) -> bool {
    let mut changed = false;
    for t in teams.as_array_mut().into_iter().flatten() {
        for c in t["channels"].as_array_mut().into_iter().flatten() {
            if c["unread"] == json!(true)
                && c["id"]
                    .as_str()
                    .is_some_and(|id| ids.iter().any(|i| i == id))
            {
                c["unread"] = json!(false);
                changed = true;
            }
        }
    }
    changed
}

pub(super) fn call_chat_name(chats: &[Value], id: &str) -> Option<String> {
    let row = chats.iter().find(|c| c["id"].as_str() == Some(id))?;
    row.get("name")
        .or_else(|| row.get("title"))?
        .as_str()
        .map(str::to_owned)
}

/// The peer's most recent usable byline, not simply the last person to speak.
/// Match the participant encoded in the direct chat ID before trusting a name.
pub(super) fn from_timeline(chat: &str, owner: &str, messages: &[MessageView]) -> Option<String> {
    let oid = teams_cli::identity::work_object_id(owner)?;
    let peer = outgoing::callee_mri_for_chat(chat, oid)?;
    if peer.eq_ignore_ascii_case(owner) {
        return None;
    }
    messages.iter().rev().find_map(|m| {
        let name = m.sender.trim();
        (!m.deleted
            && !m.mine
            && m.kind == "message"
            && m.sender_mri.eq_ignore_ascii_case(&peer)
            && !name.is_empty())
        .then(|| name.to_owned())
    })
}

pub(super) fn fill_unresolved(rows: &mut [Value], chat: &str, title: &str) -> bool {
    let Some(row) = rows
        .iter_mut()
        .find(|row| row["id"] == chat && row["isGroup"] == false && row["nameUnresolved"] == true)
    else {
        return false;
    };
    row["name"] = Value::String(title.to_owned());
    row["nameUnresolved"] = Value::Bool(false);
    true
}

/// Read cached timelines in one blocking job, never on a Tokio worker.
pub(super) async fn recover_cached_titles(
    mut chats: Vec<teams_cli::api::ChatInfo>,
    owner: Option<String>,
) -> Result<Vec<teams_cli::api::ChatInfo>, tokio::task::JoinError> {
    let Some(owner) = owner else { return Ok(chats) };
    tokio::task::spawn_blocking(move || {
        for chat in chats.iter_mut().filter(|c| c.name_unresolved) {
            if let Some(title) = crate::timeline_cache::load(&chat.id, &owner)
                .and_then(|timeline| from_timeline(&chat.id, &owner, &timeline))
            {
                chat.name = title;
                chat.name_unresolved = false;
            }
        }
        chats
    })
    .await
}

/// When a message (as the chat service lists it) arrived: its arrival
/// time, or else when it was written.
pub(crate) fn message_time(msg: &Value) -> Option<&str> {
    msg["originalarrivaltime"]
        .as_str()
        .or_else(|| msg["composetime"].as_str())
        .filter(|t| !t.is_empty())
}

/// `message_time` in ms since the epoch, `i64::MIN` for none: the newest
/// of several messages has the largest.
pub(crate) fn message_ms(msg: &Value) -> i64 {
    message_time(msg)
        .and_then(teams_cli::clock::parse_instant)
        .map_or(i64::MIN, teams_cli::clock::millis)
}

/// A new message a push carried whole (`msg`, as the chat service lists
/// it) applied to its chat's row in the chat list (`chats`, as
/// `load_overview` makes it): the row's time, sender and preview become
/// the message's, and the row moves up above every row with older
/// activity (under your own notes row), as Teams updates its list from
/// the message without reading the list again (TASK-0492.01). Whether
/// the row is now up to date: false when the chat has no row the list
/// shows as it is (none, your notes, hidden, unlisted or empty, which a
/// read of the list settles), or the message has no time. A message
/// older than the row's own changes nothing.
/// A chat you opened or made in this sign-in is listed from now on, though
/// nothing's been said in it (TASK-0890): Teams lists a chat it fetched for
/// you. True if its row changed.
pub(crate) fn list_opened_chat(chats: &mut [Value], id: &str) -> bool {
    match chats.iter_mut().find(|c| c["id"].as_str() == Some(id)) {
        Some(row) if row["noLastMessage"].as_bool() == Some(true) => {
            row["noLastMessage"] = json!(false);
            true
        }
        _ => false,
    }
}

pub(crate) fn apply_pushed_message(chats: &mut Vec<Value>, id: &str, msg: &Value) -> bool {
    let Some(i) = chats.iter().position(|c| c["id"].as_str() == Some(id)) else {
        return false;
    };
    let row = &chats[i];
    let flag = |k: &str| row[k].as_bool().unwrap_or(false);
    if id == "48:notes" || flag("hidden") || flag("unlisted") || flag("empty") {
        return false;
    }
    let Some(time) = message_time(msg) else {
        return false;
    };
    let ms = |t: &str| teams_cli::clock::parse_instant(t).map(teams_cli::clock::millis);
    if let (Some(old), Some(new)) = (row["time"].as_str().and_then(ms), ms(time))
        && new <= old
    {
        return true;
    }
    let (preview, system) = teams_cli::api::row_preview(
        msg["content"].as_str().unwrap_or_default(),
        msg["messagetype"].as_str().unwrap_or_default(),
        msg.get("properties"),
    );
    let new = ms(time);
    // What the list is ordered by (`activity`, as the overview made it;
    // else the last message's time).
    let activity = |c: &Value| {
        c["activity"]
            .as_i64()
            .or_else(|| c["time"].as_str().and_then(ms))
    };
    let mut row = chats.remove(i);
    if let Some(n) = new {
        row["activity"] = json!(activity(&row).map_or(n, |a| a.max(n)));
    }
    row["time"] = json!(time);
    // (It has a last message now: listed, as in Teams; TASK-0890.)
    row["noLastMessage"] = json!(false);
    row["sender"] = json!(msg["imdisplayname"].as_str());
    row["preview"] = json!(preview);
    row["previewSystem"] = json!(system);
    // Above the first row with no later activity than the row's own now
    // (the list is newest first), so several chats updated by one push
    // keep their messages' order, and a chat you joined after the message
    // keeps its place.
    let top = usize::from(chats.first().is_some_and(|c| c["id"] == "48:notes"));
    let key = activity(&row);
    let newer = |c: &Value| key.is_some_and(|k| activity(c).is_some_and(|t| t > k));
    let at = top + chats.iter().skip(top).take_while(|c| newer(c)).count();
    chats.insert(at.min(chats.len()), row);
    true
}

/// Where a card's messageBack display text goes: a channel post's card
/// answers in the post's thread (`<channel>;messageid=<post>`), any other
/// card in its own conversation.
pub(crate) fn display_message_conversation(thread: &str, reply_root: &str) -> String {
    if thread.ends_with("@thread.tacv2")
        && !reply_root.is_empty()
        && reply_root.bytes().all(|b| b.is_ascii_digit())
    {
        format!("{thread};messageid={reply_root}")
    } else {
        thread.to_string()
    }
}

/// Pushed edits, deletes and reactions (`changes`) applied to the chat
/// list's rows (`chats`) as a read of the list would show them (TASK-0882):
/// a reaction, or a change to a message older than its row's newest,
/// changes nothing a row shows; an edit of the row's newest message changes
/// its preview (`row_preview`, as the list makes it from its last message).
/// Returns whether a row changed, and the chats whose rows a change can't
/// settle, which read the list: no row the list shows as it is (none, your
/// notes, hidden, unlisted or empty), a delete of the newest message (what
/// the row shows then is the service's), or a message newer than the row's
/// or without a time.
pub(crate) fn settle_message_changes(
    chats: &mut [Value],
    changes: &[teams_cli::event_hub::MessageChange],
) -> (bool, HashSet<String>) {
    use teams_cli::event_hub::MessageChangeKind;
    let ms = |t: &str| teams_cli::clock::parse_instant(t).map(teams_cli::clock::millis);
    let mut changed = false;
    let mut unsettled = HashSet::new();
    for c in changes {
        let id = c.conversation_id.as_str();
        let row = chats.iter_mut().find(|r| r["id"].as_str() == Some(id));
        let Some(row) = row.filter(|r| {
            let flag = |k: &str| r[k].as_bool().unwrap_or(false);
            id != "48:notes" && !flag("hidden") && !flag("unlisted") && !flag("empty")
        }) else {
            unsettled.insert(id.to_string());
            continue;
        };
        if c.kind == MessageChangeKind::Reaction {
            continue;
        }
        let newest = row["time"].as_str().and_then(ms);
        let this = message_time(&c.message).and_then(ms);
        match (this, newest) {
            (Some(m), Some(n)) if m < n => {}
            (Some(m), Some(n)) if m == n && c.kind == MessageChangeKind::Edit => {
                let (preview, system) = teams_cli::api::row_preview(
                    c.message["content"].as_str().unwrap_or_default(),
                    c.message["messagetype"].as_str().unwrap_or_default(),
                    c.message.get("properties"),
                );
                if row["preview"] != json!(preview) || row["previewSystem"] != json!(system) {
                    row["preview"] = json!(preview);
                    row["previewSystem"] = json!(system);
                    changed = true;
                }
            }
            _ => {
                unsettled.insert(id.to_string());
            }
        }
    }
    (changed, unsettled)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str = "8:orgid:11111111-2222-3333-4444-555555555555";
    const PEER: &str = "8:orgid:aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    const CHAT: &str = "19:11111111-2222-3333-4444-555555555555_aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee@unq.gbl.spaces";

    #[test]
    fn direct_chat_learns_the_verified_peer_even_if_you_spoke_last() {
        let msg = |mri: &str, name: &str| MessageView {
            sender_mri: mri.into(),
            sender: name.into(),
            kind: "message".into(),
            ..Default::default()
        };
        let mut deleted = msg(PEER, "Deleted");
        deleted.deleted = true;
        let timeline = [
            msg(PEER, "Other Person"),
            deleted,
            msg("8:orgid:unrelated", "Not a participant"),
            msg(ME, "Your Name"),
        ];
        let name = from_timeline(CHAT, ME, &timeline);
        assert_eq!(name.as_deref(), Some("Other Person"));
        assert_eq!(from_timeline(CHAT, ME, &timeline[1..]), None);
        assert_eq!(from_timeline(CHAT, PEER, &timeline[..1]), None);
        assert_eq!(from_timeline("19:group@thread.v2", ME, &timeline), None);
    }

    #[test]
    fn a_recovered_name_only_replaces_an_unresolved_direct_chat_title() {
        let mut rows = [json!({
            "id": CHAT, "isGroup": false, "name": "Placeholder", "nameUnresolved": true
        })];
        assert!(fill_unresolved(&mut rows, CHAT, "Other Person"));
        assert_eq!(rows[0]["nameUnresolved"], false);
        assert!(!fill_unresolved(&mut rows, CHAT, "Do not overwrite"));
        assert_eq!(rows[0]["name"], "Other Person");
        rows[0]["name"] = json!("Unknown");
        assert!(!fill_unresolved(&mut rows, CHAT, "Do not overwrite"));
    }

    // TASK-0890: every RSVP word the app's QML and the harness's meeting
    // check send is one api::calendar::respond takes (the check sent
    // "decline" and was refused: the live run of 2026-12-19).
    #[test]
    fn the_qml_sends_only_rsvp_words_respond_takes() {
        let taken = teams_cli::api::calendar::RSVP_RESPONSES;
        let mut seen = Vec::new();
        for (name, qml) in [
            ("ChatKeysTest.qml", include_str!("../qml/ChatKeysTest.qml")),
            ("CalendarView.qml", include_str!("../qml/CalendarView.qml")),
        ] {
            // (A respond request's literal word: only on its own lines; an
            // event's `response` field elsewhere is another thing.)
            for line in qml
                .lines()
                .filter(|l| l.contains("calendarAction(\"respond\""))
            {
                for part in line.split("response: \"").skip(1) {
                    let w: String = part.chars().take_while(|c| *c != '"').collect();
                    seen.push((name, "respond response: ".to_string(), w));
                }
            }
            // (The RSVP menu's actions.)
            for part in qml.split("act: \"rsvp:").skip(1) {
                let w: String = part.chars().take_while(|c| *c != '"').collect();
                seen.push((name, "act: rsvp:".to_string(), w));
            }
            if let Some(map) = qml
                .split("rsvpWords: ({")
                .nth(1)
                .and_then(|m| m.split("})").next())
            {
                for pair in map.split(',') {
                    if let Some(w) = pair.split('"').nth(1) {
                        seen.push((name, "rsvpWords".to_string(), w.to_string()));
                    }
                }
            }
        }
        assert!(seen.len() >= 8, "{seen:?}");
        for (name, marker, w) in &seen {
            assert!(
                taken.contains(&w.as_str()),
                "{name}: {marker}{w} isn't one of {taken:?}"
            );
        }
    }

    // TASK-0890: a chat with no last message (left out, as Teams' list rule)
    // is listed once you open it, and once a message comes in it.
    #[test]
    fn an_empty_chat_is_listed_once_opened_or_a_message_comes() {
        let row = |id: &str| json!({"id": id, "name": id, "noLastMessage": true, "time": ""});
        let mut chats = vec![row("19:a@thread.v2"), row("19:b@thread.v2")];
        assert!(list_opened_chat(&mut chats, "19:a@thread.v2"));
        assert_eq!(chats[0]["noLastMessage"], json!(false));
        // Once only; and a chat not in the list changes nothing.
        assert!(!list_opened_chat(&mut chats, "19:a@thread.v2"));
        assert!(!list_opened_chat(&mut chats, "19:none@thread.v2"));
        // A message pushed in the other: listed.
        let msg = json!({"originalarrivaltime": "2026-12-18T10:00:00Z", "content": "<p>hi</p>",
                         "messagetype": "RichText/Html", "imdisplayname": "Flow Colleague"});
        assert!(apply_pushed_message(&mut chats, "19:b@thread.v2", &msg));
        let b = chats.iter().find(|c| c["id"] == "19:b@thread.v2").unwrap();
        assert_eq!(b["noLastMessage"], json!(false));
    }

    fn teams() -> Value {
        json!([
            {"name": "A", "channels": [
                {"id": "19:a1", "unread": true},
                {"id": "19:a2", "unread": false}
            ]},
            {"name": "B", "channels": [{"id": "19:b1", "unread": true}]},
            {"name": "C"}
        ])
    }

    #[test]
    fn delivery_option_is_high_urgent_or_none() {
        assert_eq!(delivery_option("high"), "high");
        assert_eq!(delivery_option("urgent"), "urgent");
        assert_eq!(delivery_option("normal"), "");
        assert_eq!(delivery_option(""), "");
        assert_eq!(delivery_option("HIGH"), "");
    }

    #[test]
    fn channel_ids_cover_every_team() {
        let ids = team_channel_ids(&teams());
        assert_eq!(ids.len(), 3);
        assert!(ids.contains("19:a2") && ids.contains("19:b1"));
        assert!(team_channel_ids(&json!({})).is_empty());
    }

    #[test]
    fn classifies_channel_conversations() {
        let teams = json!([{"channels": [
            {"id": "19:listed@thread.skype"},
            {"id": "19:chat@thread.v2"}
        ]}]);
        for (id, expected) in [
            ("19:listed@thread.skype", true),
            ("19:unlisted@thread.skype", false),
            ("19:modern@thread.tacv2", true),
            ("19:chat@thread.v2", false),
        ] {
            assert_eq!(
                is_channel_conversation(id, || teams.clone()),
                expected,
                "{id}"
            );
        }
    }

    #[test]
    fn cross_posts_go_to_listed_channels_but_not_the_origin() {
        let teams = json!([{"channels": [{"id": "19:listed@thread.skype"}]}]);
        let chosen = [
            "19:origin@thread.tacv2",
            "19:listed@thread.skype",
            "19:unlisted@thread.skype",
            "19:modern@thread.tacv2",
        ];
        assert_eq!(
            cross_post_targets(
                chosen.map(String::from).to_vec(),
                "19:origin@thread.tacv2",
                &teams
            ),
            ["19:listed@thread.skype", "19:modern@thread.tacv2"]
        );
    }

    #[test]
    fn unread_channels_are_added_once() {
        let got = with_unread_channels(vec!["19:chat".into(), "19:b1".into()], &teams());
        assert_eq!(got, ["19:chat", "19:b1", "19:a1"]);
        assert_eq!(
            with_unread_channels(Vec::new(), &Value::Null),
            Vec::<String>::new()
        );
    }

    #[test]
    fn unread_communities_only() {
        let c = [
            json!({"id": "19:x@EngageCommunity", "unread": true}),
            json!({"id": "19:y@EngageCommunity", "unread": false}),
            json!({"unread": true}),
        ];
        assert_eq!(unread_community_ids(&c), ["19:x@EngageCommunity"]);
    }

    #[test]
    fn clearing_marks_only_the_asked_channels() {
        let mut t = teams();
        assert!(clear_channel_unread(&mut t, &["19:a1".into()]));
        assert_eq!(t[0]["channels"][0]["unread"], json!(false));
        assert_eq!(t[1]["channels"][0]["unread"], json!(true));
        // Already read, or not a channel: nothing changes.
        assert!(!clear_channel_unread(
            &mut t,
            &["19:a1".into(), "19:chat".into()]
        ));
    }

    fn rows() -> Vec<Value> {
        vec![
            json!({"id": "48:notes", "time": "2026-12-13T10:00:00.000Z"}),
            json!({"id": "19:a", "time": "2026-12-13T16:00:00.000Z", "sender": "A", "preview": "old a"}),
            json!({"id": "19:b", "time": "2026-12-13T15:00:00.000Z", "sender": "B", "preview": "old b"}),
            json!({"id": "19:h", "time": "2026-12-13T14:00:00.000Z", "hidden": true}),
            json!({"id": "19:e", "empty": true}),
        ]
    }

    fn message(time: &str, text: &str) -> Value {
        json!({"originalarrivaltime": time, "imdisplayname": "OST Test 3",
               "messagetype": "Text", "content": text})
    }

    /// A pushed message updates its chat's row and moves it to the top,
    /// under your notes, as Teams does without reading the list again.
    #[test]
    fn a_pushed_message_updates_its_row() {
        let mut chats = rows();
        assert!(apply_pushed_message(
            &mut chats,
            "19:b",
            &message("2026-12-13T17:00:22.123Z", "hello")
        ));
        let ids: Vec<_> = chats.iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["48:notes", "19:b", "19:a", "19:h", "19:e"]);
        assert_eq!(chats[1]["time"], "2026-12-13T17:00:22.123Z");
        assert_eq!(chats[1]["sender"], "OST Test 3");
        assert_eq!(chats[1]["preview"], "hello");
        assert_eq!(chats[1]["previewSystem"], false);
        // The row keeps its other fields.
        assert_eq!(chats[2]["preview"], "old a");
    }

    /// TASK-0882: pushed edits, deletes and reactions settle rows without
    /// a read of the list where the push says what the row shows.
    #[test]
    fn pushed_edits_reactions_and_deletes_settle_rows() {
        use teams_cli::event_hub::{MessageChange, MessageChangeKind as K};
        let change = |id: &str, kind: K, time: &str, text: &str| MessageChange {
            conversation_id: id.into(),
            kind,
            message: message(time, text),
        };
        let newest = "2026-12-13T16:00:00.000Z";
        let older = "2026-12-13T15:59:00.000Z";
        let mut chats = rows();
        // A reaction anywhere, an edit or a delete of an older message:
        // nothing changes, nothing to read.
        let (changed, unsettled) = settle_message_changes(
            &mut chats,
            &[
                change("19:a", K::Reaction, newest, "old a"),
                change("19:a", K::Edit, older, "older, edited"),
                change("19:a", K::Delete, older, ""),
            ],
        );
        assert!(!changed && unsettled.is_empty());
        assert_eq!(chats, rows());
        // An edit of the newest message: its preview, as the list makes it.
        let (changed, unsettled) =
            settle_message_changes(&mut chats, &[change("19:a", K::Edit, newest, "a, edited")]);
        assert!(changed && unsettled.is_empty());
        assert_eq!(chats[1]["preview"], "a, edited");
        assert_eq!(chats[1]["time"], newest);
        assert_eq!(chats[1]["sender"], "A");
        // What the push doesn't settle reads the list: a delete of the
        // newest message, a message newer than the row's, a hidden row, a
        // chat with no row.
        let (_, unsettled) = settle_message_changes(
            &mut chats,
            &[
                change("19:a", K::Delete, newest, ""),
                change("19:b", K::Edit, "2026-12-13T15:30:00.000Z", "newer"),
                change("19:h", K::Reaction, older, "x"),
                change("19:none", K::Reaction, older, "x"),
            ],
        );
        let mut unsettled: Vec<_> = unsettled.into_iter().collect();
        unsettled.sort();
        assert_eq!(unsettled, ["19:a", "19:b", "19:h", "19:none"]);
    }

    /// Two chats updated by one push, the older message applied last,
    /// keep their messages' order: the row goes under newer ones.
    #[test]
    fn a_pushed_row_goes_under_newer_rows() {
        let mut chats = rows();
        assert!(apply_pushed_message(
            &mut chats,
            "19:a",
            &message("2026-12-13T17:02:00Z", "a again")
        ));
        assert!(apply_pushed_message(
            &mut chats,
            "19:b",
            &message("2026-12-13T17:01:00Z", "b")
        ));
        let ids: Vec<_> = chats.iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["48:notes", "19:a", "19:b", "19:h", "19:e"]);
    }

    /// The list is ordered by activity (a chat joined at 17:02 whose last
    /// message is older lists above a 17:01 message): a pushed row goes in
    /// by it, and takes its message's time as its activity.
    #[test]
    fn a_pushed_row_goes_in_by_activity() {
        let at = |t: &str| teams_cli::clock::millis(teams_cli::clock::parse_instant(t).unwrap());
        let mut chats = vec![
            json!({"id": "48:notes"}),
            json!({"id": "19:joined", "time": "2026-12-13T10:00:00Z",
                   "activity": at("2026-12-13T17:02:00Z")}),
            json!({"id": "19:a", "time": "2026-12-13T17:01:00Z",
                   "activity": at("2026-12-13T17:01:00Z")}),
            json!({"id": "19:b", "time": "2026-12-13T15:00:00Z",
                   "activity": at("2026-12-13T15:00:00Z")}),
        ];
        assert!(apply_pushed_message(
            &mut chats,
            "19:b",
            &message("2026-12-13T17:00:00Z", "b")
        ));
        let ids: Vec<_> = chats.iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["48:notes", "19:joined", "19:a", "19:b"]);
        assert_eq!(chats[3]["activity"], at("2026-12-13T17:00:00Z"));
        // A message older than your joining: the chat keeps its activity
        // and its place.
        assert!(apply_pushed_message(
            &mut chats,
            "19:joined",
            &message("2026-12-13T16:59:00Z", "joined")
        ));
        let ids: Vec<_> = chats.iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["48:notes", "19:joined", "19:a", "19:b"]);
        assert_eq!(chats[1]["activity"], at("2026-12-13T17:02:00Z"));
        assert_eq!(chats[1]["preview"], "joined");
        assert!(apply_pushed_message(
            &mut chats,
            "19:b",
            &message("2026-12-13T17:03:00Z", "b again")
        ));
        assert_eq!(chats[1]["id"], "19:b");
    }

    /// A message with only the time it was written still has a time, and
    /// the newest of several is the one with the latest.
    #[test]
    fn a_message_time_falls_back_to_when_it_was_written() {
        let composed = json!({"composetime": "2026-12-13T17:03:00Z"});
        let arrived = message("2026-12-13T17:02:00Z", "x");
        assert_eq!(message_time(&composed), Some("2026-12-13T17:03:00Z"));
        assert!(message_ms(&composed) > message_ms(&arrived));
        assert_eq!(message_ms(&json!({"composetime": ""})), i64::MIN);
        let both = [arrived, composed];
        let newest = both.iter().max_by_key(|m| message_ms(m)).unwrap();
        assert_eq!(newest["composetime"], "2026-12-13T17:03:00Z");
    }

    /// A long message is cut as the list cuts it.
    #[test]
    fn a_pushed_preview_is_cut_as_the_list_cuts_it() {
        let mut chats = rows();
        let long = "x".repeat(100);
        assert!(apply_pushed_message(
            &mut chats,
            "19:a",
            &message("2026-12-13T17:00:00Z", &long)
        ));
        assert_eq!(chats[1]["preview"], format!("{}...", "x".repeat(77)));
    }

    /// Rows a read of the list settles (hidden, empty, your notes, none)
    /// and messages with no time aren't applied; an older message leaves
    /// the row as it is but needs no read either.
    #[test]
    fn what_a_push_leaves_to_a_read_of_the_list() {
        let mut chats = rows();
        let m = message("2026-12-13T17:00:00Z", "x");
        for id in ["19:h", "19:e", "48:notes", "19:new"] {
            assert!(!apply_pushed_message(&mut chats, id, &m), "{id}");
        }
        assert!(!apply_pushed_message(
            &mut chats,
            "19:a",
            &json!({"content": "no time"})
        ));
        assert_eq!(chats, rows());
        assert!(apply_pushed_message(
            &mut chats,
            "19:a",
            &message("2026-12-13T15:59:00Z", "older")
        ));
        assert_eq!(chats, rows());
    }

    #[test]
    fn a_post_cards_display_text_answers_in_the_posts_thread() {
        let channel = "19:c@thread.tacv2";
        assert_eq!(
            display_message_conversation(channel, "1700000000123"),
            "19:c@thread.tacv2;messageid=1700000000123"
        );
        // A chat's card, or no post: its own conversation.
        assert_eq!(display_message_conversation(channel, ""), channel);
        assert_eq!(
            display_message_conversation("19:chat@thread.v2", "1700000000123"),
            "19:chat@thread.v2"
        );
        // (Only a post id: nothing else is put into the conversation id.)
        assert_eq!(display_message_conversation(channel, "1;x"), channel);
    }
}
