// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An answered call's mute as the others see it (TASK-1143).
//!
//! Teams' callee tells the conversation its endpoint state (the
//! conversation's `updateEndpointState` link, from the attach's join
//! answer) when it accepts, and again on each mute and unmute
//! (`evaluateEndpointStatesForAccept`, `updateEndpointStateForMute`). The
//! others' tiles show the mute from it.
//!
//! What is told is what holds at the end: each tell notes the state at
//! once (its turn, under the caller's lock), and one request at a time
//! sends the latest state noted. A tell that finds a newer one already
//! sent sends nothing. A failed request leaves the state untold until the
//! next tell, which sends the latest: there's no retry, as for a placed
//! call's. A request gets [`SEND_LIMIT`] (the client's own read limit is
//! a minute): one that hangs doesn't hold the later tells back, and should
//! it still arrive, its lower sequence number says it's older.

use super::call_request::Request;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// How long one endpoint state request may take.
pub const SEND_LIMIT: Duration = Duration::from_secs(10);

/// Where an answered call tells its mute, and what it last told.
pub struct Teller {
    inner: Arc<Inner>,
}

struct Inner {
    link: String,
    from: serde_json::Value,
    http: reqwest::Client,
    /// The call's Skype token (a newer one is used when there is one).
    skype_token: String,
    /// The state to tell: its turn, times two, plus one when muted.
    wanted: AtomicU64,
    /// One request at a time; the turn last told.
    told: tokio::sync::Mutex<u64>,
    /// The body's `endpointStateSequenceNumber`.
    seq: AtomicU64,
    /// How long a request may take ([`SEND_LIMIT`]).
    limit: Duration,
}

/// The state noted after `wanted`: the next turn, with `muted`.
fn next_wanted(wanted: u64, muted: bool) -> u64 {
    (((wanted >> 1) + 1) << 1) | u64::from(muted)
}

impl Teller {
    pub fn new(
        link: String,
        from: serde_json::Value,
        http: reqwest::Client,
        skype_token: String,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                link,
                from,
                http,
                skype_token,
                wanted: AtomicU64::new(0),
                told: tokio::sync::Mutex::new(0),
                seq: AtomicU64::new(0),
                limit: SEND_LIMIT,
            }),
        }
    }

    /// The same teller with requests limited to `limit` (tests: a short
    /// one). Before any tell.
    #[cfg(any(test, feature = "test-support"))]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub fn with_limit(mut self, limit: Duration) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.limit = limit;
        }
        self
    }

    /// The call's client and current token, for its other conversation
    /// requests (the meeting's unmute, TASK-1149).
    pub fn auth(&self) -> (reqwest::Client, String) {
        (
            self.inner.http.clone(),
            super::incoming::current_skype_token(&self.inner.skype_token),
        )
    }

    /// Tell the conversation we're `muted` (or not). Noted now; the
    /// request sends the latest state noted when its turn comes.
    pub fn tell(&self, muted: bool) -> Request<()> {
        let _ = self
            .inner
            .wanted
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |w| {
                Some(next_wanted(w, muted))
            });
        let inner = Arc::clone(&self.inner);
        Box::pin(async move { inner.send_latest().await })
    }
}

impl Inner {
    async fn send_latest(&self) -> anyhow::Result<()> {
        let mut told = self.told.lock().await;
        let wanted = self.wanted.load(Ordering::SeqCst);
        let turn = wanted >> 1;
        if turn <= *told {
            return Ok(());
        }
        let muted = wanted & 1 == 1;
        let n = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let body = super::outgoing::endpoint_state_body(&self.from, muted, n);
        let token = super::incoming::current_skype_token(&self.skype_token);
        let sent =
            super::outgoing::cc_post(&self.http, &token, &self.link, &body, "Endpoint state");
        tokio::time::timeout(self.limit, sent)
            .await
            .map_err(|_| anyhow::anyhow!("Endpoint state: no answer in {:?}", self.limit))??;
        *told = turn;
        Ok(())
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn each_tell_is_a_new_turn_with_its_own_state() {
        let a = next_wanted(0, true);
        assert_eq!((a >> 1, a & 1), (1, 1));
        let b = next_wanted(a, false);
        assert_eq!((b >> 1, b & 1), (2, 0));
        let c = next_wanted(b, false);
        assert_eq!((c >> 1, c & 1), (3, 0));
    }
}
