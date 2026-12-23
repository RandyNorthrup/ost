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

/// An action the service refused (throttled, no network, …), for the
/// line that says which (TASK-1013: the busy notice alone never did).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused<'a> {
    /// A contacts change: its op (contacts_op's, or "delete") and on/off.
    Contact(&'a str, bool),
    /// Mute (`true`) or Unmute a chat.
    ChatMute(bool),
    /// A message request answered: "accept" or "block".
    ChatRequest(&'a str),
    /// A scheduled message's Cancel.
    CancelScheduled,
    /// Files sent in a chat.
    SendFiles,
    /// A channel's Files tab: "upload", "folder" or "delete".
    ChannelFiles(&'a str),
    /// OneDrive's Favorite (`true`) or its removal.
    DriveFavorite(bool),
    /// OneDrive's recycle bin: Restore.
    DriveRestore,
    /// OneDrive's recycle bin: Delete for good.
    DrivePurge,
    /// OneDrive's New folder.
    DriveNewFolder,
    /// OneDrive's Delete.
    DriveDelete,
}

impl Refused<'_> {
    /// The action, as the line starts ("Couldn't …").
    pub(crate) fn action(self) -> &'static str {
        match self {
            Refused::Contact("add" | "edit", _) => "Couldn't save the contact",
            Refused::Contact("delete" | "tflDelete", _) => "Couldn't delete the contact",
            Refused::Contact("favorite", true) => "Couldn't add the contact to favorites",
            Refused::Contact("favorite", false) => "Couldn't remove the contact from favorites",
            Refused::Contact("speedDial", true) => "Couldn't add the contact to speed dial",
            Refused::Contact("speedDial", false) => "Couldn't remove the contact from speed dial",
            Refused::Contact("tflBlock", true) => "Couldn't block the contact",
            Refused::Contact("tflBlock", false) => "Couldn't unblock the contact",
            Refused::Contact("tflForget", _) => "Couldn't remove the contact",
            Refused::Contact("tflAdd", _) => "Couldn't add the contact",
            Refused::Contact("category", true) => "Couldn't add the contact to the category",
            Refused::Contact("category", false) => "Couldn't remove the contact from the category",
            Refused::Contact(..) => "Couldn't change the contact",
            Refused::ChatMute(true) => "Couldn't mute the chat",
            Refused::ChatMute(false) => "Couldn't unmute the chat",
            Refused::ChatRequest("block") => "Couldn't block the message request",
            Refused::ChatRequest(_) => "Couldn't accept the message request",
            Refused::CancelScheduled => "Couldn't cancel the scheduled message",
            Refused::SendFiles => "Couldn't send the files",
            Refused::ChannelFiles("upload") => "Couldn't upload the files",
            Refused::ChannelFiles("folder") | Refused::DriveNewFolder => {
                "Couldn't create the folder"
            }
            Refused::ChannelFiles("delete") | Refused::DriveDelete => "Couldn't delete the file",
            Refused::ChannelFiles(_) => "Couldn't change the files",
            Refused::DriveFavorite(true) => "Couldn't add the file to favorites",
            Refused::DriveFavorite(false) => "Couldn't remove the file from favorites",
            Refused::DriveRestore => "Couldn't restore the files",
            Refused::DrivePurge => "Couldn't delete the files for good",
        }
    }

    /// Its line: the action, then why.
    pub(crate) fn line(
        self,
        e: &anyhow::Error,
        cause: &dyn Fn(&anyhow::Error) -> String,
    ) -> String {
        told(self.action(), e, cause)
    }
}

#[cfg(test)]
#[path = "failed_actions_tests.rs"]
mod tests;
