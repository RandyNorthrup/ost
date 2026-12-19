// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! When your camera's preview asks for a redraw (TASK-0867). Each new video
//! frame redraws the whole window it's in, so in a call your preview (30
//! fps) and the other person's video (30 fps), never in step, drew up to 60
//! window renders a second, each of every item in it. A preview frame now
//! waits for the other video's next frame, to be drawn in the same render,
//! when that frame is due within one display refresh (16 ms): never longer,
//! so the preview is at most a refresh late. Only while the other video
//! comes at least as often as the preview (at a lower frame rate the
//! preview keeps its own), and not once it's overdue (stalled, frozen or
//! ended: the preview draws at once). The other video is never held.

/// Whether the preview is paced: on unless `OST_VIDEO_PACE=0` (or `off`),
/// which draws every frame as it comes, as before (for measuring the
/// difference).
pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !matches!(std::env::var("OST_VIDEO_PACE").as_deref(), Ok("0" | "off")))
}

/// What to do with a preview frame.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// Draw it now.
    Draw,
    /// Leave it for the other video's next frame; draw it at `flush_at`
    /// (ms) if none has come by then (`timer`: no hold was pending, so a
    /// timer is to be set).
    Hold { flush_at: u64, timer: bool },
}

/// The longest a preview frame waits for the other video, ms: one display
/// refresh at 60 Hz.
pub(crate) const MAX_HOLD_MS: u64 = 16;

#[derive(Debug, Default)]
pub(crate) struct Pacer {
    last_other: Option<u64>,
    /// The other video's frame interval, ms (smoothed; 0 until known).
    other_ms: f64,
    last_self: Option<u64>,
    self_ms: f64,
    pending: bool,
}

/// The interval since `last`, smoothed into `avg` (frames more than 250
/// ms apart are a pause, not an interval).
fn interval(avg: &mut f64, last: &mut Option<u64>, now: u64) {
    if let Some(l) = *last {
        let d = now.saturating_sub(l) as f64;
        if d > 0.0 && d <= 250.0 {
            *avg = if *avg == 0.0 { d } else { *avg * 0.8 + d * 0.2 };
        }
    }
    *last = Some(now);
}

impl Pacer {
    /// A frame of the preview at `now` (ms).
    pub(crate) fn self_frame(&mut self, now: u64) -> Act {
        interval(&mut self.self_ms, &mut self.last_self, now);
        let as_often =
            self.other_ms > 0.0 && self.self_ms > 0.0 && self.other_ms <= self.self_ms * 1.25;
        // When the other video's next frame is due, and how long that is
        // from now (negative: overdue).
        let wait = match self.last_other {
            Some(l) if as_often => l as f64 + self.other_ms - now as f64,
            _ => -1.0,
        };
        if !(0.0..=MAX_HOLD_MS as f64).contains(&wait) {
            self.pending = false;
            return Act::Draw;
        }
        let timer = !self.pending;
        self.pending = true;
        // (A little past when it's due, within the refresh.)
        let hold = (wait.ceil() as u64 + 2).min(MAX_HOLD_MS);
        Act::Hold {
            flush_at: now + hold,
            timer,
        }
    }

    /// A frame of another video at `now` (ms): whether a held preview frame
    /// goes with it.
    pub(crate) fn other_frame(&mut self, now: u64) -> bool {
        interval(&mut self.other_ms, &mut self.last_other, now);
        std::mem::take(&mut self.pending)
    }

    /// A hold's time is up: whether the preview frame is still waiting (to
    /// be drawn now).
    pub(crate) fn timeout(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// Feeds the other video's frames at `other` (ms) and the preview's at
    /// `own`, in time order, playing each hold's timer; returns how many
    /// preview frames were drawn with the other video's, how many alone,
    /// and the longest any waited.
    fn run(other: &[u64], own: &[u64]) -> (usize, usize, u64) {
        let mut p = Pacer::default();
        let mut events: Vec<(u64, bool)> = other
            .iter()
            .map(|&t| (t, false))
            .chain(own.iter().map(|&t| (t, true)))
            .collect();
        events.sort();
        let (mut with, mut alone, mut longest) = (0, 0, 0);
        let mut held: Option<(u64, u64)> = None; // (since, flush_at)
        for (t, is_self) in events {
            if let Some((since, at)) = held
                && at <= t
            {
                assert!(p.timeout());
                alone += 1;
                longest = longest.max(at - since);
                held = None;
            }
            if is_self {
                match p.self_frame(t) {
                    Act::Draw => {
                        if let Some((since, _)) = held.take() {
                            // (a newer preview frame replaces a held one)
                            longest = longest.max(t - since);
                        }
                        alone += 1;
                    }
                    Act::Hold { flush_at, timer } => {
                        assert!(flush_at - t <= MAX_HOLD_MS, "held {} ms", flush_at - t);
                        if timer {
                            held = Some((t, flush_at));
                        }
                    }
                }
            } else if p.other_frame(t) {
                let (since, _) = held.take().expect("a held frame");
                longest = longest.max(t - since);
                with += 1;
            }
        }
        (with, alone, longest)
    }
    fn every(ms: f64, from: f64, until: f64) -> Vec<u64> {
        let mut v = Vec::new();
        let mut t = from;
        while t < until {
            v.push(t.round() as u64);
            t += ms;
        }
        v
    }

    /// Two 30 fps streams, the preview's frames 8 ms before the other
    /// video's: each goes with the other video's next frame, 8 ms later.
    #[test]
    fn a_preview_frame_due_with_the_other_videos_goes_with_it() {
        let (with, alone, longest) = run(
            &every(100.0 / 3.0, 0.0, 2000.0),
            &every(100.0 / 3.0, 25.0, 2000.0),
        );
        assert!(with >= 55, "with {with}, alone {alone}");
        assert!(longest <= MAX_HOLD_MS, "{longest}");
    }

    /// Due further off than a refresh (the preview's frames 12 ms after
    /// the other video's, so 21 ms before the next): drawn at once.
    #[test]
    fn never_held_longer_than_a_refresh() {
        let (with, alone, longest) = run(
            &every(100.0 / 3.0, 0.0, 2000.0),
            &every(100.0 / 3.0, 12.0, 2000.0),
        );
        assert_eq!(with, 0, "alone {alone}");
        assert_eq!(longest, 0);
    }

    /// The other video at 7.5 fps: the preview keeps its own 30 fps.
    #[test]
    fn a_slower_other_video_never_holds_the_preview() {
        let (with, alone, longest) = run(
            &every(1000.0 / 7.5, 0.0, 3000.0),
            &every(100.0 / 3.0, 5.0, 3000.0),
        );
        assert_eq!(with, 0);
        assert_eq!(alone, every(100.0 / 3.0, 5.0, 3000.0).len());
        assert_eq!(longest, 0);
    }

    /// The other video stalls for half a second, then stops for good: no
    /// preview frame waits past a refresh, and once the other video is
    /// overdue the preview draws at once.
    #[test]
    fn a_stalled_or_stopped_other_video_never_holds_the_preview() {
        let mut other = every(100.0 / 3.0, 0.0, 1000.0);
        other.extend(every(100.0 / 3.0, 1500.0, 2000.0));
        let own = every(100.0 / 3.0, 25.0, 4000.0);
        let (_, _, longest) = run(&other, &own);
        assert!(longest <= MAX_HOLD_MS, "{longest}");
        // From the last frame on: every preview frame drawn at once.
        let mut p = Pacer::default();
        for &t in &other {
            p.other_frame(t);
            p.self_frame(t + 25);
        }
        let last = *other.last().unwrap();
        for t in every(100.0 / 3.0, (last + 60) as f64, 4000.0) {
            assert_eq!(p.self_frame(t), Act::Draw, "at {t}");
        }
    }

    /// A held frame's timer draws it, once; one timer serves the frames
    /// held meanwhile.
    #[test]
    fn a_held_frame_is_drawn_when_its_time_is_up() {
        let mut p = Pacer::default();
        for i in 0..6u64 {
            p.other_frame(i * 33);
            p.self_frame(i * 33 + 25);
        }
        // (The last of those went with the other video's frame at 198.)
        assert!(p.other_frame(198));
        assert!(matches!(p.self_frame(223), Act::Hold { timer: true, .. }));
        assert!(matches!(p.self_frame(227), Act::Hold { timer: false, .. }));
        assert!(p.timeout());
        assert!(!p.timeout(), "drawn once");
        assert!(!p.other_frame(231), "nothing left to go with it");
    }
}
