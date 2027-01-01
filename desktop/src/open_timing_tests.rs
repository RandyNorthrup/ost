// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! open_timing: the open's clock and number, and the `ost_perf` lines it
//! logs (only when they're wanted).

use super::*;
use std::sync::{Arc, Mutex as StdMutex};

/// A tracing writer into a shared buffer.
#[derive(Clone, Default)]
struct Lines(Arc<StdMutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Lines {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).to_string()
    }
}

fn subscriber(filter: &str, out: Lines) -> impl tracing::Subscriber {
    teams_cli::test_support::keep_log_lines();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(filter))
        .with_writer(move || out.clone())
        .with_ansi(false)
        .finish()
}

#[test]
fn round_keeps_a_tenth_of_a_millisecond() {
    assert_eq!(round(12.34), 12.3);
    assert_eq!(round(12.35_f64 + 1e-9), 12.4);
    assert_eq!(round(0.0), 0.0);
}

#[test]
fn a_watch_counts_up() {
    let w = Watch::start();
    let a = w.ms();
    assert!(a >= 0.0);
    assert!(w.ms() >= a);
}

/// Each pick is a new open, numbered in turn, timed from a click just
/// before it; with ost_perf at debug, the stages are logged with numbers
/// only, and with it off nothing is.
#[test]
fn opens_are_numbered_and_logged_only_when_wanted() {
    // (One test: OPEN and CLICK are the process's.)
    let quiet = Lines::default();
    tracing::subscriber::with_default(subscriber("info", quiet.clone()), || {
        assert!(!enabled());
        let first = open_started();
        assert!(first >= 1);
        assert_eq!(open_number(), first);
        mark("messages shown", 3.0, 7);
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        assert_eq!(rt.block_on(timed("request", async { 5 })), 5);
    });
    assert_eq!(quiet.text(), "");

    let out = Lines::default();
    tracing::subscriber::with_default(subscriber("ost_perf=debug", out.clone()), || {
        assert!(enabled());
        let before = open_number();
        click();
        let n = open_started();
        assert_eq!(n, before + 1);
        assert_eq!(open_number(), n);
        assert!(since_open() >= 0.0);
        mark("messages shown", 12.345, 42);
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        assert_eq!(
            rt.block_on(timed("load messages", async { "done" })),
            "done"
        );
    });
    let text = out.text();
    assert!(text.contains("open: chat picked"), "{text}");
    assert!(text.contains("clicked=true"), "{text}");
    assert!(text.contains("messages shown"), "{text}");
    assert!(text.contains("took_ms=12.3"), "{text}");
    assert!(text.contains("count=42"), "{text}");
    assert!(text.contains("load messages"), "{text}");
    assert!(text.contains("started_ms="), "{text}");
}
