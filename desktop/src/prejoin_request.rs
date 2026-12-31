// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use std::sync::atomic::{AtomicU64, Ordering};

use super::{CallSlot, Preheat, call_slot, calling, dispose_preheat, runtime};

/// The current pre-join page, including a page that doesn't start a preheat.
/// Advance on the Qt thread before resetting the page or spawning any work.
#[derive(Clone, Copy, Default)]
pub(super) struct PrejoinRequest(u64);

static PREJOIN_REQUEST: AtomicU64 = AtomicU64::new(0);

impl PrejoinRequest {
    pub(super) fn new() -> Self {
        Self(PREJOIN_REQUEST.fetch_add(1, Ordering::SeqCst) + 1)
    }

    /// Its number: a newer page's is larger.
    pub(super) fn id(self) -> u64 {
        self.0
    }

    pub(super) fn is_current(self) -> bool {
        PREJOIN_REQUEST.load(Ordering::SeqCst) == self.0
    }

    /// Check under the slot lock: an out-of-order task must neither
    /// install an old preheat nor take a newer one out of the slot.
    pub(super) fn replace_preheat(self, slot: &mut CallSlot, next: Option<Preheat>) -> bool {
        if !self.is_current() {
            return false;
        }
        if let Some(old) = std::mem::replace(&mut slot.preheat, next) {
            old.stop.notify_one();
            dispose_preheat(slot, old);
        }
        true
    }

    pub(super) fn withdraw_preheat(self) {
        runtime().spawn(async move {
            let mut slot = call_slot().lock().await;
            self.replace_preheat(&mut slot, None);
        });
    }

    pub(super) fn queue(
        self,
        qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
        apply: impl FnOnce() + Send + 'static,
    ) {
        // A result already queued before the next page opened is stale too.
        let _ = qt.queue(move |_| self.publish_if_current(apply));
    }

    fn publish_if_current(self, apply: impl FnOnce()) {
        if self.is_current() {
            apply();
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn placing(tag: &str) -> (Preheat, tokio::sync::oneshot::Receiver<()>) {
        let (cancel, cancelled) = tokio::sync::oneshot::channel();
        (
            Preheat {
                page: PrejoinRequest::default(),
                url: String::new(),
                tag: tag.into(),
                call: None,
                cancel: Some(cancel),
                stop: Default::default(),
                breakout: None,
                joining: false,
                early: Vec::new(),
            },
            cancelled,
        )
    }

    #[test]
    fn rejected_link_withdraws_preheat_and_drops_queued_result() {
        let mut slot = CallSlot::default();
        let old = PrejoinRequest::new();
        let (preheat, mut cancelled) = placing("old");
        assert!(old.replace_preheat(&mut slot, Some(preheat)));
        let finish_queued = |info: &mut &str| old.publish_if_current(|| *info = "old meeting");

        let rejected = PrejoinRequest::new();
        let mut info = "unsupportedLink";
        finish_queued(&mut info); // Qt gets the result before the withdrawal task runs.
        assert_eq!(info, "unsupportedLink");
        assert!(rejected.replace_preheat(&mut slot, None));
        assert_eq!(cancelled.try_recv(), Ok(()));
        assert!(slot.preheat.is_none());

        assert!(!old.replace_preheat(&mut slot, Some(placing("delayed").0)));
        assert!(slot.preheat.is_none());

        let newer = PrejoinRequest::new();
        let (preheat, mut cancelled) = placing("newer");
        assert!(newer.replace_preheat(&mut slot, Some(preheat)));
        assert!(!rejected.replace_preheat(&mut slot, None));
        assert_eq!(slot.preheat.as_ref().map(|p| p.tag.as_str()), Some("newer"));
        assert_eq!(
            cancelled.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        newer.publish_if_current(|| info = "new meeting");
        assert_eq!(info, "new meeting");
    }
}
