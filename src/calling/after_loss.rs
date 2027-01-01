// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What of a meeting's state still counts once its updates were lost (the
//! push channel lost messages, or their reader fell behind): two things
//! let you see the people a meeting may hide, its own word that it
//! doesn't hide them and your role in it. Either may have changed in what
//! was lost, so neither counts until an update or an answer from after
//! the loss names it again (TASK-1221).
//!
//! Times here are counts of losses: what was named at count 3 is known
//! until the fourth loss.

use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often the calls' updates may have been lost since OST started.
static LOSSES: AtomicU64 = AtomicU64::new(0);

/// When they last may have been.
static LAST_LOSS: Mutex<Option<tokio::time::Instant>> = Mutex::new(None);

/// Tests that note a loss, or need none noted meanwhile, run one at a time
/// (the count is the whole process's).
#[cfg(test)]
pub(crate) static LOSS_TESTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The calls' updates may have been lost.
pub fn note_loss() {
    *LAST_LOSS.lock().unwrap_or_else(|e| e.into_inner()) = Some(tokio::time::Instant::now());
    LOSSES.fetch_add(1, Ordering::SeqCst);
}

/// How often they may have been lost up to now.
pub fn losses() -> u64 {
    LOSSES.load(Ordering::SeqCst)
}

/// How long an answer on a meeting's state is waited for, from when the
/// question goes out.
pub const ANSWER_WAIT: Duration = Duration::from_secs(20);

/// How long after a loss names show at most by what was known before it
/// while the question on it waits for its turn behind the calls' other
/// requests: then they are hidden, as not known ([`Taken::Unasked`]).
pub const TURN_WAIT: Duration = Duration::from_secs(60);

/// By when a question on the last loss has to have gone ([`TURN_WAIT`]).
pub fn ask_by() -> tokio::time::Instant {
    let last = *LAST_LOSS.lock().unwrap_or_else(|e| e.into_inner());
    last.unwrap_or_else(tokio::time::Instant::now) + TURN_WAIT
}

/// Whether a question has gone: not while it waits for its turn.
#[derive(Clone, Debug, Default)]
pub struct Went(Arc<AtomicBool>);

impl Went {
    /// It goes now.
    pub fn set(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn get(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// `question`, in line for its turn (`went` once it goes), as it ends. When
/// it hasn't gone by `by`, `late` runs, once; the question stays in line,
/// and its answer counts whenever it comes.
pub async fn in_line<T>(
    went: &Went,
    by: tokio::time::Instant,
    question: impl Future<Output = T>,
    late: impl Future<Output = ()>,
) -> T {
    let late = async {
        tokio::time::sleep_until(by).await;
        if !went.get() {
            late.await;
        }
        std::future::pending().await
    };
    tokio::select! {
        biased;
        end = question => end,
        end = late => end,
    }
}

/// How long after asking number `asked` (from 1) without an answer a
/// meeting is asked again: 60 s, twice as long each time, three times.
/// None: not again until the next loss.
pub fn asked_again_after(asked: u32) -> Option<Duration> {
    (1..=3)
        .contains(&asked)
        .then(|| Duration::from_secs(60 << (asked - 1)))
}

/// When a meeting is asked how it stands: at once after a loss, then as
/// [`asked_again_after`] says; each loss starts over.
#[derive(Default)]
pub struct Askings {
    losses: u64,
    asked: u32,
    next: Option<Instant>,
}

impl Askings {
    /// When to ask next, at count `losses`. None: not until the next loss.
    pub fn next(&mut self, losses: u64) -> Option<Instant> {
        if self.losses != losses {
            *self = Self {
                losses,
                asked: 0,
                next: Some(Instant::now()),
            };
        }
        self.next
    }

    /// The last asking is over: the next is due later.
    pub fn over(&mut self) {
        self.asked += 1;
        self.next = asked_again_after(self.asked).map(|wait| Instant::now() + wait);
    }
}

/// How a meeting's state, as last known, is to be taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// As it is known.
    Known,
    /// It lets you see names only by what was known before a loss: nothing
    /// may show more than it does until the meeting was asked.
    Waiting,
    /// As [`Self::Waiting`], and the question on it hasn't gone in time
    /// ([`TURN_WAIT`]): not known, so as [`Self::Strict`] until its answer.
    /// The meeting wasn't asked yet: never "asked, no answer".
    Unasked,
    /// As [`Self::Waiting`], and the asking is over without a word on it:
    /// as a meeting that hides names, you an attendee.
    Strict,
}

impl Taken {
    /// Whether it is taken as a meeting that hides names, you an attendee,
    /// whatever was known before the loss.
    pub fn hides(self) -> bool {
        matches!(self, Self::Unasked | Self::Strict)
    }
}

/// When a meeting's word on its masking and your role in it were last
/// named, and when it was last asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfterLoss {
    since: u64,
    word: u64,
    role: u64,
    asked: u64,
    unasked: u64,
}

impl AfterLoss {
    /// A meeting answered in full to a request sent at count `now`.
    pub fn new(now: u64) -> Self {
        Self {
            since: now,
            word: now,
            role: now,
            asked: 0,
            unasked: 0,
        }
    }

    /// Its word on the masking was named at count `at`.
    pub fn word_named(&mut self, at: u64) {
        self.word = self.word.max(at);
    }

    /// Your role was named at count `at`.
    pub fn role_named(&mut self, at: u64) {
        self.role = self.role.max(at);
    }

    /// An asking sent at count `at` is over: what it didn't name counts as
    /// the strict side from here on ([`Taken::Strict`]).
    pub fn asking_over(&mut self, at: u64) {
        self.asked = self.asked.max(at);
    }

    /// The question on loss `at` hasn't gone in time ([`TURN_WAIT`]): what
    /// isn't known since is hidden until it is ([`Taken::Unasked`]).
    pub fn not_asked_in_time(&mut self, at: u64) {
        self.unasked = self.unasked.max(at);
    }

    /// Whether the meeting's word on the masking is from after the last
    /// loss.
    pub fn word_known(&self, now: u64) -> bool {
        self.word >= now
    }

    /// Whether your role is from after the last loss.
    pub fn role_known(&self, now: u64) -> bool {
        self.role >= now
    }

    /// Whether updates were lost since the meeting first answered: from
    /// then on what the roster says of each person may be old too.
    pub fn lost(&self, now: u64) -> bool {
        now > self.since
    }

    /// How its state is to be taken at count `now`: whether names show by
    /// its word (`by_word`: it says it doesn't hide them) or by your role
    /// (`by_role`), as last known. What hides them anyway stays as it is.
    pub fn taken(&self, now: u64, by_word: bool, by_role: bool) -> Taken {
        let named = [(by_word, self.word), (by_role, self.role)]
            .into_iter()
            .filter_map(|(shows, at)| shows.then_some(at))
            .max();
        match named {
            None => Taken::Known,
            Some(at) if at >= now => Taken::Known,
            Some(at) if at < self.asked => Taken::Strict,
            Some(at) if at < self.unasked => Taken::Unasked,
            Some(_) => Taken::Waiting,
        }
    }

    /// An update of the meeting (`json`), at count `now`: its word on the
    /// masking, when it says one.
    pub fn hear(&mut self, json: &serde_json::Value, now: u64) {
        if !self.word_known(now) && super::meeting_options::masking_named(json).is_some() {
            self.word_named(now);
        }
    }

    /// A roster update of the meeting (`people`), at count `now`: your
    /// (`me`) role, when it gives one.
    pub fn hear_roster(&mut self, people: &[super::roster::Participant], me: &str, now: u64) {
        if !super::roster::role_of(people, me).is_empty() {
            self.role_named(now);
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "after_loss_tests.rs"]
mod tests;
