//! The Chat domain's decisions, apart from its Qt glue (backend_chat.rs),
//! so they're unit-tested.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::{
    LOCALIZE_AT_ONCE, TeamsClient, api, in_conversation, localize_message, window_channel,
};
use teams_cli::api::scheduled::Scheduled;

// A window-only refresh supersedes window downloads but not the open chat's.
#[derive(Clone, Copy, Default)]
pub(super) struct ScheduledLoads {
    pub(super) chat: u64,
    pub(super) windows: u64,
}

impl ScheduledLoads {
    pub(super) fn publish(&mut self, chat: bool) -> Self {
        self.windows += 1;
        if chat {
            self.chat += 1;
        }
        *self
    }
}

pub(super) async fn scheduled_page() -> anyhow::Result<(TeamsClient, Value)> {
    let client = TeamsClient::new().await?;
    let page = api::drafts::page(&client).await?;
    Ok((client, page))
}

pub(super) fn displayed(conversation: &str, chat: Option<&str>, windows: &[String]) -> bool {
    chat.is_some_and(|id| in_conversation(conversation, id))
        || windows.iter().any(|key| {
            let channel = window_channel(key);
            channel.ends_with("@thread.tacv2") && in_conversation(conversation, channel)
        })
}

pub(super) fn scheduled_json(list: &[Scheduled], chat: Option<&str>, windows: &[String]) -> String {
    let shown: Vec<_> = list
        .iter()
        .filter(|s| displayed(&s.conversation, chat, windows))
        .collect();
    serde_json::to_string(&shown).unwrap_or_else(|_| "[]".into())
}

pub(super) async fn localize_scheduled(client: &TeamsClient, list: &mut [Scheduled]) {
    use futures::StreamExt;
    futures::stream::iter(list.iter_mut())
        .for_each_concurrent(LOCALIZE_AT_ONCE, |s| {
            localize_message(client, &mut s.message)
        })
        .await;
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localize_only_the_open_chat_and_channel_windows() {
        let windows = [
            "win:19:channel@thread.tacv2;messageid=1".into(),
            "win:chat".into(),
        ];
        assert!(displayed("chat", Some("chat"), &windows));
        assert!(displayed(
            "19:channel@thread.tacv2;messageid=1",
            None,
            &windows
        ));
        assert!(!displayed("chat", None, &windows));
        assert!(!displayed("chat2", Some("chat"), &windows));
    }

    #[test]
    fn window_refresh_keeps_the_chat_downloads_current() {
        let mut loads = ScheduledLoads::default();
        let first = loads.publish(true);
        let windows = loads.publish(false);
        assert_eq!(first.chat, windows.chat);
        assert_ne!(first.windows, windows.windows);
        assert_ne!(first.chat, loads.publish(true).chat);
    }

    #[tokio::test]
    async fn scheduled_inline_picture_gets_a_local_path() {
        use teams_cli::test_support::{ME_OID, MockServer, Reply};

        let server = MockServer::start();
        let client = server.sign_in();
        let id = format!("0-wus-d1-{}", uuid::Uuid::new_v4().simple());
        let url = format!("https://us-api.asm.skype.com/v1/objects/{id}/views/imgo");
        let png = b"\x89PNG\r\n\x1a\n-scheduled";
        server.on("GET", &url, move |_| {
            Reply::bytes(200, "image/png", png.to_vec())
        });
        let me = format!("8:orgid:{ME_OID}");
        let page = json!({"drafts": [{
            "id": "1794321304556", "draftType": "ScheduledDraft",
            "innerThreadId": "19:c@thread.v2", "draftDetails": {"sendAt": "1794326400000"},
            "messagetype": "RichText/Html", "from": format!("https://x/contacts/{me}"),
            "content": format!(r#"<p><img src="{url}" itemtype="http://schema.skype.com/AMSImage" width="320" height="180" alt="image" itemid="{id}"></p>"#)
        }]});
        let mut list = api::scheduled::scheduled_from(&page, &me, "Me");
        assert!(list[0].message.images[0].local_path.is_empty());
        localize_scheduled(&client, &mut list).await;
        let local = &list[0].message.images[0].local_path;
        let path = local.strip_prefix("file://").unwrap();
        assert!(path.ends_with(&id));
        let bytes = std::fs::read(path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(bytes.as_slice(), png);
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
