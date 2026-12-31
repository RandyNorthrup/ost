// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Our agreement to being recorded, asked for before we join (TASK-1258).
//!
//! A meeting that records can need everyone's agreement to the use of their
//! audio and video. The pre-join's call knows whether it does, so the
//! pre-join asks as Teams' does: with the first press that turns its mic or
//! camera on. The answer is only ever the person's own. It belongs to that
//! pre-join page, its meeting and the account, and goes out inside the join
//! itself; nothing is sent before.
//!
//! An agreement that went out isn't one that counts. The join starts with
//! the mic and the camera off, and what was chosen in the pre-join waits
//! ([`AgreedJoin`]) until the meeting shows our agreement as ours. In any
//! doubt nothing opens by itself, and the first press in the meeting asks,
//! as it does without a pre-join.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use teams_cli::calling::join_checks::JoinAnswers;
use teams_cli::calling::recording_consent::Consent;

/// How long the meeting has to show our agreement once we're in it. What
/// was chosen in the pre-join opens later only with a press.
pub(super) const SHOWN_WITHIN: Duration = Duration::from_secs(10);

/// The answer given in the pre-join, and the account it was given with.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Given {
    account: String,
    agree: bool,
}

/// What the open pre-join knows of its meeting's recording, and what was
/// answered there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PrejoinConsent {
    /// The pre-join page (`PrejoinRequest::id`).
    page: u64,
    /// Its meeting (`lobby_key` of the join link); "" without one.
    meeting: String,
    /// The meeting needs our agreement, as the pre-join's call last had it.
    needed: bool,
    given: Option<Given>,
}

/// What a join from the pre-join goes by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct AtJoin {
    /// The meeting needs our agreement: the mic and the camera stay shut
    /// until it shows it.
    pub(super) needed: bool,
    /// The answer that goes with the join, if we were asked.
    pub(super) answer: Option<bool>,
}

impl AtJoin {
    pub(super) fn agreed(self) -> bool {
        self.answer == Some(true)
    }

    /// The pre-join's other answers (its CAPTCHA, the pre-meeting consent),
    /// with this one beside them.
    pub(super) fn with(self, answers: Option<JoinAnswers>) -> Option<JoinAnswers> {
        if self.answer.is_none() {
            return answers;
        }
        Some(JoinAnswers {
            recording: self.answer,
            ..answers.unwrap_or_default()
        })
    }
}

impl PrejoinConsent {
    const fn none() -> Self {
        Self {
            page: 0,
            meeting: String::new(),
            needed: false,
            given: None,
        }
    }

    /// A pre-join page opened for `meeting`: nothing known, nothing
    /// answered.
    fn opened(page: u64, meeting: &str) -> Self {
        Self {
            page,
            meeting: meeting.to_string(),
            ..Self::none()
        }
    }

    /// The call of pre-join page `page` says whether its meeting needs our
    /// agreement. An older page's call says nothing of this one's.
    fn noted(&mut self, page: u64, needed: bool) {
        if page == self.page {
            self.needed = needed;
        }
    }

    /// The person's own press on Yes (`agree`) or No in the pre-join open
    /// for `meeting`. Whether it was this one's.
    fn answered(&mut self, meeting: &str, account: &str, agree: bool) -> bool {
        if meeting.is_empty() || meeting != self.meeting || account.is_empty() {
            return false;
        }
        self.given = Some(Given {
            account: account.to_string(),
            agree,
        });
        true
    }

    /// The next press that turns the mic or the camera on asks first.
    fn asks(&self) -> bool {
        self.needed && !self.given.as_ref().is_some_and(|g| g.agree)
    }

    /// What a join of `meeting` with `account` takes along: nothing of
    /// another meeting's pre-join, and no answer given with another
    /// account.
    fn at_join(&self, meeting: &str, account: &str) -> AtJoin {
        if meeting.is_empty() || meeting != self.meeting {
            return AtJoin::default();
        }
        AtJoin {
            needed: self.needed,
            answer: self
                .given
                .as_ref()
                .filter(|g| g.account == account)
                .map(|g| g.agree),
        }
    }
}

/// The open pre-join's.
static PREJOIN: Mutex<PrejoinConsent> = Mutex::new(PrejoinConsent::none());

fn prejoin() -> std::sync::MutexGuard<'static, PrejoinConsent> {
    PREJOIN.lock().unwrap_or_else(|e| e.into_inner())
}

/// A pre-join page opened: the last one's answer goes.
pub(super) fn open(page: u64, meeting: &str) {
    *prejoin() = PrejoinConsent::opened(page, meeting);
}

/// The pre-join closed: its answer goes with it.
pub(super) fn close() {
    *prejoin() = PrejoinConsent::none();
}

/// [`PrejoinConsent::noted`] for the open pre-join; whether it asks now.
pub(super) fn note(page: u64, needed: bool) -> bool {
    let mut prejoin = prejoin();
    prejoin.noted(page, needed);
    prejoin.asks()
}

/// [`PrejoinConsent::answered`] for the open pre-join; whether it asks now.
pub(super) fn answer(meeting: &str, account: &str, agree: bool) -> bool {
    let mut prejoin = prejoin();
    if !prejoin.answered(meeting, account, agree) {
        tracing::info!("pre-join: an answer for another meeting's pre-join; not kept");
    }
    prejoin.asks()
}

/// [`PrejoinConsent::at_join`] of the open pre-join.
pub(super) fn at_join(meeting: &str, account: &str) -> AtJoin {
    prejoin().at_join(meeting, account)
}

/// A join that carried our agreement: what was chosen in the pre-join waits
/// until the meeting shows the agreement as ours, for that call only.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct AgreedJoin {
    /// Which of these it is: a clock that ran out is its own only.
    number: u64,
    /// The meeting needed our agreement as we joined (it started shut).
    needed: bool,
    /// The mic was on in the pre-join.
    mic: bool,
    /// The camera was, told once we're in the meeting.
    camera: bool,
    /// The joined call, once it's there.
    call: Option<String>,
    /// Its clock ([`SHOWN_WITHIN`]) runs.
    timed: bool,
}

/// What becomes of an [`AgreedJoin`] now.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// Nothing shown yet.
    Wait,
    /// Nor yet, and we're in the meeting: its clock starts.
    StartClock(u64),
    /// Our agreement counts (or nobody needed it): these open, once.
    Open { mic: bool, camera: bool },
    /// Another call is shown: nothing opens.
    Over,
}

impl AgreedJoin {
    pub(super) fn new(needed: bool, mic: bool) -> Self {
        static JOINS: AtomicU64 = AtomicU64::new(0);
        Self {
            number: JOINS.fetch_add(1, Ordering::SeqCst) + 1,
            needed,
            mic,
            camera: false,
            call: None,
            timed: false,
        }
    }

    pub(super) fn mic(&self) -> bool {
        self.mic
    }

    pub(super) fn is(&self, number: u64) -> bool {
        self.number == number
    }

    /// The pre-join's camera was on.
    pub(super) fn with_camera(&mut self) {
        self.camera = true;
    }

    /// The call goes on without the computer's audio.
    pub(super) fn without_mic(&mut self) {
        self.mic = false;
    }

    /// The join is there as `call`, whose meeting needs our agreement now
    /// or not (`required`). One that didn't as we joined and doesn't now
    /// started as it was chosen: its mic is open, its camera needn't wait.
    pub(super) fn joined(&mut self, call: String, required: bool) -> Option<Step> {
        self.call = Some(call);
        (!self.needed && !required).then_some(Step::Open {
            mic: false,
            camera: self.camera,
        })
    }

    /// Now, with `shown` the call the window shows, `consent` as the meeting
    /// shows it for us there, and `connected` once we're in the meeting (not
    /// its lobby).
    pub(super) fn step(&mut self, shown: Option<&str>, consent: Consent, connected: bool) -> Step {
        let Some(call) = self.call.as_deref() else {
            return Step::Wait;
        };
        if shown != Some(call) {
            return Step::Over;
        }
        if consent == Consent::Agreed {
            return Step::Open {
                mic: self.mic,
                camera: self.camera,
            };
        }
        if connected && !self.timed {
            self.timed = true;
            return Step::StartClock(self.number);
        }
        Step::Wait
    }
}

/// The mic agreed to in the pre-join on its way open, by the turn of
/// mute_to that opens it, until it's open or was held back. That work waits
/// for the slot's lock, and whatever ends the wait meanwhile takes this
/// away from it: it looks here, under the lock, before it opens the mic.
pub(super) struct OpensByItself(AtomicU64);

pub(super) static AGREED_MIC: OpensByItself = OpensByItself::none();

impl OpensByItself {
    /// (Turns count from 1.)
    const fn none() -> Self {
        Self(AtomicU64::new(0))
    }

    /// `turn` is to open it.
    pub(super) fn begins(&self, turn: u64) {
        self.0.store(turn, Ordering::SeqCst);
    }

    /// Whether `turn` still may.
    pub(super) fn may(&self, turn: u64) -> bool {
        self.0.load(Ordering::SeqCst) == turn
    }

    /// Nothing opens by itself any more. Whether something was about to: its
    /// work may have opened the mic by now, before the window heard of it.
    pub(super) fn stops(&self) -> bool {
        self.0.swap(0, Ordering::SeqCst) != 0
    }

    /// `turn`'s work is done, whatever came of it.
    pub(super) fn is_over(&self, turn: u64) {
        let _ = self
            .0
            .compare_exchange(turn, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "prejoin_consent_tests.rs"]
mod tests;
