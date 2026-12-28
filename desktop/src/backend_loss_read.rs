// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! One more read of the chat list after a report of lost pushes (TASK-1376).
//!
//! The push service reports a loss at every start, a second or two after the
//! start's list read, and after each break (sleep, the network). From then on
//! nothing kept of a chat's thread counts, until the list is read again:
//! without this, every first open after a start read a thread that hadn't
//! changed, as long as no push had the list read. What a lost push changed
//! shows in the new list: a chat whose stamp moved is read again.

use super::*;
use std::time::{Duration, Instant};

/// How long the read waits after a report: a connection's reports come
/// together.
const SETTLE: Duration = Duration::from_millis(500);
/// Such reads begin at least this far apart, for a connection that keeps
/// breaking (the list read for pushes keeps the same gap for a row's facts).
const APART: Duration = Duration::from_secs(30);
/// How long the read waits for the start's own to be shown, or for one that
/// is on its way: then it isn't made.
const WAITS: Duration = Duration::from_secs(120);

/// Whether a read waits or is on its way, when the last one began, and how
/// many there were in this run.
#[derive(Default)]
struct Turn {
    taken: bool,
    began: Option<Instant>,
    reads: u32,
}

impl Turn {
    /// A report came: how long its read waits. None while another's waits (it
    /// reads after this report too) or is on its way (its rows are from before
    /// this report, so nothing kept counts, as before; no second read).
    fn take(&mut self, now: Instant) -> Option<Duration> {
        if self.taken {
            return None;
        }
        self.taken = true;
        let gap = self
            .began
            .map(|b| (b + APART).saturating_duration_since(now))
            .unwrap_or_default();
        Some(SETTLE.max(gap))
    }
}

fn turn() -> std::sync::MutexGuard<'static, Turn> {
    static T: OnceLock<std::sync::Mutex<Turn>> = OnceLock::new();
    T.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// A report came: how long its read waits ([`due`]); None: no read for it.
pub(super) fn take_turn() -> Option<Duration> {
    turn().take(Instant::now())
}

/// The read has ended, or isn't made: the next report has its own.
pub(super) fn over() {
    turn().taken = false;
}

/// What the read waiting finds.
#[derive(Debug, PartialEq, Eq)]
enum Now {
    Read,
    Wait,
    Drop,
}

/// `shown`: the start's list is on screen; `reading`: another read of the
/// list is on its way (one begun after the report serves; an older one's rows
/// must not come after this one's); `current`: the rows are from after the
/// report.
fn now_is(shown: bool, reading: bool, current: bool) -> Now {
    if current {
        Now::Drop
    } else if !shown || reading {
        Now::Wait
    } else {
        Now::Read
    }
}

/// After `wait`: whether the list is to be read for the report. Not when it
/// was read meanwhile, under another sign-in, or while the chat service has
/// asked OST to wait: what is kept stays unused then, as without this, and
/// nothing is added to what asks again once the wait is over.
pub(super) async fn due(wait: Duration) -> bool {
    let session = teams_cli::auth::session();
    tokio::time::sleep(wait).await;
    let end = Instant::now() + WAITS;
    while teams_cli::auth::session() == session && Instant::now() < end {
        let reading = CHAT_RELOAD_RUNNING.load(Ordering::SeqCst);
        match now_is(list_read_at().is_some(), reading, list_is_current()) {
            Now::Read => {
                if !TeamsClient::new().await.is_ok_and(|c| !c.chat_held()) {
                    tracing::info!("chat list not read again after a loss: the service is held");
                    return false;
                }
                let mut t = turn();
                t.began = Some(Instant::now());
                t.reads += 1;
                tracing::info!(
                    reads = t.reads,
                    "chat list read again: pushes may have been lost"
                );
                return true;
            }
            Now::Drop => return false,
            Now::Wait => tokio::time::sleep(Duration::from_millis(250)).await,
        }
    }
    false
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn one_read_for_a_burst_of_reports_and_none_while_it_is_out() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let mut t = Turn::default();
        assert_eq!(t.take(at(0)), Some(SETTLE));
        // The same connection's other reports, and one while the read is out.
        assert_eq!(t.take(at(5)), None);
        t.began = Some(at(500));
        assert_eq!(t.take(at(900)), None);
        // It ended: the next report has its own, 30 s after the last began.
        t.taken = false;
        assert_eq!(t.take(at(10_500)), Some(Duration::from_secs(20)));
        t.taken = false;
        assert_eq!(t.take(at(60_000)), Some(SETTLE));
    }

    #[test]
    fn the_read_waits_for_the_starts_own_and_isnt_made_twice() {
        // The start's list isn't shown yet, or another read is on its way.
        assert_eq!(now_is(false, false, false), Now::Wait);
        assert_eq!(now_is(true, true, false), Now::Wait);
        assert_eq!(now_is(true, false, false), Now::Read);
        // Read meanwhile (for a push, say): none.
        assert_eq!(now_is(true, false, true), Now::Drop);
        assert_eq!(now_is(true, true, true), Now::Drop);
    }
}
