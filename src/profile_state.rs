// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The files OST keeps per profile in its state folder
//! ([`crate::private_fs::state_dir`]): one list for both sign-outs, the
//! desktop's and `teams-cli logout`, so neither forgets one (TASK-1222).
//! A file is named here or it can't be had: the desktop's per-profile
//! state paths are made from a [`File`], and a test finds per-profile file
//! names built anywhere else ([`KEPT_AT_SIGN_OUT`]).

use std::path::{Path, PathBuf};

/// A file OST keeps per profile in its state folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    /// Messages being sent and queued (the desktop's outbox).
    Outbox,
    /// Unsent messages' drafts.
    Drafts,
    /// The chat requests answered here.
    ChatRequests,
    /// Whose account the files beside it are (its object ID).
    Account,
    /// Cancels of scheduled messages still on their way, as earlier
    /// versions kept them (in [`File::UserActions`] since TASK-1204).
    ScheduledCancels,
    /// Masked meetings' masking, with the real names it hides
    /// (`backend_identity_mask`), each account's under its identity.
    MeetingMasks,
    /// Event forms a refused sign-in closed unsaved, given back once at the
    /// same account's next sign-in (TASK-1245).
    EventForms,
    /// Messages Send was pressed on that hadn't gone when OST closed
    /// (TASK-1083).
    Held,
    /// A person's own changes the chat service hadn't taken yet, an edit
    /// with its text (TASK-1179).
    UserActions,
    /// Drafts sent or cleared here whose delete isn't answered (TASK-1381).
    DraftDeletes,
    /// Which channels a post for several didn't reach (TASK-1335).
    MissedChannels,
}

/// Every [`File`], each once.
pub const ALL: &[File] = &[
    File::Outbox,
    File::Drafts,
    File::ChatRequests,
    File::Account,
    File::ScheduledCancels,
    File::MeetingMasks,
    File::EventForms,
    File::Held,
    File::UserActions,
    File::DraftDeletes,
    File::MissedChannels,
];

/// Files kept per profile elsewhere, or not removed at a sign-out, and
/// why: by the start of their name (before the profile). Any other
/// per-profile file name the code builds fails a test.
pub const KEPT_AT_SIGN_OUT: &[(&str, &str)] = &[
    (
        "ost-desktop-",
        "the app's own log (each profile's), kept for a support request; it holds no messages",
    ),
    (
        "ecs-",
        "the cache folder's copy of the organization's settings (ECS), not the account's content",
    ),
    (
        "meeting-policy-",
        "the cache folder's copy of the meeting policy, read only for the account it names",
    ),
];

impl File {
    /// The file's name before the profile and ".json".
    pub fn stem(self) -> &'static str {
        match self {
            File::Outbox => "outbox",
            File::Drafts => "drafts",
            File::ChatRequests => "chat-requests",
            File::Account => "account",
            File::ScheduledCancels => "scheduled-cancels",
            File::MeetingMasks => "meeting-masks",
            File::EventForms => "event-forms",
            File::Held => "held",
            File::UserActions => "user-actions",
            File::DraftDeletes => "draft-deletes",
            File::MissedChannels => "missed-channels",
        }
    }

    /// Whether a sign-out removes it. Every file says, by name: a new one
    /// can't be added without saying (TASK-1222).
    pub fn removed_at_sign_out(self) -> bool {
        match self {
            File::Outbox
            | File::Drafts
            | File::ChatRequests
            | File::Account
            | File::ScheduledCancels
            | File::MeetingMasks
            | File::EventForms
            | File::Held
            | File::UserActions
            | File::DraftDeletes
            | File::MissedChannels => true,
        }
    }
}

/// `file`'s path in the state folder `dir` for `profile` (None: the first
/// account's).
pub fn path(dir: &Path, file: File, profile: Option<&str>) -> PathBuf {
    match profile {
        Some(p) => dir.join(format!("{}-{p}.json", file.stem())),
        None => dir.join(format!("{}.json", file.stem())),
    }
}

/// A sign-out's part in the state folder `dir`: `profile`'s files that
/// go ([`File::removed_at_sign_out`]), by their exact names (another
/// profile's name may end in "-<this profile>"), and what a write of one
/// that was cut short left beside it. A file that isn't there is fine.
pub fn remove_signed_out(dir: &Path, profile: Option<&str>) {
    for file in ALL.iter().copied().filter(|f| f.removed_at_sign_out()) {
        let f = path(dir, file, profile);
        match std::fs::remove_file(&f) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => tracing::warn!("couldn't remove {}: {e}", f.display()),
        }
        crate::private_fs::remove_being_written(&f);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "profile_state_tests.rs"]
mod tests;
