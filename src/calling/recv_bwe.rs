// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Receive-side bandwidth estimation, as WebRTC's remote estimator does
//! it (and as Teams' 1:1 calls expect it): the delay gradient between
//! packet groups, from the sender's absolute send time (abs-send-time)
//! against our arrival times, through a trendline filter against an
//! adaptive threshold; overuse cuts the rate to 85 % of what arrives,
//! normal grows it (never far ahead of what arrives), underuse holds. The
//! estimate goes back to the sender as REMB (see `remb`), which sizes the
//! camera it sends us by it.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Where the estimate starts (bit/s), and its bounds.
const START_BPS: f64 = 300_000.0;
const MIN_BPS: f64 = 30_000.0;
const MAX_BPS: f64 = 4_000_000.0;
/// Packets sent within this of the group's first are one group.
const BURST_US: i64 = 5_000;
/// The trendline filter's window and gain, smoothing.
const WINDOW: usize = 20;
const TREND_GAIN: f64 = 4.0;
const SMOOTHING: f64 = 0.9;
/// What arrived is measured over this long.
const RATE_WINDOW_US: i64 = 1_000_000;
/// The least data (span of arrivals) the incoming rate needs.
const RATE_MIN_SPAN_US: i64 = 300_000;
/// Growth a second while nothing has overused yet (ramping up from the
/// start), and after.
const GROWTH_START: f64 = 1.5;
const GROWTH: f64 = 1.08;
/// A REMB goes this often, at once when the estimate fell under
/// DROP_RATIO of the last one (but not more often than DROP_GAP).
pub const REMB_EVERY: Duration = Duration::from_secs(1);
const DROP_RATIO: f64 = 0.8;
const DROP_GAP: Duration = Duration::from_millis(100);
/// No packet for this long: nothing is being received, no REMB.
const IDLE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Usage {
    Normal,
    Over,
    Under,
}

/// A group of packets sent in a burst: first and last send time, and last
/// arrival, µs.
#[derive(Clone, Copy)]
struct Group {
    first_send: i64,
    last_send: i64,
    last_arrival: i64,
}

pub struct RecvBwe {
    epoch: Option<Instant>,
    last_abs: Option<u32>,
    /// The unwrapped send time of the last packet, µs.
    send_us: i64,
    group: Option<Group>,
    prev: Option<Group>,
    // Trendline.
    accumulated: f64,
    smoothed: f64,
    first_arrival: Option<i64>,
    window: VecDeque<(f64, f64)>,
    threshold: f64,
    last_threshold_update: Option<i64>,
    overuse_since: Option<i64>,
    prev_trend: f64,
    usage: Usage,
    // What arrived: (arrival µs, bytes).
    arrived: VecDeque<(i64, usize)>,
    // The rate.
    rate: Option<f64>,
    ever_over: bool,
    last_update: Option<i64>,
    received: u64,
    // REMB timing.
    last_packet: Option<Instant>,
    last_sent: Option<(Instant, f64)>,
}

impl Default for RecvBwe {
    fn default() -> Self {
        Self::new()
    }
}

impl RecvBwe {
    pub fn new() -> Self {
        Self {
            epoch: None,
            last_abs: None,
            send_us: 0,
            group: None,
            prev: None,
            accumulated: 0.0,
            smoothed: 0.0,
            first_arrival: None,
            window: VecDeque::new(),
            threshold: 12.5,
            last_threshold_update: None,
            overuse_since: None,
            prev_trend: 0.0,
            usage: Usage::Normal,
            arrived: VecDeque::new(),
            rate: None,
            ever_over: false,
            last_update: None,
            received: 0,
            last_packet: None,
            last_sent: None,
        }
    }

    /// The estimate now (bit/s), once there is one.
    pub fn estimate_bps(&self) -> Option<f64> {
        self.rate
    }

    /// A packet of `size` bytes with abs-send-time `abs` arrived at `at`.
    pub fn on_packet(&mut self, abs: u32, size: usize, at: Instant) {
        let epoch = *self.epoch.get_or_insert(at);
        let arrival = at.saturating_duration_since(epoch).as_micros() as i64;
        // After a silence (a hold, a pause) the sender's clock has moved on
        // by an unknown amount, the 64 s wrap included: start measuring
        // afresh, as WebRTC does after its stream timeout.
        if self
            .last_packet
            .is_some_and(|t| at.saturating_duration_since(t) > IDLE)
        {
            self.restart();
        }
        self.last_packet = Some(at);
        self.received += 1;
        // The sender's clock, unwrapped (it wraps every 64 s).
        let send = match self.last_abs {
            None => 0,
            Some(last) => {
                let d = super::abs_send_time::delta_seconds(last, abs);
                // A packet from long ago or far ahead is no ordering of
                // ours: measure afresh from it.
                if d.abs() > 30.0 {
                    self.restart();
                    0
                } else {
                    self.send_us + (d * 1e6) as i64
                }
            }
        };
        if send < self.send_us && self.last_abs.is_some() {
            // Reordered: counts as received, says nothing of the delay.
            self.count(arrival, size);
            return;
        }
        self.last_abs = Some(abs);
        self.send_us = send;
        self.count(arrival, size);
        match self.group {
            Some(g) if send - g.first_send <= BURST_US => {
                self.group = Some(Group {
                    last_send: send,
                    last_arrival: arrival.max(g.last_arrival),
                    ..g
                });
            }
            _ => {
                if let Some(done) = self.group.take() {
                    if let Some(prev) = self.prev {
                        let send_delta = (done.last_send - prev.last_send) as f64 / 1000.0;
                        let arrival_delta = (done.last_arrival - prev.last_arrival) as f64 / 1000.0;
                        if arrival_delta >= 0.0 {
                            self.trend(arrival_delta - send_delta, done.last_arrival);
                        }
                    }
                    self.prev = Some(done);
                    self.rate_control(arrival);
                }
                self.group = Some(Group {
                    first_send: send,
                    last_send: send,
                    last_arrival: arrival,
                });
            }
        }
    }

    /// Forget what was measured of the sender's clock and the queue (not
    /// the rate or the threshold).
    fn restart(&mut self) {
        self.last_abs = None;
        self.send_us = 0;
        self.group = None;
        self.prev = None;
        self.accumulated = 0.0;
        self.smoothed = 0.0;
        self.first_arrival = None;
        self.window.clear();
        self.last_threshold_update = None;
        self.overuse_since = None;
        self.prev_trend = 0.0;
        self.usage = Usage::Normal;
        self.arrived.clear();
        self.last_update = None;
    }

    /// How many packets have been counted.
    pub fn received(&self) -> u64 {
        self.received
    }

    fn count(&mut self, arrival: i64, size: usize) {
        self.arrived.push_back((arrival, size));
        while self
            .arrived
            .front()
            .is_some_and(|f| arrival - f.0 > RATE_WINDOW_US)
        {
            self.arrived.pop_front();
        }
    }

    /// What arrived over the last second (bit/s; 0 without enough data).
    fn incoming_bps(&self) -> f64 {
        let (Some(first), Some(last)) = (self.arrived.front(), self.arrived.back()) else {
            return 0.0;
        };
        let span = last.0 - first.0;
        if span < RATE_MIN_SPAN_US {
            return 0.0;
        }
        let bytes: usize = self.arrived.iter().map(|a| a.1).sum();
        bytes as f64 * 8.0 / (span as f64 / 1e6)
    }

    fn trend(&mut self, delta_ms: f64, arrival: i64) {
        let first = *self.first_arrival.get_or_insert(arrival);
        self.accumulated += delta_ms;
        self.smoothed = SMOOTHING * self.smoothed + (1.0 - SMOOTHING) * self.accumulated;
        self.window
            .push_back(((arrival - first) as f64 / 1000.0, self.smoothed));
        if self.window.len() > WINDOW {
            self.window.pop_front();
        }
        if self.window.len() < WINDOW {
            return;
        }
        let n = self.window.len() as f64;
        let (mx, my) = self
            .window
            .iter()
            .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
        let (mx, my) = (mx / n, my / n);
        let (num, den) = self.window.iter().fold((0.0, 0.0), |(a, b), (x, y)| {
            (a + (x - mx) * (y - my), b + (x - mx) * (x - mx))
        });
        let slope = if den > 0.0 { num / den } else { 0.0 };
        let modified = slope * n.min(60.0) * TREND_GAIN;
        // Adaptive threshold (GCC: k_up 0.0087, k_down 0.039, in ms).
        let now_ms = arrival / 1000;
        let dt = self
            .last_threshold_update
            .map_or(0, |t| (now_ms - t).min(100)) as f64;
        self.last_threshold_update = Some(now_ms);
        if modified.abs() < self.threshold + 15.0 {
            let k = if modified.abs() < self.threshold {
                0.039
            } else {
                0.0087
            };
            self.threshold =
                (self.threshold + k * (modified.abs() - self.threshold) * dt).clamp(6.0, 600.0);
        }
        let prev_trend = std::mem::replace(&mut self.prev_trend, modified);
        self.usage = if modified > self.threshold {
            let since = *self.overuse_since.get_or_insert(now_ms);
            // Over only after 10 ms of it, while still rising.
            if now_ms - since >= 10 && modified >= prev_trend {
                Usage::Over
            } else {
                self.usage
            }
        } else if modified < -self.threshold {
            self.overuse_since = None;
            Usage::Under
        } else {
            self.overuse_since = None;
            Usage::Normal
        };
    }

    fn rate_control(&mut self, arrival: i64) {
        let dt = self
            .last_update
            .map_or(0.0, |t| ((arrival - t) as f64 / 1e6).clamp(0.0, 1.0));
        self.last_update = Some(arrival);
        let incoming = self.incoming_bps();
        let Some(rate) = self.rate else {
            // The first estimate once there is something to measure: a
            // step above what comes in, so the sender has room to grow.
            if incoming > 0.0 {
                self.rate = Some((incoming * 1.5).clamp(START_BPS, MAX_BPS));
            }
            return;
        };
        match self.usage {
            Usage::Over => {
                let base = if incoming > 0.0 { incoming } else { rate };
                self.rate = Some((0.85 * base).clamp(MIN_BPS, MAX_BPS));
                self.ever_over = true;
                // One cut per overuse episode.
                self.usage = Usage::Normal;
                self.overuse_since = None;
            }
            Usage::Normal => {
                let growth = if self.ever_over { GROWTH } else { GROWTH_START };
                // Don't run far ahead of what actually arrives.
                let cap = if incoming > 0.0 {
                    1.5 * incoming + 10_000.0
                } else {
                    MAX_BPS
                };
                self.rate = Some(
                    (rate * growth.powf(dt))
                        .min(cap.max(rate))
                        .clamp(MIN_BPS, MAX_BPS),
                );
            }
            Usage::Under => {}
        }
    }

    /// The bitrate to report in a REMB now, if one is due: every second
    /// while packets arrive, at once when the estimate dropped well under
    /// the last one reported.
    pub fn take_remb(&mut self, now: Instant) -> Option<u64> {
        let rate = self.rate?;
        if self
            .last_packet
            .is_none_or(|t| now.saturating_duration_since(t) > IDLE)
        {
            return None;
        }
        let due = match self.last_sent {
            None => true,
            Some((at, last)) => {
                let since = now.saturating_duration_since(at);
                since >= REMB_EVERY || (rate < DROP_RATIO * last && since >= DROP_GAP)
            }
        };
        if !due {
            return None;
        }
        self.last_sent = Some((now, rate));
        Some(rate as u64)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use crate::calling::abs_send_time::timestamp;

    /// Feed packets of `size` bytes every `gap_ms` from `from_ms` to
    /// `to_ms`; each arrives `delay(t)` ms after it was sent.
    fn feed(
        b: &mut RecvBwe,
        t0: Instant,
        from_ms: u64,
        to_ms: u64,
        gap_ms: u64,
        size: usize,
        delay: impl Fn(u64) -> f64,
    ) {
        let mut t = from_ms;
        while t < to_ms {
            let sent = Duration::from_millis(t);
            let arrive = t0 + Duration::from_micros((t as f64 * 1000.0 + delay(t) * 1000.0) as u64);
            b.on_packet(timestamp(sent), size, arrive);
            t += gap_ms;
        }
    }

    #[test]
    fn a_steady_stream_starts_above_what_arrives_and_never_cuts() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        // 1000 bytes every 10 ms: 800 kbit/s.
        feed(&mut b, t0, 0, 5000, 10, 1000, |_| 20.0);
        let r = b.estimate_bps().expect("an estimate");
        assert!(r > 800_000.0, "{r}");
        // Never more than 1.5 x what arrives (+ 10 kbit/s).
        assert!(r <= 1.5 * 800_000.0 * 1.05 + 10_000.0, "{r}");
    }

    #[test]
    fn no_estimate_before_there_is_data_to_measure() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 100, 10, 1000, |_| 0.0);
        assert_eq!(b.estimate_bps(), None);
        assert_eq!(b.take_remb(t0 + Duration::from_millis(100)), None);
    }

    #[test]
    fn a_growing_queue_cuts_the_rate_to_85_percent_of_what_arrives() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 3000, 10, 1000, |_| 20.0);
        let before = b.estimate_bps().unwrap();
        // The link slows: each packet waits 3 ms more than the last.
        feed(&mut b, t0, 3000, 4000, 10, 1000, |t| {
            20.0 + (t - 3000) as f64 / 10.0 * 3.0
        });
        let after = b.estimate_bps().unwrap();
        assert!(after < before, "{after} !< {before}");
        assert!(b.ever_over);
        // 85 % of what arrived (a little under 800 kbit/s at most).
        assert!(after <= 0.85 * 800_000.0 * 1.02, "{after}");
    }

    /// TASK-0858 #2, ramp-up: the sender starts small and sends more, with
    /// no queue: the estimate climbs with it, by GROWTH_START a second, up
    /// to 1.5 x what arrives now.
    #[test]
    fn the_estimate_ramps_up_when_more_arrives() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        // 250 bytes every 10 ms: 200 kbit/s, which holds the estimate at
        // 1.5 x that (+ 10 kbit/s).
        feed(&mut b, t0, 0, 5000, 10, 250, |_| 20.0);
        let small = b.estimate_bps().unwrap();
        assert!((300_000.0..=320_000.0).contains(&small), "{small}");
        // Four times as much: a second later it has risen, not jumped.
        feed(&mut b, t0, 5000, 6000, 10, 1000, |_| 20.0);
        let rising = b.estimate_bps().unwrap();
        assert!(rising > 1.3 * small, "{rising} after {small}");
        assert!(rising <= 1.55 * small, "{rising} after {small}");
        // And on, past what arrives, to its cap.
        feed(&mut b, t0, 6000, 12_000, 10, 1000, |_| 20.0);
        let full = b.estimate_bps().unwrap();
        assert!(full > 1.4 * 800_000.0, "{full}");
        assert!(full <= 1.5 * 800_000.0 * 1.05 + 10_000.0, "{full}");
        assert!(!b.ever_over);
    }

    /// TASK-0858 #2, after a cut: once the queue has stopped growing the
    /// estimate climbs again, more slowly than from the start (GROWTH a
    /// second), as more arrives.
    #[test]
    fn after_a_cut_the_estimate_rises_again_but_slower() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 3000, 10, 1000, |_| 20.0);
        // The link slows: each packet waits 3 ms more than the last.
        feed(&mut b, t0, 3000, 4000, 10, 1000, |t| {
            20.0 + (t - 3000) as f64 / 10.0 * 3.0
        });
        // The queue stays as long as it got (320 ms) and settles.
        feed(&mut b, t0, 4000, 5000, 10, 1000, |_| 320.0);
        assert!(b.ever_over);
        let cut = b.estimate_bps().unwrap();
        assert!(cut < 800_000.0, "{cut}");
        // Twice as much arrives, without a queue of its own, for 10 s.
        feed(&mut b, t0, 5000, 15_000, 10, 2000, |_| 320.0);
        let after = b.estimate_bps().unwrap();
        assert!(after > 1.9 * cut, "{after} after a cut to {cut}");
        assert!(
            after <= GROWTH.powi(10) * 1.02 * cut,
            "{after} after a cut to {cut}"
        );
    }

    #[test]
    fn lost_packets_leave_the_rate_under_what_arrives() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        // 1000 bytes every 10 ms, a third of them lost on the way (their
        // send times skip, the delay doesn't change): what arrives is
        // about 530 kbit/s, and the estimate follows that, not what was
        // sent.
        let mut t = 0u64;
        while t < 6000 {
            if !(t / 10).is_multiple_of(3) {
                let sent = Duration::from_millis(t);
                let arrive = t0 + Duration::from_millis(t + 20);
                b.on_packet(timestamp(sent), 1000, arrive);
            }
            t += 10;
        }
        let r = b.estimate_bps().expect("an estimate");
        assert!(!b.ever_over);
        assert!(r <= 1.5 * 540_000.0 * 1.05 + 10_000.0, "{r}");
        assert!(r >= 500_000.0, "{r}");
    }

    /// A pause of `gap_ms` (a hold and resume; the sender's 64 s clock
    /// moves on meanwhile) leaves the estimate going: measured afresh,
    /// neither frozen nor cut.
    fn pause_and_resume(gap_ms: u64) {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 3000, 10, 1000, |_| 20.0);
        let before = b.estimate_bps().unwrap();
        let resume = 3000 + gap_ms;
        feed(&mut b, t0, resume, resume + 3000, 10, 1000, |_| 20.0);
        let last = timestamp(Duration::from_millis(resume + 2990));
        assert_eq!(b.last_abs, Some(last), "{gap_ms} ms: still following");
        assert!(!b.ever_over, "{gap_ms} ms: no overuse from the jump");
        let after = b.estimate_bps().unwrap();
        assert!(after >= before * 0.99, "{gap_ms} ms: {after} < {before}");
        let now = t0 + Duration::from_millis(resume + 3000);
        assert!(b.take_remb(now).is_some(), "{gap_ms} ms");
    }

    #[test]
    fn a_pause_of_forty_seconds_restarts_the_measurement() {
        pause_and_resume(40_000);
    }

    #[test]
    fn a_pause_of_forty_five_seconds_restarts_the_measurement() {
        pause_and_resume(45_000);
    }

    #[test]
    fn a_pause_over_a_wrap_of_the_send_clock_restarts_it_too() {
        pause_and_resume(64_000 + 1_000);
    }

    #[test]
    fn a_draining_queue_holds_the_rate() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 3000, 10, 1000, |_| 200.0);
        let before = b.estimate_bps().unwrap();
        // The queue empties: packets arrive 3 ms sooner each time.
        feed(&mut b, t0, 3000, 3500, 10, 1000, |t| {
            (200.0 - (t - 3000) as f64 / 10.0 * 3.0).max(0.0)
        });
        let after = b.estimate_bps().unwrap();
        assert!(after >= before * 0.99, "{after} < {before}");
    }

    #[test]
    fn the_send_clock_wraps_every_64_seconds() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        // Straddle the 64 s wrap with a steady stream.
        feed(&mut b, t0, 62_000, 66_000, 10, 1000, |_| 20.0);
        assert!(!b.ever_over);
        assert!(b.estimate_bps().unwrap() >= 800_000.0);
    }

    #[test]
    fn reports_about_once_a_second_while_packets_arrive() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        let mut sent = Vec::new();
        for s in 0..6u64 {
            feed(&mut b, t0, s * 1000, (s + 1) * 1000, 10, 1000, |_| 20.0);
            for ms in [0u64, 250, 500, 750] {
                let now = t0 + Duration::from_millis(s * 1000 + ms + 20);
                if let Some(r) = b.take_remb(now) {
                    sent.push((s * 1000 + ms, r));
                }
            }
        }
        assert!(sent.len() >= 4 && sent.len() <= 6, "{sent:?}");
        for w in sent.windows(2) {
            assert!(w[1].0 - w[0].0 >= 1000 - 250, "{sent:?}");
        }
        // Nothing arrives any more: nothing is reported.
        assert_eq!(b.take_remb(t0 + Duration::from_secs(60)), None);
    }

    #[test]
    fn a_large_drop_is_reported_at_once() {
        let (mut b, t0) = (RecvBwe::new(), Instant::now());
        feed(&mut b, t0, 0, 3000, 10, 1000, |_| 20.0);
        let now = t0 + Duration::from_millis(3020);
        let first = b.take_remb(now).expect("first report");
        assert_eq!(b.take_remb(now + Duration::from_millis(200)), None);
        feed(&mut b, t0, 3000, 4000, 10, 1000, |t| {
            20.0 + (t - 3000) as f64 / 10.0 * 3.0
        });
        let dropped = b.estimate_bps().unwrap();
        assert!(dropped < 0.8 * first as f64, "{dropped} vs {first}");
        // 200 ms after the last report: not a second yet, but it fell.
        assert!(b.take_remb(now + Duration::from_millis(200)).is_some());
    }
}
