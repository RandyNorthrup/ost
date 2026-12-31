// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! How many calls of this process are still to be ended (TASK-1153).
//!
//! A call counts from the first step of its placement or answer until its
//! object is dropped. [`OutgoingCall::hang_up`] and the other ways to leave
//! take that object, so it goes only once the leave is answered; a
//! placement that is withdrawn counts until its cancel is out. The desktop's
//! exit waits for the count to reach zero, so no task that places or leaves
//! a call has to say that it does: it can't hold a call uncounted.
//!
//! [`OutgoingCall::hang_up`]: super::outgoing::OutgoingCall::hang_up

use std::sync::{Arc, OnceLock};
use tokio::sync::watch;

type Count = Arc<watch::Sender<usize>>;

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// This test's own count ([`count_here`]): tests alongside have calls
    /// of theirs.
    static HERE: std::cell::RefCell<Option<Count>> = const { std::cell::RefCell::new(None) };
}

fn current() -> Count {
    static ALL: OnceLock<Count> = OnceLock::new();
    #[cfg(any(test, feature = "test-support"))]
    if let Some(here) = HERE.with(|h| h.borrow().clone()) {
        return here;
    }
    ALL.get_or_init(|| Arc::new(watch::Sender::new(0))).clone()
}

/// One call still to be ended, until this is dropped.
#[must_use = "the call counts as ended when this is dropped"]
pub struct OpenCall(Count);

impl OpenCall {
    pub fn begin() -> Self {
        let count = current();
        count.send_modify(|n| *n += 1);
        Self(count)
    }
}

impl Drop for OpenCall {
    fn drop(&mut self) {
        self.0.send_modify(|n| *n = n.saturating_sub(1));
    }
}

/// The count, and its changes.
pub fn count() -> watch::Receiver<usize> {
    current().subscribe()
}

/// Tests: the calls begun on this thread are counted apart from every
/// other test's, until this is dropped.
#[cfg(any(test, feature = "test-support"))]
#[must_use = "this thread counts with the others again when this is dropped"]
pub struct CountHere(());

#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn count_here() -> CountHere {
    HERE.with(|h| *h.borrow_mut() = Some(Arc::new(watch::Sender::new(0))));
    CountHere(())
}

#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
impl Drop for CountHere {
    fn drop(&mut self) {
        HERE.with(|h| *h.borrow_mut() = None);
    }
}

#[cfg(test)]
#[path = "open_calls_tests.rs"]
mod tests;
