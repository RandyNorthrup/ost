// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What OST follows on the desktop's message bus (D-Bus) for as long as it
//! runs, kept over a lost connection (TASK-1306): the loss is noticed, said
//! in the log, and the connection made again.
//!
//! A connection that ended doesn't show by itself: a zbus property's stream
//! falls silent then instead of ending, so whoever waits only for the next
//! change waits for good. [`keep`] waits for the connection's end as well.

use std::future::Future;
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::time::Instant;

/// Makes a connection to a bus (a test gives its own bus).
pub(crate) type Connect =
    Box<dyn Fn() -> BoxFuture<'static, zbus::Result<zbus::Connection>> + Send + Sync>;

/// The system's bus.
pub(crate) fn system() -> Connect {
    Box::new(|| Box::pin(zbus::Connection::system()))
}

/// The user's session bus.
pub(crate) fn session() -> Connect {
    Box::new(|| Box::pin(zbus::Connection::session()))
}

/// A connection used now and then, kept in `slot`: the one there while it's
/// open, else a new one from `connect` (true: what OST serves on it has to
/// be put there again).
pub(crate) async fn kept(
    slot: &tokio::sync::Mutex<Option<zbus::Connection>>,
    connect: &Connect,
) -> zbus::Result<(zbus::Connection, bool)> {
    let mut slot = slot.lock().await;
    if let Some(bus) = slot.as_ref().filter(|b| !b.is_closed()) {
        return Ok((bus.clone(), false));
    }
    let bus = connect().await?;
    *slot = Some(bus.clone());
    Ok((bus, true))
}

/// Something followed on a bus by [`keep`].
pub(crate) trait Follow: Send {
    /// What it is, for the log ("the screen lock").
    fn what(&self) -> &'static str;
    /// Follow it on `bus`: subscribe, then read how it stands now (a change
    /// missed while there was no connection counts like any other), then
    /// `up.following()`, then each change. It needn't notice the
    /// connection's end.
    fn follow(
        &mut self,
        bus: &zbus::Connection,
        up: &mut Up<'_>,
    ) -> impl Future<Output = zbus::Result<()>> + Send;
}

/// [`Follow::follow`] says here that it's following now.
pub(crate) struct Up<'a> {
    what: &'static str,
    pace: &'a mut Pace,
    followed: bool,
}

impl Up<'_> {
    pub(crate) fn following(&mut self) {
        self.followed = true;
        if self.pace.following() {
            tracing::info!("following {}", self.what);
        }
    }
}

/// Follow `it` until OST exits, on a connection from `connect`; made again,
/// after a pause, whenever it's lost or couldn't be had.
pub(crate) async fn keep(connect: Connect, mut it: impl Follow) {
    let mut pace = Pace::default();
    loop {
        let what = it.what();
        let mut up = Up {
            what,
            pace: &mut pace,
            followed: false,
        };
        let why = match connect().await {
            Ok(bus) => tokio::select! {
                biased;
                () = bus.closed() => "the connection to the message bus was lost".to_owned(),
                r = it.follow(&bus, &mut up) => match r {
                    Ok(()) => "its signals ended".to_owned(),
                    Err(e) => e.to_string(),
                },
            },
            Err(e) => format!("no connection to the message bus: {e}"),
        };
        let followed = up.followed;
        match pace.ended(followed, Instant::now()) {
            Some(times) if followed => {
                tracing::warn!(times, "not following {what} now: {why}; trying again");
            }
            Some(_) => tracing::info!("not following {what} now: {why}; trying again"),
            None => tracing::debug!("not following {what} now: {why}"),
        }
        tokio::time::sleep(pace.pause()).await;
    }
}

/// The pause before the next try: the first, the longest it grows to after
/// a loss...
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(30);
/// ...while it was never there at all (no logind, no NetworkManager).
const NEVER_THERE_PAUSE: Duration = Duration::from_secs(5 * 60);
/// A connection lost over and over gets a line in the log this often...
const LINE_EVERY: Duration = Duration::from_secs(60);
/// ...but one that doesn't come back gets its line after this many tries.
const GONE_AFTER: u32 = 3;

/// How soon to try again, and when to say something, so that a bus that's
/// gone, or one that drops OST again and again, costs neither a busy loop
/// nor a log full of it.
#[derive(Debug, Default)]
pub(crate) struct Pace {
    /// Tries in a row that didn't get as far as following.
    failed: u32,
    /// It was followed once, so it's there on this computer.
    there: bool,
    /// What the log says now: following or not (None: nothing yet).
    said: Option<bool>,
    line_at: Option<Instant>,
    /// Ends since the last line about one.
    ends: u32,
}

impl Pace {
    /// It's following now: whether to say so.
    pub(crate) fn following(&mut self) -> bool {
        self.failed = 0;
        self.there = true;
        self.said.replace(true) != Some(true)
    }

    /// A try ended at `now`, after it had `followed` or not: Some when to
    /// say so, with how many ends the line stands for.
    pub(crate) fn ended(&mut self, followed: bool, now: Instant) -> Option<u32> {
        self.ends += 1;
        self.failed = if followed { 0 } else { self.failed + 1 };
        let lately = self.line_at.is_some_and(|t| now - t < LINE_EVERY);
        if self.said == Some(false) || (lately && self.failed < GONE_AFTER) {
            return None;
        }
        self.said = Some(false);
        self.line_at = Some(now);
        Some(std::mem::take(&mut self.ends))
    }

    /// How long to wait before the next try: a second after a connection
    /// that worked, twice as long after each further one that didn't, and
    /// longest where it never worked.
    pub(crate) fn pause(&self) -> Duration {
        let doublings = self.failed.saturating_sub(1).min(9);
        (FIRST_PAUSE * 2u32.pow(doublings)).min(if self.there {
            LONGEST_PAUSE
        } else {
            NEVER_THERE_PAUSE
        })
    }
}

#[cfg(test)]
#[path = "message_bus_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "message_bus_fixture_tests.rs"]
pub(crate) mod fixture_tests;
