// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message on its way to Teams' scheduled ones. The chat service's
//! throttling can make its request wait for minutes (TASK-1002), and its
//! box and its chat's draft were cleared at Send. So until Teams has it:
//!
//! - its row is in its chat at once, as Teams shows it (26334 writes the
//!   scheduled message into the chat before its request goes); once that
//!   takes longer than [`SAID_AFTER`], the row says it isn't scheduled yet;
//! - a quit puts it into its chat's draft, where one Teams refused goes too.
//!
//! An edit of a scheduled message waits the same way: its row says so too,
//! and offers no other edit meanwhile (the two could arrive in either order).

use super::super::{BackAside, InFile, drafts_sealed};
use super::{BackGoes, RichBack, keep_unsent_clip};
use serde_json::Value;
use std::future::Future;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use teams_cli::api::{messages::MessageView, outbox, scheduled::Scheduled};

/// How long scheduling a message, or saving an edit of one, may take
/// before its row says that it isn't done yet.
const SAID_AFTER: Duration = Duration::from_secs(5);

/// The id of a row whose message Teams hasn't: this and its ticket.
const WAY: &str = "way:";

/// The message as its box had it, for a quit.
struct Left {
    chat: String,
    session: u64,
    draft: Value,
    /// Its recorded clip's files (a draft can't hold a clip).
    clip_files: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Going,
    /// For longer than [`SAID_AFTER`].
    Late,
    /// Teams has it: its row stays until a list read started after this
    /// tick is there, so that it's never gone in between.
    Taken(u64),
}

struct Message {
    ticket: u64,
    left: Option<Left>,
    /// The sign-in it was scheduled under: its row shows in no other.
    sign_in: u64,
    /// Its row, as scheduledJson has them.
    row: Value,
    way: Way,
}

struct Edit {
    ticket: u64,
    /// The scheduled message's draft id.
    id: String,
    late: bool,
}

struct Store {
    last: u64,
    messages: Vec<Message>,
    edits: Vec<Edit>,
}

static STORE: Mutex<Store> = Mutex::new(Store {
    last: 0,
    messages: Vec::new(),
    edits: Vec::new(),
});

fn store() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A message, or an edit, on its way until this is dropped: back in its
/// box, or saved.
#[must_use = "it counts as arrived when this is dropped"]
#[derive(Debug)]
pub(super) struct OnItsWay(u64);

impl Drop for OnItsWay {
    fn drop(&mut self) {
        let mut s = store();
        s.messages
            .retain(|m| m.ticket != self.0 || matches!(m.way, Way::Taken(_)));
        s.edits.retain(|e| e.ticket != self.0);
    }
}

impl OnItsWay {
    /// It takes longer than [`SAID_AFTER`]: its row says so.
    pub(super) fn late(&self) {
        let mut s = store();
        for m in s.messages.iter_mut().filter(|m| m.ticket == self.0) {
            m.way = Way::Late;
        }
        for e in s.edits.iter_mut().filter(|e| e.ticket == self.0) {
            e.late = true;
        }
    }

    /// Teams has the message, as its draft `id`: a quit leaves it alone,
    /// and its row is a scheduled message's like any other.
    pub(super) fn taken(&self, id: &str) {
        let mut s = store();
        if id.is_empty() {
            s.messages.retain(|m| m.ticket != self.0);
        }
        for m in s.messages.iter_mut().filter(|m| m.ticket == self.0) {
            m.left = None;
            m.row["id"] = id.into();
            m.way = Way::Taken(crate::scheduled_cancels::tick());
        }
    }

    /// Its row's message with its pictures here to show.
    pub(super) fn pictures(&self) -> Pictures {
        Pictures(self.0)
    }
}

/// Where a message on its way gets its pictures.
pub(super) struct Pictures(u64);

impl Pictures {
    pub(super) fn put(&self, message: &MessageView) {
        if let Ok(view) = serde_json::to_value(message) {
            let mut s = store();
            for m in s.messages.iter_mut().filter(|m| m.ticket == self.0) {
                m.row["message"] = view.clone();
            }
        }
    }
}

/// `o` is on its way to be scheduled for `send_at_ms`; `back`: as its box
/// had it at Send.
pub(super) fn keep(back: Option<&RichBack>, o: &outbox::Outgoing, send_at_ms: i64) -> OnItsWay {
    let mut s = store();
    s.last += 1;
    let ticket = s.last;
    s.messages.push(Message {
        ticket,
        left: back.map(|b| Left {
            chat: b.chat.clone(),
            session: b.session,
            draft: b.draft.clone(),
            clip_files: b.clip_files.clone(),
        }),
        sign_in: teams_cli::auth::sign_in(),
        row: serde_json::to_value(Scheduled {
            id: format!("{WAY}{ticket}"),
            conversation: o.conversation_id.clone(),
            send_at_ms,
            message: view(o),
        })
        .unwrap_or_default(),
        way: Way::Going,
    });
    OnItsWay(ticket)
}

/// `o` as its scheduled row shows it.
pub(super) fn view(o: &outbox::Outgoing) -> MessageView {
    let mut view = outbox::lie_view(o);
    // (Its row's clock and line say how it stands.)
    view.send_state.clear();
    view.send_note.clear();
    view
}

/// An edit of the scheduled message `id` is on its way.
pub(super) fn keep_edit(id: &str) -> OnItsWay {
    let mut s = store();
    s.last += 1;
    let ticket = s.last;
    s.edits.push(Edit {
        ticket,
        id: id.into(),
        late: false,
    });
    OnItsWay(ticket)
}

/// What `run` comes to; `late` is called when it takes longer than
/// [`SAID_AFTER`].
pub(super) async fn told_when_late<T>(run: impl Future<Output = T>, late: impl FnOnce()) -> T {
    let mut run = std::pin::pin!(run);
    if let Ok(done) = tokio::time::timeout(SAID_AFTER, &mut run).await {
        return done;
    }
    late();
    run.await
}

/// A list of the scheduled messages came, its read started at tick
/// `started`: it says itself what Teams has.
pub(super) fn listed(started: u64) {
    store()
        .messages
        .retain(|m| !matches!(m.way, Way::Taken(mark) if mark < started));
}

fn row_id(row: &Value) -> String {
    row["id"].as_str().unwrap_or_default().to_string()
}

/// Puts those on their way among scheduledJson's `rows`, each by its time
/// (`shown` picks the list's chat or channels). Before the cancels'
/// `decorate`: one Teams has can be deleted before a list has it.
pub(in crate::backend) fn add_rows(rows: &mut Vec<Value>, shown: impl Fn(&str) -> bool) {
    rows.retain(|r| !row_id(r).starts_with(WAY));
    let s = store();
    let sign_in = teams_cli::auth::sign_in();
    for m in s.messages.iter().filter(|m| m.sign_in == sign_in) {
        let (own, at) = (row_id(&m.row), m.row["send_at_ms"].as_i64());
        if !shown(m.row["conversation"].as_str().unwrap_or_default())
            || rows.iter().any(|r| row_id(r) == own)
        {
            continue;
        }
        let place = rows.iter().position(|r| r["send_at_ms"].as_i64() > at);
        rows.insert(place.unwrap_or(rows.len()), m.row.clone());
    }
}

/// Says in the `cancel` state of `rows` which are on their way, after the
/// cancels' `decorate`: "scheduling" and, late, "waiting"; for an edit
/// "saving" and "unsaved". What a cancel came to goes first.
pub(in crate::backend) fn say(rows: &mut [Value]) {
    let s = store();
    for r in rows.iter_mut() {
        let own = row_id(r);
        let message = s.messages.iter().find(|m| row_id(&m.row) == own);
        let word = match message.map(|m| m.way) {
            Some(Way::Going) => "scheduling",
            Some(Way::Late) => "waiting",
            _ => match s.edits.iter().find(|e| e.id == own) {
                Some(e) if r["cancel"].is_null() => {
                    if e.late {
                        "unsaved"
                    } else {
                        "saving"
                    }
                }
                _ => continue,
            },
        };
        r["cancel"] = word.into();
        // (Teams' list says nothing about one it hasn't.)
        if own.starts_with(WAY)
            && let Some(o) = r.as_object_mut()
        {
            o.remove("stale");
        }
    }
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
    let left: Vec<Left> = std::mem::take(&mut store().messages)
        .into_iter()
        .filter_map(|m| m.left)
        .collect();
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
