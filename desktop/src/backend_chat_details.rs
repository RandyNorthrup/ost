use serde_json::Value;
use teams_cli::{api::messages::MessageView, calling::outgoing};

pub(in crate::backend) fn unresolved(name: &str) -> bool {
    name == teams_cli::i18n::tr_id("Unknown", "messaging:k7k6gmhup")
}

/// The peer's most recent usable byline, not simply the last person to speak.
/// Match the participant encoded in the direct chat ID before trusting a name.
pub(in crate::backend) fn from_timeline(
    chat: &str,
    owner: &str,
    messages: &[MessageView],
) -> Option<String> {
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
            && !name.is_empty()
            && !unresolved(name))
        .then(|| name.to_owned())
    })
}

pub(in crate::backend) fn fill_unresolved(rows: &mut [Value], chat: &str, title: &str) -> bool {
    let Some(row) = rows.iter_mut().find(|row| {
        row["id"] == chat && row["isGroup"] == false && row["name"].as_str().is_some_and(unresolved)
    }) else {
        return false;
    };
    row["name"] = Value::String(title.to_owned());
    true
}

/// Keep a verified title across relaunches without a separate name cache.
pub(in crate::backend) fn from_cache(
    client: &teams_cli::api::client::TeamsClient,
    chat: &str,
    title: &str,
) -> String {
    if !chat.ends_with("@unq.gbl.spaces") || !unresolved(title) {
        return title.to_owned();
    }
    let Some(owner) = client.self_mri() else {
        return title.to_owned();
    };
    crate::timeline_cache::load(chat, &owner)
        .and_then(|timeline| from_timeline(chat, &owner, &timeline))
        .unwrap_or_else(|| title.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
        let unknown = teams_cli::i18n::tr_id("Unknown", "messaging:k7k6gmhup");
        let mut rows = [json!({"id": CHAT, "isGroup": false, "name": unknown})];
        assert!(fill_unresolved(&mut rows, CHAT, "Other Person"));
        assert!(!fill_unresolved(&mut rows, CHAT, "Do not overwrite"));
        assert_eq!(rows[0]["name"], "Other Person");
    }
}
