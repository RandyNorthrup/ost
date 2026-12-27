// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! The microphones and speakers the settings and call windows list, kept
//! from the sound server's last answer (TASK-1211).
//!
//! Asking the sound server waits for it: a few milliseconds as a rule,
//! seconds when it is stopped or stuck. So nobody on the main thread asks.
//! A caller gets the last list at once, and a thread asks for a fresh one:
//! one thread, whoever and however many ask. A question that failed says
//! nothing about the devices: the last list stands, and the same thread
//! asks again until the server answers. Before the first answer the list is
//! unknown (`"known": false`), which is not the same as empty.

use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::json;
use teams_cli::calling::audio::DevicePicture;

/// The pause before a failed question is asked again (none when someone
/// asks meanwhile). A server that took the question and never answered has
/// already cost the query's own limit; one that is gone answers at once.
const PAUSE: Duration = Duration::from_secs(2);

/// How old the list may be for a call that goes by it all the time (its
/// tiles move): then a fresh one is asked for, so a speaker plugged in or
/// chosen elsewhere shows.
const FRESH: Duration = Duration::from_secs(5);

/// The last answer to a question that may take long, and at most one such
/// question under way.
pub struct Kept<P> {
    state: Mutex<State<P>>,
    asked_again: Condvar,
    pause: Duration,
}

struct State<P> {
    last: Option<P>,
    /// When it came.
    came: Option<Instant>,
    asking: bool,
    /// Someone asked while the question was under way.
    again: bool,
    /// Who is told of the next answer: the last one who asked to be.
    tell: Option<Box<dyn FnOnce() + Send>>,
}

impl<P: Clone + Send + 'static> Kept<P> {
    pub fn new(pause: Duration) -> Self {
        Self {
            state: Mutex::new(State {
                last: None,
                came: None,
                asking: false,
                again: false,
                tell: None,
            }),
            asked_again: Condvar::new(),
            pause,
        }
    }

    fn state(&self) -> MutexGuard<'_, State<P>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The last answer; `None` before the first.
    pub fn last(&self) -> Option<P> {
        self.state().last.clone()
    }

    /// Whether to ask again: the last answer is older than `age`, or there
    /// is none yet, and no question is under way.
    pub fn is_due(&self, age: Duration) -> bool {
        let state = self.state();
        !state.asking && state.came.is_none_or(|came| came.elapsed() > age)
    }

    /// Have `query` asked on a thread of its own, until it answers, then
    /// `answered` called there; without one, whoever asked before and still
    /// waits is told. With a question under way this only ends its pause.
    /// Never waits.
    pub fn ask(
        self: &Arc<Self>,
        mut query: impl FnMut() -> Option<P> + Send + 'static,
        answered: Option<Box<dyn FnOnce() + Send>>,
    ) {
        {
            let mut state = self.state();
            if answered.is_some() {
                state.tell = answered;
            }
            if state.asking {
                state.again = true;
                self.asked_again.notify_all();
                return;
            }
            state.asking = true;
            state.again = false;
        }
        let kept = self.clone();
        let started = std::thread::Builder::new()
            .name("ost-devices".into())
            .spawn(move || {
                let tell = loop {
                    let answer = query();
                    let mut state = kept.state();
                    if answer.is_some() {
                        state.last = answer;
                        state.came = Some(Instant::now());
                        state.asking = false;
                        break state.tell.take();
                    }
                    let (mut state, _) = kept
                        .asked_again
                        .wait_timeout_while(state, kept.pause, |s| !s.again)
                        .unwrap_or_else(|e| e.into_inner());
                    state.again = false;
                };
                if let Some(tell) = tell {
                    tell();
                }
            });
        if let Err(e) = started {
            tracing::warn!("audio devices: no thread to ask on: {e}");
            self.state().asking = false;
        }
    }
}

static DEVICES: LazyLock<Arc<Kept<DevicePicture>>> = LazyLock::new(|| Arc::new(Kept::new(PAUSE)));

/// Ask the sound server for the devices; `answered` runs on another thread
/// once it has answered.
pub fn ask(answered: impl FnOnce() + Send + 'static) {
    DEVICES.ask(query, Some(Box::new(answered)));
}

/// Ask for them for whoever needs them next (OST's start, a changed setting).
pub fn refresh() {
    DEVICES.ask(query, None);
}

fn query() -> Option<DevicePicture> {
    use teams_cli::calling::{audio, spatial};
    let devices = audio::query_device_picture()?;
    // Whether a meeting joined from now on asks for each speaker's own audio
    // (x-much2) goes by the speaker as it is now.
    spatial::set_capable(devices.plays_spatial(audio::preferred_devices().1.as_deref()));
    Some(devices)
}

/// Teams' isSpatialCapable for the speaker calls use, as last known; not
/// before the first answer. An old list is asked for again.
pub fn spatial_capable() -> bool {
    if DEVICES.is_due(FRESH) {
        refresh();
    }
    let chosen = teams_cli::calling::audio::preferred_devices().1;
    DEVICES
        .last()
        .is_some_and(|d| d.plays_spatial(chosen.as_deref()))
}

/// The devices as last known, with the microphones the organization's policy
/// allows now, for a caller that needs them in Rust; `None` before the first
/// answer, which isn't "none".
pub fn known() -> Option<DevicePicture> {
    let policy = teams_cli::policy::current();
    let mut devices = DEVICES.last()?;
    devices.inputs.retain(|(_, n)| policy.microphone_allowed(n));
    Some(devices)
}

/// The devices as last known, as the views read them, with the
/// microphones the organization's policy allows now.
pub fn current_json() -> String {
    // A microphone named in OST_MIC_DEVICE (a PipeWire source the capture
    // opens itself) counts as one even when the device list doesn't show it.
    let mic_named = std::env::var_os("OST_MIC_DEVICE").is_some_and(|v| !v.is_empty());
    let policy = teams_cli::policy::current();
    devices_json(
        DEVICES.last().as_ref(),
        |mic| policy.microphone_allowed(mic),
        mic_named,
    )
}

/// `CallBackend::audio_devices`' JSON of a list, or of none known yet.
fn devices_json(
    devices: Option<&DevicePicture>,
    allowed: impl Fn(&str) -> bool,
    mic_named: bool,
) -> String {
    let known = devices.is_some();
    let nothing = DevicePicture::default();
    let d = devices.unwrap_or(&nothing);
    let mics: Vec<_> = d.inputs.iter().filter(|(_, n)| allowed(n)).collect();
    let names: Vec<_> = mics.iter().map(|(_, n)| n).collect();
    // The microphones with their unique ids (names can repeat): the clip
    // recorder's Mic menu.
    let input_ids: Vec<_> = mics
        .iter()
        .map(|(id, name)| json!({ "id": id, "name": name }))
        .collect();
    // Teams' audio devices (the Calls app's menu): cards whose microphone
    // and speaker are both listed.
    let groups: Vec<_> = d.groups.iter().filter(|g| allowed(&g.mic)).collect();
    json!({
        "known": known,
        "inputs": names,
        "outputs": d.outputs,
        "defaultInput": d.default_input.as_deref().filter(|n| allowed(n)),
        "defaultOutput": d.default_output,
        "groups": groups,
        "inputDevices": input_ids,
        "micNamed": mic_named,
    })
    .to_string()
}

#[cfg(test)]
#[path = "device_lists_tests.rs"]
mod tests;
