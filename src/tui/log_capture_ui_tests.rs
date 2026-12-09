// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The log buffer as tracing's writer.

use super::*;

#[test]
fn tracing_output_lands_in_the_buffer_line_by_line() {
    let buf = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buf.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!("first event");
        tracing::warn!(n = 2, "second event");
        tracing::trace!("not at this level");
    });
    let lines = buf.drain();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("INFO") && lines[0].ends_with("first event"));
    assert!(lines[1].contains("WARN") && lines[1].contains("second event n=2"));
}

#[test]
fn a_flush_hands_over_a_partial_line_once() {
    let buf = LogBuffer::new();
    let mut w = buf.make_writer();
    assert_eq!(w.write(b"half a ").unwrap(), 7);
    w.flush().unwrap();
    assert_eq!(buf.drain(), ["half a "]);
    // Nothing pending: a flush adds nothing.
    w.flush().unwrap();
    assert!(buf.drain().is_empty());
    // A line split across writes, with bytes that aren't UTF-8.
    w.write_all(b"ab").unwrap();
    w.write_all(b"c\xff\nrest").unwrap();
    assert_eq!(buf.drain(), ["abc\u{FFFD}"]);
    drop(w);
    assert_eq!(buf.drain(), ["rest"], "dropping flushes");
}

#[test]
fn a_poisoned_buffer_still_takes_lines() {
    let buf = LogBuffer::new();
    let inner = buf.inner.clone();
    let _ = std::thread::spawn(move || {
        let _guard = inner.lock().unwrap();
        panic!("poison the log buffer");
    })
    .join();
    assert!(buf.inner.is_poisoned());
    buf.push("after".into());
    assert_eq!(buf.drain(), ["after"]);
}
