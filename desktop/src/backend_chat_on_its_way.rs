// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message on its way to Teams' scheduled ones is nowhere but in its
//! request: its box and its chat's draft were cleared at Send. The chat
//! service's throttling can make that request wait for minutes
//! (TASK-1002), so a quit meanwhile puts the message into its chat's
//! draft, where one Teams refused goes too.

use super::super::{BackAside, InFile, drafts_sealed};
use super::{BackGoes, RichBack, keep_unsent_clip};
use std::sync::{Mutex, MutexGuard};

struct Message {
    ticket: u64,
    chat: String,
    session: u64,
    draft: serde_json::Value,
    /// Its recorded clip's files (a draft can't hold a clip).
    clip_files: Vec<String>,
}

static MESSAGES: Mutex<(u64, Vec<Message>)> = Mutex::new((0, Vec::new()));

fn messages() -> MutexGuard<'static, (u64, Vec<Message>)> {
    MESSAGES.lock().unwrap_or_else(|e| e.into_inner())
}

/// A message on its way, until this is dropped: scheduled, or back in its
/// box.
#[must_use = "the message counts as arrived when this is dropped"]
#[derive(Debug)]
pub(super) struct OnItsWay(Option<u64>);

impl Drop for OnItsWay {
    fn drop(&mut self) {
        if let Some(ticket) = self.0 {
            messages().1.retain(|m| m.ticket != ticket);
        }
    }
}

/// `back`, a message as its box had it at Send, is on its way.
pub(super) fn keep(back: Option<&RichBack>) -> OnItsWay {
    OnItsWay(back.map(|b| {
        let mut m = messages();
        m.0 += 1;
        let ticket = m.0;
        m.1.push(Message {
            ticket,
            chat: b.chat.clone(),
            session: b.session,
            draft: b.draft.clone(),
            clip_files: b.clip_files.clone(),
        });
        ticket
    }))
}

impl BackAside {
    /// Now, for a message sent under the sign-in `session`.
    pub(super) fn now(session: u64) -> Self {
        Self {
            dir: teams_cli::private_fs::state_dir(),
            profile: teams_cli::config::profile(),
            account: crate::account_restart::shown_for(),
            sealed: drafts_sealed(),
            same_session: session == teams_cli::auth::session(),
        }
    }
}

/// OST ends (its event loop is over): each message still on its way into
/// its chat's draft, for the next start to show. (One whose request Teams
/// took just then is in both, as after a lost answer.)
pub(crate) fn drafts_at_quit() {
    into_drafts(BackAside::now);
}

/// [`drafts_at_quit`], `aside` saying where a message of a sign-in session
/// may go.
fn into_drafts(aside: impl Fn(u64) -> BackAside) {
    let left = std::mem::take(&mut messages().1);
    for m in left {
        let aside = aside(m.session);
        // (Its account signed out, or another one in: nowhere.)
        if aside.goes() == BackGoes::Nowhere {
            continue;
        }
        match aside.keep(&m.chat, m.draft) {
            InFile::Written => tracing::info!("a message not scheduled yet is a draft again"),
            InFile::Failed => tracing::warn!("a message not scheduled yet wasn't kept as a draft"),
        }
        if !m.clip_files.is_empty() {
            keep_unsent_clip(&m.clip_files);
        }
    }
}

#[cfg(test)]
#[path = "backend_chat_on_its_way_tests.rs"]
mod tests;
