//! Chat decisions and direct title recovery.

use std::collections::HashSet;
use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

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

impl super::chat::qobject::ChatBackend {
    pub(super) fn recover_direct_title(mut self: Pin<&mut Self>, chat: &str) {
        let Some(owner) = super::my_mri() else { return };
        let title = super::server_timelines()
            .lock()
            .unwrap()
            .get(chat)
            .and_then(|messages| from_timeline(chat, &owner, messages));
        let Some(title) = title else { return };
        if fill_unresolved(&mut self.as_mut().rust_mut().chats, chat, &title) {
            self.as_mut()
                .set_current_chat_name(QString::from(title.as_str()));
            self.publish_chats();
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str = "8:orgid:11111111-2222-3333-4444-555555555555";
    const PEER: &str = "8:orgid:aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    const CHAT: &str = "19:11111111-2222-3333-4444-555555555555_aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee@unq.gbl.spaces";

    fn message(sender_mri: &str, sender: &str) -> MessageView {
        MessageView {
            sender_mri: sender_mri.into(),
            sender: sender.into(),
            kind: "message".into(),
            ..Default::default()
        }
    }

    #[test]
    fn direct_chat_learns_the_verified_peer_even_if_you_spoke_last() {
        let timeline = [
            message(PEER, "Other Person"),
            MessageView {
                deleted: true,
                ..message(PEER, "Deleted")
            },
            message("8:orgid:unrelated", "Not a participant"),
            message(ME, "Your Name"),
        ];
        assert_eq!(
            from_timeline(CHAT, ME, &timeline).as_deref(),
            Some("Other Person")
        );
        assert_eq!(from_timeline(CHAT, ME, &timeline[1..]), None);
        assert_eq!(from_timeline(CHAT, PEER, &[message(PEER, "My Name")]), None);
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
}
