// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// What a button may hold the window for (TASK-1333 #1).
const SOON: Duration = Duration::from_millis(200);
const LONG: Duration = Duration::from_secs(20);

/// A device; it says so when it is closed.
struct Fake(&'static str, mpsc::Sender<&'static str>);

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = self.1.send(self.0);
    }
}

type Slot = Mutex<DeviceSlot<Fake>>;

fn slot() -> &'static Slot {
    Box::leak(Box::new(Mutex::new(DeviceSlot::new())))
}

/// A device that opens when the test says so; its thread is at it.
struct Late {
    open_now: mpsc::Sender<bool>,
    done: mpsc::Receiver<(u64, bool)>,
}

fn start_late(
    slot: &'static Slot,
    name: &'static str,
    closed: &mpsc::Sender<&'static str>,
) -> Late {
    let (open_now, wait) = mpsc::channel();
    let (tell, done) = mpsc::channel();
    let (at_it, opening) = mpsc::channel();
    let closed = closed.clone();
    let began = Instant::now();
    DeviceSlot::start(
        slot,
        // (Its own limit, so a start that waits fails here and doesn't hang.)
        move || {
            at_it.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(3))
                .unwrap_or(false)
                .then(|| Fake(name, closed))
        },
        move |turn, opened| tell.send((turn, opened)).unwrap(),
    );
    assert!(began.elapsed() < SOON, "the start waited for the device");
    opening.recv_timeout(LONG).expect("opening");
    Late { open_now, done }
}

#[test]
fn a_late_device_holds_nobody() {
    let (closed, closes) = mpsc::channel();
    let slot = slot();
    let late = start_late(slot, "a", &closed);
    let began = Instant::now();
    assert!(DeviceSlot::is_current(slot, 1));
    assert!(began.elapsed() < SOON, "asking waited for the device");
    late.open_now.send(true).unwrap();
    assert_eq!(late.done.recv_timeout(LONG), Ok((1, true)));
    // It stays open until it is stopped, and then it is the caller's.
    assert!(closes.try_recv().is_err());
    let device = DeviceSlot::stop(slot).expect("open");
    assert!(closes.try_recv().is_err());
    drop(device);
    assert_eq!(closes.try_recv(), Ok("a"));
    assert!(!DeviceSlot::is_current(slot, 1));
}

#[test]
fn a_device_that_does_not_open_is_said() {
    let (closed, _closes) = mpsc::channel();
    let slot = slot();
    let late = start_late(slot, "a", &closed);
    late.open_now.send(false).unwrap();
    assert_eq!(late.done.recv_timeout(LONG), Ok((1, false)));
    assert!(DeviceSlot::stop(slot).is_none());
}

#[test]
fn stopped_while_it_opens_it_closes_again_unsaid() {
    let (closed, closes) = mpsc::channel();
    let slot = slot();
    let late = start_late(slot, "a", &closed);
    let began = Instant::now();
    assert!(DeviceSlot::stop(slot).is_none());
    assert!(began.elapsed() < SOON, "the stop waited for the device");
    late.open_now.send(true).unwrap();
    assert_eq!(closes.recv_timeout(LONG), Ok("a"));
    // (Its thread is over: nobody is left to say anything.)
    assert_eq!(
        late.done.recv_timeout(LONG),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    assert!(DeviceSlot::stop(slot).is_none());
}

#[test]
fn another_start_takes_the_place_of_the_one_before() {
    let (closed, closes) = mpsc::channel();
    let slot = slot();
    let first = start_late(slot, "first", &closed);
    let second = start_late(slot, "second", &closed);
    second.open_now.send(true).unwrap();
    assert_eq!(second.done.recv_timeout(LONG), Ok((2, true)));
    // The first one opens last, and doesn't push the second one out.
    first.open_now.send(true).unwrap();
    assert_eq!(closes.recv_timeout(LONG), Ok("first"));
    assert!(first.done.recv_timeout(LONG).is_err());
    assert_eq!(DeviceSlot::stop(slot).expect("open").0, "second");
    assert_eq!(closes.recv_timeout(LONG), Ok("second"));
    // An open one closes as the next one starts.
    let third = start_late(slot, "third", &closed);
    third.open_now.send(true).unwrap();
    assert!(third.done.recv_timeout(LONG).unwrap().1);
    let _fourth = start_late(slot, "fourth", &closed);
    assert_eq!(closes.recv_timeout(LONG), Ok("third"));
}
