// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! A microphone or speaker that a button starts: the speaker test's tone,
//! the microphone test and its meter, the voice profile's recording
//! (TASK-1333).
//!
//! Opening one waits for the sound server: a headset that switches to its
//! call profile takes most of a second, a stopped server all three seconds
//! a call allows (`opened_in_time` in calling/audio.rs). So it opens on a
//! thread of its own, and nobody waits for it under the lock.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// What is open, and whose turn it is: every start and stop takes a new
/// turn, so a device that opens after it was stopped closes again.
pub struct DeviceSlot<T> {
    turn: u64,
    open: Option<T>,
}

fn lock<T>(slot: &Mutex<DeviceSlot<T>>) -> MutexGuard<'_, DeviceSlot<T>> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T> DeviceSlot<T> {
    pub const fn new() -> Self {
        Self {
            turn: 0,
            open: None,
        }
    }

    fn next_turn(slot: &Mutex<Self>) -> (u64, Option<T>) {
        let mut s = lock(slot);
        s.turn += 1;
        (s.turn, s.open.take())
    }

    /// Let go of the device, or of the one that is still opening. What was
    /// open is the caller's now.
    pub fn stop(slot: &Mutex<Self>) -> Option<T> {
        Self::next_turn(slot).1
    }

    /// Whether nobody has started or stopped it since that turn's start.
    pub fn is_current(slot: &Mutex<Self>, turn: u64) -> bool {
        lock(slot).turn == turn
    }
}

impl<T: Send + 'static> DeviceSlot<T> {
    /// Open a device with `open`, in place of the one before, and return at
    /// once. `done` gets this start's turn and whether it opened, on the
    /// thread that opened it; it isn't called when the device was stopped or
    /// started again meanwhile.
    pub fn start(
        slot: &'static Mutex<Self>,
        open: impl FnOnce() -> Option<T> + Send + 'static,
        done: impl FnOnce(u64, bool) + Send + 'static,
    ) {
        let (turn, before) = Self::next_turn(slot);
        drop(before);
        std::thread::spawn(move || {
            let device = open();
            let opened = device.is_some();
            {
                let mut s = lock(slot);
                if s.turn != turn {
                    // (Closed outside the lock.)
                    drop(s);
                    return;
                }
                s.open = device;
            }
            done(turn, opened);
        });
    }
}

#[cfg(test)]
#[path = "device_slot_tests.rs"]
mod tests;
