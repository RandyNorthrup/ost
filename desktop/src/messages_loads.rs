// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The loads of chats' messages that run (TASK-1029): never two of one
//! chat at once, also when it is opened, left and opened again while the
//! chat service holds calls. A load that waits out a hold asks again only
//! while its chat is the open one, under the sign-in it was asked under.

use futures::FutureExt;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// What a load may still ask: shared between the window, which says whether
/// its chat is the open one, and the load itself.
pub(super) struct Leave {
    open: AtomicBool,
    gave_up: AtomicBool,
    session: u64,
}

impl Leave {
    fn new(session: u64) -> Self {
        Self {
            open: AtomicBool::new(true),
            gave_up: AtomicBool::new(false),
            session,
        }
    }

    /// Whether a read that waited may be asked again, `now` being the
    /// sign-in. Once one mayn't, none of its load's may, or one opened
    /// again meanwhile would show a page without its pins.
    pub(super) fn asks_again(&self, now: u64) -> bool {
        if !self.open.load(Ordering::SeqCst) || self.session != now {
            self.gave_up.store(true, Ordering::SeqCst);
        }
        !self.has_given_up()
    }

    fn has_given_up(&self) -> bool {
        self.gave_up.load(Ordering::SeqCst)
    }
}

tokio::task_local! {
    /// The load this task runs, for the reads it makes, and what tells the
    /// sign-in now.
    static LEAVE: (Arc<Leave>, fn() -> u64);
}

/// Run a load's reads under its `leave` ([`retry_throttled`]), `session`
/// telling the sign-in now. One that panics is done too, failed: left in
/// the list ([`Loads`]) it would stand in for its chat's every later
/// opening, and the chat never load again. (What it panicked with isn't
/// told: it may quote a message.)
pub(super) async fn run<T>(
    leave: Arc<Leave>,
    session: fn() -> u64,
    load: impl Future<Output = anyhow::Result<T>>,
) -> anyhow::Result<T> {
    AssertUnwindSafe(LEAVE.scope((leave, session), load))
        .catch_unwind()
        .await
        .unwrap_or_else(|_| {
            Err(anyhow::anyhow!(super::tr(
                "This chat's messages can't be shown"
            )))
        })
}

/// The engine's `retry_throttled`, except that a chat's load asks nothing
/// again once its chat was left or its sign-in ended while it waited. Work
/// outside a chat's load waits and asks as ever.
pub(super) async fn retry_throttled<T, F, Fut>(f: F) -> anyhow::Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = anyhow::Result<T>>,
{
    // (A load that gave up on one read makes no others: one whose delta
    // read did would go on to read everything.)
    if LEAVE
        .try_with(|(leave, _)| leave.has_given_up())
        .unwrap_or(false)
    {
        return Err(teams_cli::api::client::user_action::Stopped.into());
    }
    let still = || {
        LEAVE
            .try_with(|(leave, session)| leave.asks_again(session()))
            .unwrap_or(true)
    };
    teams_cli::api::client::retry_throttled_while(still, f).await
}

/// What had been pushed, lost and written when a load began: whether a
/// load on its way since then may miss something.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) struct Mark {
    /// The pushes' number.
    pub seq: u64,
    pub losses: u64,
    pub writes: u64,
}

struct Load {
    chat: String,
    number: u64,
    /// The one its chat's opening began, not one asked for later in that
    /// visit.
    opens: bool,
    /// Its chat was opened again since, and it doesn't serve that opening
    /// ([`Loads::serves`]).
    stale: bool,
    /// Another was asked for meanwhile (a burst of pushes, a page of older
    /// messages): one more runs when it's done (TASK-0457).
    again: bool,
    /// That one is a full read.
    again_full: bool,
    mark: Mark,
    leave: Arc<Leave>,
}

/// A load to run now.
pub(super) struct Start {
    pub number: u64,
    pub leave: Arc<Leave>,
}

/// The open chat's load, done.
#[derive(PartialEq, Eq, Debug)]
pub(super) struct Done {
    pub again: bool,
    pub again_full: bool,
    /// It is of an earlier visit's (its chat was left and opened again
    /// since): it stopped asking meanwhile, or has that visit's read
    /// position. What it brought isn't shown, nor its error: the chat is
    /// read anew.
    pub stale: bool,
}

#[derive(Default)]
pub(super) struct Loads {
    running: Vec<Load>,
    /// The open chat's (its number).
    shown: Option<u64>,
    last: u64,
}

impl Loads {
    /// The chat whose load the open chat waits for.
    pub(super) fn opening(&self) -> Option<&str> {
        self.running
            .iter()
            .find(|l| Some(l.number) == self.shown)
            .map(|l| l.chat.as_str())
    }

    /// Whether a load of `chat` runs, asked for under this sign-in.
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(super) fn runs(&self, chat: &str, session: u64) -> bool {
        self.running
            .iter()
            .any(|l| l.chat == chat && l.leave.session == session)
    }

    /// Whether the load of `chat`'s last opening is still on its way and
    /// serves the next one too: what that opening set up (its read
    /// position, its kept page) then stays. A load asked for later in that
    /// visit (a push, a retry) doesn't: the visit's "Last read" line would
    /// come back. Nor does one that gave up.
    pub(super) fn serves(&self, chat: &str, session: u64) -> bool {
        self.running.iter().any(|l| {
            l.chat == chat
                && l.leave.session == session
                && l.opens
                && !l.stale
                && !l.leave.has_given_up()
        })
    }

    /// `chat` is opened (empty: none is): the load to start for it. None
    /// while one of its last visit's runs, never two at once: it serves
    /// this one too ([`Self::serves`]), and one more follows it only if it
    /// `missed` what came since it began; or else one more follows it.
    pub(super) fn open(
        &mut self,
        chat: &str,
        session: u64,
        mark: Mark,
        missed: impl Fn(Mark) -> bool,
    ) -> Option<Start> {
        self.shown = None;
        for l in &self.running {
            l.leave.open.store(false, Ordering::SeqCst);
        }
        if chat.is_empty() {
            return None;
        }
        let serves = self.serves(chat, session);
        if let Some(l) = self.find(chat, session) {
            l.leave.open.store(true, Ordering::SeqCst);
            l.stale = !serves;
            l.again_full |= missed(l.mark);
            self.shown = Some(l.number);
            return None;
        }
        Some(self.start(chat, session, true, mark))
    }

    /// The open chat's messages asked for again (`full`: not the newest
    /// page alone): the load to start, or None while one runs, which one
    /// more follows.
    pub(super) fn again(
        &mut self,
        chat: &str,
        session: u64,
        full: bool,
        mark: Mark,
    ) -> Option<Start> {
        if let Some(l) = self.find(chat, session) {
            l.again = true;
            l.again_full |= full;
            return None;
        }
        Some(self.start(chat, session, false, mark))
    }

    /// Load `number` is done. None when it isn't the open chat's (another
    /// was opened since).
    pub(super) fn done(&mut self, number: u64) -> Option<Done> {
        let at = self.running.iter().position(|l| l.number == number)?;
        let l = self.running.remove(at);
        if self.shown != Some(number) {
            return None;
        }
        self.shown = None;
        let stale = l.stale || l.leave.has_given_up();
        Some(Done {
            again: l.again,
            again_full: l.again_full || stale,
            stale,
        })
    }

    fn find(&mut self, chat: &str, session: u64) -> Option<&mut Load> {
        self.running
            .iter_mut()
            .find(|l| l.chat == chat && l.leave.session == session)
    }

    fn start(&mut self, chat: &str, session: u64, opens: bool, mark: Mark) -> Start {
        self.last += 1;
        let leave = Arc::new(Leave::new(session));
        self.running.push(Load {
            chat: chat.to_string(),
            number: self.last,
            opens,
            stale: false,
            again: false,
            again_full: false,
            mark,
            leave: leave.clone(),
        });
        self.shown = Some(self.last);
        Start {
            number: self.last,
            leave,
        }
    }
}
