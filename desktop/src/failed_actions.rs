// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a chat action that fails leaves behind (TASK-1013): what the person
//! typed comes back, or they're told plainly what didn't happen, by name.

/// A chat's rename after its request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RenameAfter {
    /// Saved: the header keeps the new name.
    Saved,
    /// Not saved, the chat still open: the header shows `name` again (when
    /// it still shows the typed one), and the rename box opens again with
    /// `typed`, saying `why`.
    BackInBox {
        name: Option<String>,
        typed: String,
        why: String,
    },
    /// Not saved, another chat open by now: its header isn't touched, and
    /// the person is told which name didn't go.
    Told { line: String },
}

/// How a rename of `chat` from `before` to `typed` ends, given its
/// request's `result`, the chat open now (`open`) and the name its header
/// shows (`shown`). `cause` words an error (the app's short error: no URL,
/// no id).
pub(crate) fn after_rename(
    chat: &str,
    before: &str,
    typed: &str,
    open: &str,
    shown: &str,
    result: &anyhow::Result<()>,
    cause: &dyn Fn(&anyhow::Error) -> String,
) -> RenameAfter {
    let Err(e) = result else {
        return RenameAfter::Saved;
    };
    let cause = cause(e);
    if open == chat {
        RenameAfter::BackInBox {
            name: (shown == typed).then(|| before.to_string()),
            typed: typed.to_string(),
            why: format!("Couldn't rename the chat: {cause}"),
        }
    } else {
        RenameAfter::Told {
            line: format!("Couldn't rename the chat to \u{201c}{typed}\u{201d}: {cause}"),
        }
    }
}

/// A change shown at once, before its request went (TASK-1013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shown {
    /// The chat list's Mark as unread (`true`) or Mark as read (`false`).
    ChatUnread(bool),
    /// A message's Mark as unread (its chat shows unread in the list).
    MessageUnread,
    /// The chat list's Hide (`true`) or Unhide (`false`).
    ChatHidden(bool),
    /// Settings' Read receipts turned on (`true`) or off (`false`).
    ReadReceipts(bool),
}

/// What a shown change whose request failed leaves behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Undo {
    /// Show it as it was again (nothing has changed it since).
    pub put_back: bool,
    /// The line saying which action didn't happen; `None` where the control
    /// going back says it (Teams' settings app only logs a refused save,
    /// TASK-0728).
    pub line: Option<String>,
}

/// How a change shown at once (`what`) ends, given its request's `result`;
/// `unchanged`: the change is still shown as this request made it (nobody
/// has changed it since). `cause` words an error, as in [`after_rename`].
pub(crate) fn after_shown(
    what: Shown,
    unchanged: bool,
    result: &anyhow::Result<()>,
    cause: &dyn Fn(&anyhow::Error) -> String,
) -> Option<Undo> {
    let Err(e) = result else {
        return None;
    };
    let action = match what {
        Shown::ChatUnread(true) => Some("Couldn't mark the chat as unread"),
        Shown::ChatUnread(false) => Some("Couldn't mark the chat as read"),
        Shown::MessageUnread => Some("Couldn't mark the message as unread"),
        Shown::ChatHidden(true) => Some("Couldn't hide the chat"),
        Shown::ChatHidden(false) => Some("Couldn't unhide the chat"),
        Shown::ReadReceipts(_) => None,
    };
    Some(Undo {
        put_back: unchanged,
        line: action.map(|a| told(a, e, cause)),
    })
}

/// The line for an action that didn't happen: the action (in the app
/// language), then why.
pub(crate) fn told(
    action: &str,
    e: &anyhow::Error,
    cause: &dyn Fn(&anyhow::Error) -> String,
) -> String {
    format!("{}: {}", crate::backend::tr(action), cause(e))
}

/// The line for a reaction that wasn't added (`on`) or taken off, from a
/// message or its notification.
pub(crate) fn reaction_not_sent(
    on: bool,
    e: &anyhow::Error,
    cause: &dyn Fn(&anyhow::Error) -> String,
) -> String {
    // A message at the service's size limit takes no more reactions (413):
    // Teams' words for it.
    if format!("{e:#}").contains("HTTP 413") {
        return crate::backend::tr(
            "Current message size limit reached. We can't add any more reactions.",
        );
    }
    let action = if on {
        "Couldn't add your reaction"
    } else {
        "Couldn't remove your reaction"
    };
    told(action, e, cause)
}

#[cfg(test)]
#[path = "failed_actions_tests.rs"]
mod tests;
