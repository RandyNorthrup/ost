// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the benchmark examples (examples/camera_bench.rs,
//! examples/receive_bench.rs) work out, apart from what they time, so it
//! can be tested (TASK-1183): reading the bitrate, and telling which
//! access unit a published picture came from.

use std::collections::VecDeque;
use std::time::Duration;

/// camera_bench's options that take a value.
const WITH_VALUE: [&str; 5] = ["--dump", "--live", "--secs", "--load", "--kbps"];

/// camera_bench's bitrate in kbit/s, from its arguments (the clip first):
/// `--kbps N`, or the one argument that is neither the clip, an MJPEG
/// stream, an option nor an option's value, wherever it stands; `default`
/// without either. One that isn't a whole number above 0, or two of them,
/// is an error (issue #738: `camera_bench clip.y4m 600` was read as 1500).
pub fn bitrate_kbps(args: &[String], default: u32) -> Result<u32, String> {
    let mut kbps = None;
    let mut rest = args.iter().skip(1);
    while let Some(a) = rest.next() {
        let given = match a.as_str() {
            "--kbps" => rest.next().ok_or("--kbps needs a bitrate in kbit/s")?,
            o if WITH_VALUE.contains(&o) => {
                rest.next();
                continue;
            }
            o if o.starts_with("--") || o.ends_with(".mjpeg") => continue,
            _ => a,
        };
        if kbps.is_some() {
            return Err(format!("a second bitrate: {given}"));
        }
        kbps = Some(
            given
                .parse::<u32>()
                .ok()
                .filter(|&k| k > 0)
                .ok_or_else(|| format!("not a bitrate in kbit/s: {given}"))?,
        );
    }
    Ok(kbps.unwrap_or(default))
}

/// A picture number's blocks: a marker that is light, 16 bits (the
/// highest first, light for 1), a marker that is dark.
const STAMP_BLOCKS: usize = 18;
/// Each block's side in pixels: large enough to come through H.264 at a
/// low bitrate.
const STAMP_SIDE: usize = 16;
const LIGHT: u8 = 235;
const DARK: u8 = 16;

/// The smallest picture that carries a number: width, height.
pub const STAMP_MIN: (usize, usize) = (STAMP_BLOCKS * STAMP_SIDE, STAMP_SIDE);

/// Whether a picture of this size carries a number (Codex on #1018: a
/// smaller clip got none, and its benchmark matched nothing).
pub fn stamp_fits(width: usize, height: usize) -> bool {
    width >= STAMP_MIN.0 && height >= STAMP_MIN.1
}

/// Writes `n` into a picture's luma (`y`, rows `stride` bytes apart) as a
/// row of blocks along its top left, so the picture's number comes through
/// the encoder and decoder (issue #739). A picture narrower than the
/// blocks (288 pixels) or lower than one (16) is left as it is.
pub fn stamp_picture_number(y: &mut [u8], stride: usize, width: usize, height: usize, n: u16) {
    if !stamp_fits(width, height) {
        return;
    }
    for b in 0..STAMP_BLOCKS {
        let light = match b {
            0 => true,
            17 => false,
            _ => n >> (16 - b) & 1 == 1,
        };
        for row in 0..STAMP_SIDE {
            let at = row * stride + b * STAMP_SIDE;
            y[at..at + STAMP_SIDE].fill(if light { LIGHT } else { DARK });
        }
    }
}

/// The number [`stamp_picture_number`] wrote, read from each block's
/// middle; None when the markers aren't there (a picture without one, or
/// one the decoder only guessed at).
pub fn read_picture_number(y: &[u8], stride: usize, width: usize, height: usize) -> Option<u16> {
    if !stamp_fits(width, height) {
        return None;
    }
    let quarter = STAMP_SIDE / 4;
    let light = |b: usize| {
        let mut sum = 0u32;
        for row in quarter..STAMP_SIDE - quarter {
            let at = row * stride + b * STAMP_SIDE + quarter;
            sum += y[at..at + STAMP_SIDE / 2]
                .iter()
                .map(|&v| u32::from(v))
                .sum::<u32>();
        }
        let mean = sum / (STAMP_SIDE / 2 * (STAMP_SIDE - 2 * quarter)) as u32;
        mean > u32::from(LIGHT / 2 + DARK / 2)
    };
    if !light(0) || light(17) {
        return None;
    }
    Some((1..17).fold(0u16, |n, b| n << 1 | u16::from(light(b))))
}

/// The pictures a benchmark's loop has at least, unless the run is
/// shorter: 10 s at 30 fps, so a picture's number comes again no sooner
/// (Codex on #1018: with a short clip one lap's access unit was matched to
/// another's picture).
pub const LOOP_MIN: usize = 300;

/// How many times a clip of `clip` pictures is repeated in a benchmark's
/// loop: enough for [`LOOP_MIN`] pictures, or for the run's `run`
/// pictures if fewer; each picture numbered, at most 65536.
pub fn loop_copies(clip: usize, run: usize) -> Result<usize, String> {
    if clip == 0 {
        return Err("the clip has no pictures".into());
    }
    let copies = LOOP_MIN.min(run).div_ceil(clip).max(1);
    if clip * copies > usize::from(u16::MAX) + 1 {
        return Err(format!(
            "a loop of {} pictures; their numbers go to 65536",
            clip * copies
        ));
    }
    Ok(copies)
}

/// What a benchmark says when access units were retired a whole loop
/// (`loop_pictures`) old with no unread picture to explain them
/// ([`Pending::unseen_for_a_loop`]); nothing when there were none.
pub fn unseen_line(unseen: u64, loop_pictures: u64) -> Option<String> {
    (unseen > 0).then(|| {
        format!(
            "{unseen} pictures weren't seen within a whole loop ({loop_pictures} pictures): \
             one shown that late is matched to a later push, so the latencies may be too low"
        )
    })
}

/// The median, 95th percentile and worst of `v` (sorted here); None when
/// nothing was measured, so a benchmark says so rather than printing 0 ms
/// as if it were fast (Codex on #1018).
pub fn spread(v: &mut [f64]) -> Option<(f64, f64, f64)> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    Some((at(0.5), at(0.95), v[v.len() - 1]))
}

/// receive_bench's latency figures from its samples in microseconds: the
/// median, 95th percentile and worst in ms, and how many were later than
/// a frame `interval`; or that none was measured.
pub fn latency_text(samples_us: &[u32], interval: Duration) -> String {
    let mut ms: Vec<f64> = samples_us.iter().map(|&u| f64::from(u) / 1000.0).collect();
    let Some((median, p95, worst)) = spread(&mut ms) else {
        return "no latency measured".into();
    };
    let late = samples_us
        .iter()
        .filter(|&&u| u128::from(u) > interval.as_micros())
        .count();
    format!(
        "latency ms median {median:.2} p95 {p95:.2} worst {worst:.2} | later than {} ms {late}",
        interval.as_millis()
    )
}

/// The access units pushed and not yet seen published, in push order,
/// each with its number and what the benchmark keeps of it (its push
/// time): a published picture is matched to its own access unit by
/// number, not taken as the oldest's (issue #739: one dropped picture
/// shifted every later latency by a frame).
///
/// A number is only a picture's place in its loop, so an access unit
/// waiting a whole loop can't be told from the next lap's: it is retired
/// as not published when the next lap's is pushed (Codex on #1018), and at
/// most one access unit per number is ever waiting.
#[derive(Debug)]
pub struct Pending<T> {
    waiting: VecDeque<(u64, T)>,
    never: u64,
    unread: u64,
    /// Pictures published unread since the last one matched (pictures come
    /// in order: theirs are the access units waiting before the next).
    unread_open: u64,
    /// Access units retired a whole loop old that no unread picture
    /// explains.
    unseen_for_a_loop: u64,
    /// Pictures published whose number no access unit waiting had.
    unmatched: u64,
}

impl<T> Default for Pending<T> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            never: 0,
            unread: 0,
            unread_open: 0,
            unseen_for_a_loop: 0,
            unmatched: 0,
        }
    }
}

impl<T> Pending<T> {
    /// Access unit `n` was pushed, its pictures numbered modulo `period`
    /// (0: not numbered, nothing retired): those waiting since `n - period`
    /// or before are retired first, as not published.
    pub fn pushed(&mut self, n: u64, period: u64, kept: T) {
        while period > 0
            && self
                .waiting
                .front()
                .is_some_and(|&(m, _)| m.saturating_add(period) <= n)
        {
            self.waiting.pop_front();
            self.never += 1;
            if self.unread_open > 0 {
                self.unread_open -= 1;
            } else {
                self.unseen_for_a_loop += 1;
            }
        }
        self.waiting.push_back((n, kept));
    }

    /// The access units retired a whole loop old that no unread picture
    /// explains: a picture shown that late would be matched to the next
    /// lap's access unit and look fast, so a benchmark says the latencies
    /// may be too low.
    pub fn unseen_for_a_loop(&self) -> u64 {
        self.unseen_for_a_loop
    }

    /// A picture was published that reads `seen`, a number taken modulo
    /// `period` (as a loop of `period` pictures carries it): what was kept
    /// of the oldest access unit waiting with that number. Those pushed
    /// before it were never published, and are counted so. None (and
    /// nothing retired) for a number that no access unit waiting has.
    pub fn published(&mut self, seen: u64, period: u64) -> Option<T> {
        let Some(i) = self
            .waiting
            .iter()
            .position(|(n, _)| period > 0 && n % period == seen)
        else {
            self.unmatched += 1;
            return None;
        };
        self.never += i as u64;
        self.waiting.drain(..i);
        self.unread_open = 0;
        self.waiting.pop_front().map(|(_, kept)| kept)
    }

    /// A picture was published that carries no number: the oldest
    /// waiting's (right only while no picture is dropped; a benchmark says
    /// so when one was).
    pub fn published_oldest(&mut self) -> Option<T> {
        self.waiting.pop_front().map(|(_, kept)| kept)
    }

    /// A picture was published whose number couldn't be read: its access
    /// unit stays waiting (which one it was isn't known) and is passed over
    /// later, but it was published (Codex on #1018), so it isn't counted
    /// in [`Pending::never_published`].
    pub fn published_unread(&mut self) {
        self.unread += 1;
        self.unread_open += 1;
    }

    /// The pictures published whose number no access unit waiting had
    /// (shown a whole loop late, or misread): no latency of theirs is
    /// known, so a benchmark says how many there were.
    pub fn unmatched(&self) -> u64 {
        self.unmatched
    }

    /// The pictures published whose number couldn't be read.
    pub fn unread(&self) -> u64 {
        self.unread
    }

    /// The access units never published: those passed over, and those
    /// still waiting (at the end, after the last picture had its time),
    /// less the pictures published unread.
    pub fn never_published(&self) -> u64 {
        (self.never + self.waiting.len() as u64).saturating_sub(self.unread)
    }
}

#[cfg(test)]
#[path = "bench_tests.rs"]
mod tests;
