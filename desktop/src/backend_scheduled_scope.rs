use super::in_conversation;

pub(super) fn displayed(conversation: &str, chat: Option<&str>, windows: &[String]) -> bool {
    chat.into_iter()
        .chain(windows.iter().map(String::as_str))
        .any(|id| in_conversation(conversation, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localize_only_the_open_chat_and_window_threads() {
        let windows = [String::from("19:channel@thread.tacv2")];
        assert!(displayed("chat", Some("chat"), &windows));
        assert!(displayed(
            "19:channel@thread.tacv2;messageid=1",
            None,
            &windows
        ));
        assert!(!displayed("chat", None, &windows));
        assert!(!displayed("chat2", Some("chat"), &windows));
    }
}
