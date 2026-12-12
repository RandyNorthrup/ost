use super::*;
use serde_json::Value;
use teams_cli::api::messages::MessageView;

impl qobject::ChatBackend {
    pub(super) fn recover_preview(mut self: Pin<&mut Self>, chat: &str) {
        if chat.starts_with("48:") {
            return;
        }
        let updated = {
            let timelines = server_timelines().lock().unwrap();
            let Some(messages) = timelines.get(chat) else {
                return;
            };
            self.as_mut()
                .rust_mut()
                .chats
                .iter_mut()
                .find(|row| row["id"] == chat)
                .is_some_and(|row| fill_preview(row, messages))
        };
        if updated {
            self.publish_chats();
        }
    }
}

/// Do not replace intentional system previews or show deleted messages.
fn preview_missing(row: &Value) -> bool {
    row["previewSystem"] != true && row["preview"].as_str().is_none_or(|s| s.trim().is_empty())
}

fn fill_preview(row: &mut Value, messages: &[MessageView]) -> bool {
    if !preview_missing(row) {
        return false;
    }
    let Some(m) = messages
        .iter()
        .rev()
        .find(|m| m.kind == "message" && !m.deleted && !m.text.trim().is_empty())
    else {
        return false;
    };
    row["preview"] = Value::String(m.text.chars().take(80).collect());
    row["sender"] = Value::String(m.sender.clone());
    row["time"] = Value::String(m.time.clone());
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ME: &str = "8:orgid:11111111-2222-3333-4444-555555555555";
    const PEER: &str = "8:orgid:aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

    fn message(sender_mri: &str, sender: &str) -> MessageView {
        MessageView {
            sender_mri: sender_mri.into(),
            sender: sender.into(),
            kind: "message".into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_missing_preview_uses_the_last_visible_message_and_its_timestamp() {
        let history = [
            MessageView {
                text: "Previous message".into(),
                time: "earlier".into(),
                ..message(PEER, "Peer")
            },
            MessageView {
                deleted: true,
                text: "Never display deleted text".into(),
                ..message(ME, "You")
            },
        ];
        let mut row = json!({"preview": null, "time": "later"});
        assert!(fill_preview(&mut row, &history));
        assert_eq!(row["preview"], "Previous message");
        assert_eq!(row["sender"], "Peer");
        assert_eq!(row["time"], "earlier");
        assert!(!fill_preview(&mut row, &history));
        let mut suppressed = json!({"previewSystem": true, "preview": ""});
        assert!(!fill_preview(&mut suppressed, &history));
    }
}
