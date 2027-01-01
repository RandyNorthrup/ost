// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the window asks of a meeting's recorder (start or stop the
//! recording, the transcript, Copilot or captions). A start may wait up to
//! 20 s for the recorder, invited first. Each request belongs to the call it
//! was pressed in ([`Pressed`]), shown or on hold, and a Stop takes back a
//! start still waiting.

use super::call_pressed::Pressed;
use super::*;
use std::sync::{Arc, Mutex};
use teams_cli::calling::recorder::{Command, Meeting};

/// How often the recorder is looked for, and how many times.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(250);
const LOOKS: u32 = 80;

/// The presses not over yet, in the order they were made.
static UNDER_WAY: Mutex<Vec<Arc<Press>>> = Mutex::new(Vec::new());

struct Press {
    call: Option<OpQueue>,
    command: Command,
    /// Neither sent nor taken back yet: whoever swaps it decides.
    open: AtomicBool,
    /// Locked until the press is over.
    over: Arc<tokio::sync::Mutex<()>>,
}

/// A press of one of the recorder's commands, noted on the Qt thread as it's
/// made.
pub(super) struct RecorderPress {
    pressed: Pressed,
    press: Arc<Press>,
    /// The starts a Stop goes after: sent already, or not all its own.
    before: Vec<Arc<Press>>,
    /// This Stop took back a start.
    took_back: bool,
    _over: Option<tokio::sync::OwnedMutexGuard<()>>,
}

/// What's next, decided under the slot's lock.
enum Step {
    Send(Request<()>),
    Invite(Request<()>),
    Wait,
}

impl RecorderPress {
    pub(super) fn note(pressed: Pressed, command: Command) -> Self {
        let over = Arc::new(tokio::sync::Mutex::new(()));
        let guard = over.clone().try_lock_owned();
        let press = Arc::new(Press {
            call: pressed.queue().cloned(),
            command,
            open: AtomicBool::new(true),
            over,
        });
        let mut under_way = UNDER_WAY.lock().unwrap_or_else(|e| e.into_inner());
        let mut before = Vec::new();
        let mut took_back = false;
        for p in under_way.iter().filter(|_| command.is_stop()) {
            let same = p.call.is_some() && p.call == press.call;
            if !same || p.command.is_stop() {
                continue;
            }
            if command.takes_back(p.command) && p.open.swap(false, Ordering::SeqCst) {
                took_back = true;
            } else {
                before.push(p.clone());
            }
        }
        under_way.push(press.clone());
        Self {
            pressed,
            press,
            before,
            took_back,
            // (Nobody else has it yet: always there.)
            _over: guard.ok(),
        }
    }

    /// Send the command, inviting the recorder first as Teams does when it
    /// isn't in the call. None when it went to nobody: the call is gone, or
    /// a Stop took it back (or this Stop did, and nothing else runs).
    pub(super) async fn send(
        self,
        organizer: String,
        spoken_language: String,
    ) -> Option<anyhow::Result<()>> {
        for p in &self.before {
            drop(p.over.lock().await);
        }
        let auth = self.pressed.answered_auth().await;
        let mut meeting = Meeting {
            organizer,
            spoken_language,
            ..Default::default()
        };
        for look in 0..=LOOKS {
            if look > 0 {
                tokio::time::sleep(LOOK_EVERY).await;
            }
            let step = self.step(&mut *call_slot().lock().await, &auth, &mut meeting, look)?;
            match step {
                Step::Send(request) => return Some(request.await),
                Step::Invite(request) => {
                    if let Err(e) = request.await {
                        return Some(Err(e));
                    }
                }
                Step::Wait => {}
            }
        }
        Some(Err(anyhow::anyhow!("The meeting's recorder didn't join")))
    }

    fn step(
        &self,
        slot: &mut CallSlot,
        auth: &Option<anyhow::Result<CallAuth>>,
        meeting: &mut Meeting,
        look: u32,
    ) -> Option<Step> {
        let command = self.press.command;
        let Some(call) = self.pressed.itself(slot) else {
            tracing::info!(
                ?command,
                "recorder: the call it was pressed in is gone; not sent"
            );
            return None;
        };
        if self.took_back && !command.runs(&either!(&call, c => c.processing())) {
            tracing::info!(?command, "recorder: only a start still waiting was stopped");
            return None;
        }
        if !self.press.open.load(Ordering::SeqCst) {
            tracing::info!(?command, "recorder: stopped before it was sent; not sent");
            return None;
        }
        (meeting.title, meeting.ical_uid) = match &call {
            MediaCall::Placed(c) => c
                .meeting_info()
                .map(|i| (i.title, i.ical_uid))
                .unwrap_or_default(),
            MediaCall::Answered(c) => {
                let m = c.recorder_meeting();
                (m.title, m.ical_uid)
            }
        };
        let step = if either!(&call, c => c.has_recorder()) {
            if !self.press.open.swap(false, Ordering::SeqCst) {
                return None;
            }
            Step::Send(command_request(&call, auth, command, meeting))
        } else if look == 0 {
            Step::Invite(match &call {
                MediaCall::Placed(c) => c.add_recorder_request(meeting),
                MediaCall::Answered(c) => match loaded_auth(auth) {
                    Ok(auth) => c.add_recorder_request(auth, meeting),
                    Err(e) => teams_cli::calling::call_request::failed(e),
                },
            })
        } else {
            Step::Wait
        };
        Some(step)
    }
}

impl Drop for RecorderPress {
    fn drop(&mut self) {
        let mut under_way = UNDER_WAY.lock().unwrap_or_else(|e| e.into_inner());
        under_way.retain(|p| !Arc::ptr_eq(p, &self.press));
    }
}

/// `command` to the recorder of the meeting `call`.
fn command_request(
    call: &MediaCall<'_>,
    auth: &Option<anyhow::Result<CallAuth>>,
    command: Command,
    meeting: &Meeting,
) -> Request<()> {
    match call {
        MediaCall::Placed(c) => c.recorder_command_request(command, meeting),
        MediaCall::Answered(c) => match loaded_auth(auth) {
            Ok(auth) => c.recorder_command_request(auth, command, meeting),
            Err(e) => teams_cli::calling::call_request::failed(e),
        },
    }
}

/// Send the recorder of the call pressed a command it needn't be invited
/// for (the captions' language); None once that call is gone.
pub(super) async fn command(
    pressed: &Pressed,
    command: Command,
    meeting: &Meeting,
) -> Option<anyhow::Result<()>> {
    let auth = pressed.answered_auth().await;
    let request = pressed
        .itself(&mut *call_slot().lock().await)
        .map(|call| command_request(&call, &auth, command, meeting))?;
    Some(request.await)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "recorder_press_logic_tests.rs"]
mod tests;
