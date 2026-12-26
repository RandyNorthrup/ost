// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the camera_replay benchmark (examples/camera_replay.rs) gathers
//! from each frame, apart from the timing itself, so it can be tested
//! (TASK-1183).

use crate::Stats;
use std::time::Duration;

/// The steps of a frame [`Stats`] times, in [`Figures::steps`]' order.
pub const STEPS: [&str; 4] = ["denoise", "input", "wait", "effects"];

/// A replay's figures, in milliseconds.
#[derive(Debug, Default)]
pub struct Figures {
    /// What each frame took.
    pub per_frame: Vec<f64>,
    /// The frames that took longer than a frame's time.
    pub over: usize,
    /// How old the mask a frame used was (frames that used one).
    pub mask_age: Vec<f64>,
    /// The model's time for every mask it made (issue #737: not only the
    /// newest one a frame took).
    pub model: Vec<f64>,
    /// Each frame's [`STEPS`], for every frame (issue #755: a frame
    /// without a mask, as with `--bg none --denoise`, has them too).
    pub steps: [Vec<f64>; 4],
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

impl Figures {
    /// A frame that took `took` of a frame's time `period`, with the
    /// processor's [`Stats`] after it.
    pub fn frame(&mut self, took: Duration, period: Duration, s: &Stats) {
        if took > period {
            self.over += 1;
        }
        self.per_frame.push(ms(took));
        if let Some(age) = s.mask_age {
            self.mask_age.push(ms(age));
        }
        for (v, d) in self
            .steps
            .iter_mut()
            .zip([s.denoise, s.input, s.wait, s.effects])
        {
            v.push(ms(d));
        }
    }

    /// The model's times for the masks made since the last call
    /// ([`crate::Processor::take_inference_times`]).
    pub fn inferences(&mut self, times: impl IntoIterator<Item = Duration>) {
        self.model.extend(times.into_iter().map(ms));
    }
}

/// How many frames behind the masks were (the median mask age over a
/// frame's time); None when no frame used a mask, so the replay says so
/// rather than "0 frames behind" (Codex on #1018).
pub fn frames_behind(mask_age_ms: &[f64], frame_ms: f64) -> Option<f64> {
    if mask_age_ms.is_empty() || frame_ms <= 0.0 {
        return None;
    }
    let mut v = mask_age_ms.to_vec();
    v.sort_by(f64::total_cmp);
    Some(v[v.len() / 2] / frame_ms)
}

/// The model's times still to come after a replay's last frame (with
/// `--fast`, or a model still loading, masks finish after it; Codex on
/// #1018): `take` polled until `starting` has said no and nothing has come
/// for `quiet`, at most `max`. While the model is starting the quiet time
/// doesn't run, so a slow load's first mask isn't missed.
pub fn last_times(
    mut starting: impl FnMut() -> bool,
    mut take: impl FnMut() -> Vec<Duration>,
    quiet: Duration,
    max: Duration,
) -> Vec<Duration> {
    let until = std::time::Instant::now() + max;
    let poll = (quiet / 4).min(Duration::from_millis(10));
    let mut got = Vec::new();
    let mut last = std::time::Instant::now();
    loop {
        // (Asked first: times that came as it stopped starting are taken.)
        let busy = starting();
        let more = take();
        if busy || !more.is_empty() {
            last = std::time::Instant::now();
        }
        got.extend(more);
        if last.elapsed() >= quiet || std::time::Instant::now() >= until {
            return got;
        }
        std::thread::sleep(poll);
    }
}

#[cfg(test)]
#[path = "replay_tests.rs"]
mod tests;
