// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Settings ▸ Privacy ▸ "Turn off my camera and mic when my screen locks":
//! at the lock everything of ours goes off in the call, and what was asked
//! for before it and isn't on yet doesn't start behind it. A camera or a
//! share takes a while to start (another click's work, a token, the call's
//! answer, a join), and the window shows it off until then. A press after
//! the lock (a headset's button) counts as always. Apart from the
//! CallBackend QObject, so it's unit-tested.

use std::sync::atomic::{AtomicU64, Ordering};

use teams_cli::calling::call_request::OpQueue;
use teams_cli::calling::webrtc_audio::Reoffer;

/// How often the lock has turned our media off.
pub(super) struct Locks(AtomicU64);

/// When something was asked for, by the locks there had been.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Asked(u64);

impl Locks {
    pub(super) const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// The screen locks: what was asked for until now is over. Counted as
    /// the window hears of it, before any later press there, and again with
    /// the call slot's lock held ([`super::media_off_at_lock`]): a task that
    /// had the slot between the two noted what it began as after the lock.
    pub(super) fn lock(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    /// Something is asked for now.
    pub(super) fn asked(&self) -> Asked {
        Asked(self.0.load(Ordering::SeqCst))
    }

    /// Whether it may still start: no lock came since.
    pub(super) fn may_start(&self, asked: Asked) -> bool {
        self.asked() == asked
    }
}

/// Whether there is a call of ours in `state`, one that is only starting
/// or waits in the lobby too.
pub(super) fn has_our_media(state: &str) -> bool {
    !matches!(state, "" | "ended" | "ringing" | "parked")
}

/// The lines of a 1:1 call that carry nothing any more since the lock, and
/// that the call has yet to be told of: one re-offer at a time, the next
/// once the call has answered this one.
#[derive(Default)]
pub(super) struct IdleLines(Option<(OpQueue, Lines)>);

/// Our camera's line and our share's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Lines {
    pub(super) camera: bool,
    pub(super) share: bool,
}

impl IdleLines {
    /// Those of the call `queue` that the lock ended (its call's others
    /// stay noted; another call's are over).
    pub(super) fn add(&mut self, queue: &OpQueue, lines: Lines) {
        let had = self.0.take().filter(|(q, _)| q.same(queue));
        let had = had.map(|(_, had)| had).unwrap_or_default();
        self.0 = Some((
            queue.clone(),
            Lines {
                camera: had.camera || lines.camera,
                share: had.share || lines.share,
            },
        ));
    }

    /// Whether the call `queue` has yet to be told of one.
    pub(super) fn has(&self, queue: &OpQueue) -> bool {
        self.0.as_ref().is_some_and(|(q, _)| q.same(queue))
    }

    /// What to tell the call `queue` next. A line that carries something of
    /// ours again (`now`: turned on after the lock) is left alone.
    pub(super) fn next(&mut self, queue: &OpQueue, now: Lines) -> Option<Reoffer> {
        let (_, lines) = self.0.as_mut().filter(|(q, _)| q.same(queue))?;
        let next = if std::mem::take(&mut lines.share) && !now.share {
            Some(Reoffer::Share(false))
        } else if std::mem::take(&mut lines.camera) && !now.camera {
            Some(Reoffer::Camera(false))
        } else {
            None
        };
        if *lines == Lines::default() {
            self.0 = None;
        }
        next
    }
}
