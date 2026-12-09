// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Timing of a conversation's open, from the click to its messages on
//! screen (TASK-0457): debug-level lines under the `ost_perf` target,
//! each with the milliseconds since the chat was picked. They name stages,
//! counts and sizes only: never a message's content, a chat's name or a
//! token. Turn them on with `RUST_LOG=ost_perf=debug`.

use std::sync::Mutex;
use std::time::Instant;

/// The log target.
pub const TARGET: &str = "ost_perf";

/// When the open in progress began, and its number (each pick of a chat
/// is a new open; a reload of the open chat keeps the open's clock).
static OPEN: Mutex<Option<(u64, Instant)>> = Mutex::new(None);

/// Whether the lines are wanted (so callers skip measuring otherwise).
pub fn enabled() -> bool {
    tracing::enabled!(target: TARGET, tracing::Level::DEBUG)
}

/// A chat was picked: its open's clock starts.
pub fn open_started() -> u64 {
    // The open's clock starts at the click on its row when there was one
    // just before (the chat list's handler runs first).
    let clicked = CLICK
        .lock()
        .unwrap()
        .take()
        .filter(|t| t.elapsed().as_secs() < 5);
    let start = clicked.unwrap_or_else(Instant::now);
    let mut open = OPEN.lock().unwrap();
    let n = open.map_or(1, |(n, _)| n + 1);
    *open = Some((n, start));
    if enabled() {
        tracing::debug!(
            target: TARGET,
            open = n,
            at_ms = round(start.elapsed().as_secs_f64() * 1000.0),
            clicked = clicked.is_some(),
            "open: chat picked"
        );
    }
    n
}

/// When a chat's row was last clicked (`click`).
static CLICK: Mutex<Option<Instant>> = Mutex::new(None);

/// A chat's row was clicked: the open that follows is timed from here.
pub fn click() {
    *CLICK.lock().unwrap() = Some(Instant::now());
}

/// Milliseconds since the open in progress began.
pub fn since_open() -> f64 {
    OPEN.lock()
        .unwrap()
        .map_or(0.0, |(_, t)| t.elapsed().as_secs_f64() * 1000.0)
}

/// The open in progress's number (0 before the first).
pub fn open_number() -> u64 {
    OPEN.lock().unwrap().map_or(0, |(n, _)| n)
}

/// A stage reached, with how long it took (`took_ms`) and its count of
/// things (messages, bytes…), all numbers.
pub fn mark(stage: &str, took_ms: f64, count: i64) {
    if enabled() {
        tracing::debug!(
            target: TARGET,
            open = open_number(),
            at_ms = round(since_open()),
            took_ms = round(took_ms),
            count,
            "{stage}"
        );
    }
}

/// Time a future (one request), logging when it started and how long it
/// took under `stage`.
pub async fn timed<F: std::future::Future>(stage: &str, fut: F) -> F::Output {
    if !enabled() {
        return fut.await;
    }
    let start = Instant::now();
    let started_at = since_open();
    let out = fut.await;
    tracing::debug!(
        target: TARGET,
        open = open_number(),
        at_ms = round(since_open()),
        started_ms = round(started_at),
        took_ms = round(start.elapsed().as_secs_f64() * 1000.0),
        "{stage}"
    );
    out
}

/// A stopwatch for a synchronous stage.
pub struct Watch(Instant);

impl Watch {
    pub fn start() -> Self {
        Self(Instant::now())
    }
    pub fn ms(&self) -> f64 {
        self.0.elapsed().as_secs_f64() * 1000.0
    }
}

fn round(ms: f64) -> f64 {
    (ms * 10.0).round() / 10.0
}

#[cfg(test)]
#[path = "open_timing_tests.rs"]
mod tests;
