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

#[cfg(test)]
#[path = "failed_actions_tests.rs"]
mod tests;
