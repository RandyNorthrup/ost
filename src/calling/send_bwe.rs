// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Send-side bandwidth estimation, as Teams' clients do it for Call
//! health's "Teams send limit" (network-sent-bw-estimate) and their video
//! encoder: every RTP packet we send carries a transport-wide sequence
//! number (header extension 3, draft-holmer-rmcat-transport-wide-cc-
//! extensions-01, the extension our offers already declare); the meeting's
//! media processor reports when each arrived (RTCP RTPFB, FMT 15), and a
//! Google-congestion-control style estimator turns those reports into the
//! rate the network takes:
//! - delay-based: one-way delay variation between packet groups through a
//!   trendline filter against an adaptive threshold (overuse cuts to 85 %
//!   of what got through, normal grows 8 % a second, underuse holds);
//! - loss-based: under 2 % loss grows 5 %, over 10 % cuts by half the loss;
//! - the estimate is the lower of the two;
//! - probing (TASK-0845, as WebRTC's ProbeController and
//!   ProbeBitrateEstimator): the estimate only grows to 1.5 times what
//!   actually gets through, so a sender that uses less than it may (simple
//!   pictures, a size held down by the CPU) would never learn the uplink.
//!   A short burst of padding at a target rate (a probe cluster) is sent at
//!   the start, again higher while each answers, and every few seconds
//!   while we send less than the estimate allows; the rate its packets
//!   arrived at raises the estimate.
//!
//! A 1:1 call may not negotiate transport-wide feedback at all: Teams
//! desktop's 1:1 offers carry abs-send-time and `goog-remb` instead, and the
//! peer's receive-side estimator reports what it measures as REMB (see
//! `remb`; `recv_bwe` is ours). Then the estimate is also bounded by:
//! - the peer's latest REMB, while it is fresh;
//! - without transport-wide feedback, a cap from the loss in the peer's
//!   receiver reports (the same rule as the loss-based estimate above).
//!
//! The estimate is the lowest of what there is. A call whose peer takes no
//! feedback has none (0), and the encoder keeps its own rate.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Where the estimate starts (bit/s), and its bounds.
const START_BPS: f64 = 600_000.0;
const MIN_BPS: f64 = 80_000.0;
const MAX_BPS: f64 = 4_000_000.0;
/// Packets sent within this of each other are one group (GCC's burst).
const BURST: Duration = Duration::from_millis(5);
/// The trendline filter's window and gain.
const WINDOW: usize = 20;
const TREND_GAIN: f64 = 4.0;
const SMOOTHING: f64 = 0.9;
/// How long send history is kept for matching feedback.
const HISTORY: Duration = Duration::from_secs(5);
/// Probing: the first cluster's rate (times the start), a cluster's least
/// packets and length, the padding each packet carries (RTP padding is at
/// most 255 bytes), how long to wait for its feedback, when an answer is
/// good enough to probe higher, and when we count as using less than the
/// estimate allows (application-limited) and probe again.
const PROBE_FIRST: f64 = 3.0;
const PROBE_MIN_PACKETS: usize = 5;
/// 30 ms, not WebRTC's 15: a token-bucket shaper lets its bucket through
/// at line speed (6 KB, the whole of a 15 ms cluster at 3 Mbit/s, read
/// 1.6 Mbit/s on a 1 Mbit/s link live), so a cluster has to outlast it.
const PROBE_LENGTH: Duration = Duration::from_millis(30);
pub const PROBE_PADDING: usize = 255;
const PROBE_WAIT: Duration = Duration::from_secs(1);
const PROBE_FURTHER: f64 = 0.7;
const PROBE_MIN_RECEIVED: f64 = 0.8;
/// WebRTC's ProbeBitrateEstimator: a cluster that arrived at under this
/// fraction of its send rate met the link's limit, and counts at
/// `PROBE_UTILIZATION` of its receive rate.
const PROBE_SATURATED: f64 = 0.9;
const PROBE_UTILIZATION: f64 = 0.95;
const ALR_RATIO: f64 = 0.65;
const ALR_HOLD: Duration = Duration::from_secs(1);
const ALR_EVERY: Duration = Duration::from_secs(5);
/// WebRTC's probe after a large drop: an estimate falling under this
/// fraction of what it was, while we sent under the earlier estimate
/// allows (a drop a burst of our own may have caused, as an encoder
/// raising its rate after a probe), is probed at `PROBE_AFTER_DROP` of
/// the earlier level within `PROBE_DROP_WINDOW`: a spurious drop is undone
/// in a probe's round trip, a real one confirmed.
const PROBE_DROP: f64 = 0.66;
const PROBE_AFTER_DROP: f64 = 0.85;
const PROBE_DROP_WINDOW: Duration = Duration::from_secs(5);

/// The estimate for this process's call (bit/s; 0 when nothing yet): Call
/// health and the video encoder read it.
static CURRENT: AtomicU64 = AtomicU64::new(0);

pub fn current_bps() -> u64 {
    CURRENT.load(Ordering::Relaxed)
}

/// One call's send side: shared by the audio and video senders (they
/// share the transport, so the sequence is transport-wide) and the RTCP
/// reader.
pub type Shared = Arc<Mutex<SendSide>>;

/// Whether calls probe: always, except that a test-harness build (the
/// `dev-hooks` feature) takes `OST_BWE_PROBING=0` to turn it off, for a
/// live before and after with one binary.
fn probing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| probing_from(crate::dev_env_string("OST_BWE_PROBING").as_deref()))
}

fn probing_from(switch: Option<&str>) -> bool {
    switch.is_none_or(|v| v.trim() != "0")
}

/// A call's send side, stamping the transport-wide sequence under `id`
/// (the id its SDP negotiated).
pub fn shared(id: u8) -> Shared {
    CURRENT.store(START_BPS as u64, Ordering::Relaxed);
    Arc::new(Mutex::new(SendSide::new(id)))
}

/// A 1:1 call's send side as its SDP negotiated: the transport-wide
/// sequence under id `twcc` (if any), abs-send-time under id `abs` (if
/// any), and the peer's REMB and receiver reports counting when `remb`.
/// With no transport-wide feedback there is no estimate until REMB or a
/// report arrives.
pub fn shared_with(twcc: Option<u8>, abs: Option<u8>, remb: bool) -> Shared {
    CURRENT.store(
        if twcc.is_some() { START_BPS as u64 } else { 0 },
        Ordering::Relaxed,
    );
    Arc::new(Mutex::new(SendSide::with(twcc, abs, remb)))
}

/// Call ended: no estimate.
pub fn reset() {
    CURRENT.store(0, Ordering::Relaxed);
}

struct Sent {
    at: Instant,
    size: usize,
    /// The probe cluster it belongs to.
    probe: Option<u32>,
}

/// A probe to send now: `packets` padding packets of `PROBE_PADDING`
/// bytes, spaced to `bps` (stamped with [`SendSide::stamp_probe`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProbeCluster {
    pub id: u32,
    pub bps: f64,
    pub packets: usize,
}

impl ProbeCluster {
    /// The gap between the cluster's packets of `size` bytes on the wire.
    pub fn spacing(&self, size: usize) -> Duration {
        Duration::from_secs_f64(size as f64 * 8.0 / self.bps.max(1.0))
    }
}

/// A cluster sent and waiting for its feedback.
struct Pending {
    cluster: ProbeCluster,
    started: Instant,
    sent: usize,
    /// All of it sent (or the sender stopped early): only then does the
    /// feedback make a result, as packets still to go may yet meet
    /// congestion.
    finished: bool,
    /// What the feedback says of its packets, by transport-wide sequence
    /// (a packet reported twice counts once): (sent, arrival µs, size).
    got: BTreeMap<u64, (Instant, i64, usize)>,
}

/// When to probe, and what the answers say (WebRTC's ProbeController and
/// ProbeBitrateEstimator, simplified).
#[derive(Default)]
struct Prober {
    next_id: u32,
    started: bool,
    pending: Option<Pending>,
    last: Option<Instant>,
    /// Since when we've sent less than the estimate allows.
    alr_since: Option<Instant>,
    /// The next rate to try after a good answer.
    further: Option<f64>,
    /// A large drop while application-limited: the level before it, and
    /// when.
    drop: Option<(f64, Instant)>,
}

/// A REMB older than this no longer bounds the estimate (they come about
/// once a second).
const REMB_STALE: Duration = Duration::from_secs(10);

pub struct SendSide {
    /// The call's transport-wide sequence extension id.
    id: u8,
    /// Packets carry it, and the peer's feedback on it is expected.
    twcc: bool,
    next_seq: u64,
    history: BTreeMap<u64, Sent>,
    estimator: Estimator,
    prober: Prober,
    /// The abs-send-time extension's id when negotiated, and what its
    /// timestamps count from.
    abs: Option<u8>,
    epoch: Instant,
    /// The peer's REMB and receiver reports bound the estimate.
    remb: bool,
    latest_remb: Option<(f64, Instant)>,
    /// A cap from the loss in the peer's receiver reports, used without
    /// transport-wide feedback (which counts loss itself): MAX_BPS for
    /// none.
    report_loss_cap: f64,
    last_report_loss: Option<Instant>,
    /// The worst loss reported since the cap last took one.
    report_loss_worst: f64,
    /// The SSRCs we send on (whose report blocks count); empty: all.
    own_ssrcs: Vec<u32>,
}

/// A send side under our own offers' id (`twcc::EXTENSION_ID`).
impl Default for SendSide {
    fn default() -> Self {
        Self::new(super::twcc::EXTENSION_ID)
    }
}

impl SendSide {
    pub fn new(id: u8) -> Self {
        Self::with(Some(id), None, false)
    }

    /// A send side as negotiated: see [`shared_with`].
    pub fn with(twcc: Option<u8>, abs: Option<u8>, remb: bool) -> Self {
        SendSide {
            id: twcc.unwrap_or(super::twcc::EXTENSION_ID),
            twcc: twcc.is_some(),
            next_seq: 1,
            history: BTreeMap::new(),
            estimator: Estimator::new(START_BPS),
            prober: Prober::default(),
            abs,
            epoch: Instant::now(),
            remb,
            latest_remb: None,
            report_loss_cap: MAX_BPS,
            last_report_loss: None,
            report_loss_worst: 0.0,
            own_ssrcs: Vec::new(),
        }
    }

    /// The SSRCs this call sends on: only report blocks about them count
    /// for the loss cap (a report also names streams of others).
    pub fn set_ssrcs(&mut self, ssrcs: &[u32]) {
        self.own_ssrcs = ssrcs.to_vec();
    }

    /// This call's estimate (bit/s): the start rate until feedback comes,
    /// 0 when the call has no feedback to estimate from.
    pub fn bps(&self) -> u64 {
        let now = Instant::now();
        let bps = self.estimate_at(now).map_or(0, |e| e as u64);
        // A REMB that ran out leaves the process-wide figure (Call health)
        // stale until the next feedback: bring it along.
        if self
            .latest_remb
            .is_some_and(|(_, at)| now.saturating_duration_since(at) > REMB_STALE)
        {
            CURRENT.store(bps, Ordering::Relaxed);
        }
        bps
    }

    /// Give an RTP packet (no extensions yet, as ours are built) its
    /// transport-wide sequence number and/or absolute send time, and
    /// remember when it went. Call it where the packet is sent (after the
    /// pacer's wait), as both stamp the time of this call.
    pub fn stamp(&mut self, rtp: &mut Vec<u8>, now: Instant) {
        self.stamp_as(rtp, now, None);
    }

    /// [`SendSide::stamp`] for a packet of probe cluster `cluster`.
    pub fn stamp_probe(&mut self, rtp: &mut Vec<u8>, now: Instant, cluster: u32) {
        if let Some(p) = self.prober.pending.as_mut()
            && p.cluster.id == cluster
        {
            p.sent += 1;
        }
        self.stamp_as(rtp, now, Some(cluster));
    }

    fn stamp_as(&mut self, rtp: &mut Vec<u8>, now: Instant, probe: Option<u32>) {
        let seq = self.next_seq;
        // One extension header holds what is negotiated.
        let twcc = self.twcc.then_some((self.id, seq as u16));
        let abs = self.abs.map(|id| {
            (
                id,
                super::abs_send_time::timestamp(now.saturating_duration_since(self.epoch)),
            )
        });
        // (An abs-send-time id that doesn't fit leaves the sequence alone.)
        let stamped = super::abs_send_time::add_extensions(rtp, twcc, abs)
            || (abs.is_some() && super::abs_send_time::add_extensions(rtp, twcc, None));
        // The sequence advances with the packets that carry it.
        if stamped && self.twcc {
            self.next_seq += 1;
            self.history.insert(
                seq,
                Sent {
                    at: now,
                    size: rtp.len(),
                    probe,
                },
            );
        }
        while let Some((&first, s)) = self.history.iter().next() {
            if now.duration_since(s.at) > HISTORY {
                self.history.remove(&first);
            } else {
                break;
            }
        }
    }

    /// What we sent (media, not probes) over the last second, in bit/s.
    fn sent_bps(&self, now: Instant) -> f64 {
        let bytes: usize = self
            .history
            .values()
            .rev()
            .take_while(|s| now.saturating_duration_since(s.at) <= Duration::from_secs(1))
            .filter(|s| s.probe.is_none())
            .map(|s| s.size)
            .sum();
        bytes as f64 * 8.0
    }

    /// This call's estimate (bit/s) now.
    #[cfg(test)]
    fn estimate(&self) -> f64 {
        self.estimate_at(Instant::now()).unwrap_or(START_BPS)
    }

    /// The estimate at `now`: the lowest of the transport-wide one (the
    /// delay- and loss-based), the peer's fresh REMB and the cap from its
    /// receiver reports. None when the call has none of them.
    fn estimate_at(&self, now: Instant) -> Option<f64> {
        let mut est = self
            .twcc
            .then(|| self.estimator.delay_bps.min(self.estimator.loss_bps));
        if self.remb {
            if let Some((r, at)) = self.latest_remb
                && now.saturating_duration_since(at) <= REMB_STALE
            {
                est = Some(est.map_or(r, |e| e.min(r)));
            }
            if self.report_loss_cap < MAX_BPS {
                est = Some(est.map_or(self.report_loss_cap, |e| e.min(self.report_loss_cap)));
            }
        }
        est.map(|e| e.clamp(MIN_BPS, MAX_BPS))
    }

    /// Loss from a receiver report (the fraction of packets lost since the
    /// last one), for a call without transport-wide feedback: over 10 %
    /// cuts the cap by half the loss from what we know of the rate, under
    /// 2 % lets it grow back.
    fn report_loss(&mut self, loss: f64, now: Instant) {
        // Reports come per stream (audio's and video's separately): the
        // worst since the cap last took one counts.
        self.report_loss_worst = self.report_loss_worst.max(loss);
        if self
            .last_report_loss
            .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(900))
        {
            return;
        }
        self.last_report_loss = Some(now);
        let loss = std::mem::take(&mut self.report_loss_worst);
        if loss > 0.10 {
            // (With no estimate yet the encoder is at its own rate.)
            let known = self.estimate_at(now).unwrap_or(START_BPS);
            self.report_loss_cap = (known * (1.0 - 0.5 * loss)).max(MIN_BPS);
        } else if loss < 0.02 {
            self.report_loss_cap = (self.report_loss_cap * 1.05).min(MAX_BPS);
        }
    }

    /// A probe to send now, if one is due: the first once anything has
    /// gone, a higher one after each good answer, and another every
    /// `ALR_EVERY` while we send under `ALR_RATIO` of the estimate. None
    /// while a cluster waits for its feedback.
    pub fn probe_due(&mut self, now: Instant) -> Option<ProbeCluster> {
        if self.history.is_empty() || !probing() {
            return None;
        }
        if let Some(p) = &self.prober.pending {
            if now.saturating_duration_since(p.started) < PROBE_WAIT {
                return None;
            }
            // No answer in time: given up.
            self.prober.pending = None;
        }
        let estimate = self.estimate_at(now).unwrap_or(START_BPS);
        let limited = self.sent_bps(now) < ALR_RATIO * estimate;
        let alr_since = if limited {
            *self.prober.alr_since.get_or_insert(now)
        } else {
            self.prober.alr_since = None;
            now
        };
        let target = if !self.prober.started {
            self.prober.started = true;
            PROBE_FIRST * START_BPS
        } else if let Some(t) = self.prober.further.take() {
            t
        } else if let Some((level, _)) = self
            .prober
            .drop
            .take()
            .filter(|(_, at)| now.saturating_duration_since(*at) <= PROBE_DROP_WINDOW)
        {
            PROBE_AFTER_DROP * level
        } else if limited
            && now.saturating_duration_since(alr_since) >= ALR_HOLD
            && self
                .prober
                .last
                .is_none_or(|t| now.saturating_duration_since(t) >= ALR_EVERY)
        {
            2.0 * estimate
        } else {
            return None;
        };
        let target = target.min(MAX_BPS);
        if target <= estimate * 1.05 {
            return None;
        }
        let wire = (PROBE_PADDING + 12 + 8 + 16) as f64;
        let packets = ((target * PROBE_LENGTH.as_secs_f64() / 8.0 / wire).ceil() as usize)
            .max(PROBE_MIN_PACKETS);
        self.prober.next_id += 1;
        let cluster = ProbeCluster {
            id: self.prober.next_id,
            bps: target,
            packets,
        };
        self.prober.pending = Some(Pending {
            cluster,
            started: now,
            sent: 0,
            finished: false,
            got: BTreeMap::new(),
        });
        self.prober.last = Some(now);
        Some(cluster)
    }

    /// Probe `cluster` has gone out, as `sent` packets (fewer when the
    /// line's sender numbered media first): from now on its feedback can
    /// make a result. Too few to measure, it's forgotten and the same rate
    /// is tried at the next chance.
    pub fn probe_finished(&mut self, cluster: &ProbeCluster, sent: usize) {
        let Some(p) = self
            .prober
            .pending
            .as_mut()
            .filter(|p| p.cluster.id == cluster.id)
        else {
            return;
        };
        if sent < PROBE_MIN_PACKETS {
            self.prober.pending = None;
            self.prober.further = Some(cluster.bps);
            return;
        }
        p.sent = sent;
        p.finished = true;
    }

    /// The probe cluster's result once enough of its feedback is in: the
    /// lower of the rate it was sent at and the rate it arrived at, or, if
    /// it arrived well under its send rate (it met the link's limit), 95 %
    /// of the rate it arrived at.
    fn probe_result(&mut self) -> Option<f64> {
        let p = self.prober.pending.as_ref()?;
        // Only once it has all gone, against what actually went (all of it
        // normally): feedback on its first packets alone says nothing of
        // the rest.
        if !p.finished
            || p.got.len() < PROBE_MIN_PACKETS
            || (p.got.len() as f64) < PROBE_MIN_RECEIVED * p.sent as f64
        {
            return None;
        }
        let p = self.prober.pending.take()?;
        let mut by_send: Vec<_> = p.got.values().copied().collect();
        by_send.sort_by_key(|g| g.0);
        let mut by_arrival = by_send.clone();
        by_arrival.sort_by_key(|g| g.1);
        let total: usize = by_send.iter().map(|g| g.2).sum();
        let send_s = by_send
            .last()?
            .0
            .duration_since(by_send.first()?.0)
            .as_secs_f64();
        let recv_s = (by_arrival.last()?.1 - by_arrival.first()?.1) as f64 / 1e6;
        if send_s <= 0.0 || recv_s <= 0.0 {
            return None;
        }
        let send_bps = (total - by_send.last()?.2) as f64 * 8.0 / send_s;
        let recv_bps = (total - by_arrival.first()?.2) as f64 * 8.0 / recv_s;
        let result = if recv_bps < PROBE_SATURATED * send_bps {
            PROBE_UTILIZATION * recv_bps
        } else {
            send_bps.min(recv_bps)
        };
        if result >= PROBE_FURTHER * p.cluster.bps && p.cluster.bps < MAX_BPS {
            self.prober.further = Some((2.0 * result).min(MAX_BPS));
        }
        Some(result)
    }

    /// Feed a decrypted RTCP compound packet; returns the new estimate
    /// when it held transport-wide feedback, a REMB or (without
    /// transport-wide feedback) a receiver report.
    pub fn on_rtcp(&mut self, rtcp: &[u8], now: Instant) -> Option<f64> {
        let before = self.estimate_at(now);
        let (got, want) = feedback_counts(rtcp);
        if want > 0 && self.twcc {
            self.estimator.loss(got, want, now);
        }
        let mut updated = None;
        for fb in feedback_packets(rtcp) {
            let latest = self.next_seq.saturating_sub(1);
            let mut results = Vec::new();
            for (seq16, arrival) in fb {
                let seq = unwrap_seq(seq16, latest);
                if let Some(s) = self.history.get(&seq) {
                    results.push(PacketResult {
                        send: s.at,
                        size: s.size,
                        arrival_us: arrival,
                    });
                    if let (Some(id), Some(p)) = (s.probe, self.prober.pending.as_mut())
                        && p.cluster.id == id
                    {
                        p.got.insert(seq, (s.at, arrival, s.size));
                    }
                }
            }
            if !results.is_empty() {
                updated = Some(self.estimator.update(&results, now));
            }
            if let Some(bps) = self.probe_result() {
                self.estimator.probe(bps);
                tracing::debug!(
                    kbps = (bps / 1000.0) as u64,
                    estimate_kbps = (self.estimate_at(now).unwrap_or(START_BPS) / 1000.0) as u64,
                    "bandwidth probe result"
                );
                updated = self.estimate_at(now);
            }
        }
        let mut heard = updated.is_some();
        if self.remb {
            if let Some(r) = super::remb::parse(rtcp).last() {
                self.latest_remb = Some((r.bitrate_bps as f64, now));
                heard = true;
            }
            if !self.twcc {
                // The worst block on a stream of ours (all, when we don't
                // know them) counts once.
                let worst = super::remb::report_losses(rtcp)
                    .into_iter()
                    .filter(|(ssrc, _)| self.own_ssrcs.is_empty() || self.own_ssrcs.contains(ssrc))
                    .map(|(_, loss)| loss)
                    .reduce(f64::max);
                if let Some(loss) = worst {
                    self.report_loss(loss, now);
                    heard = true;
                }
            }
        }
        // What the call goes by now, with every bound.
        let current = if heard { self.estimate_at(now) } else { None };
        if let Some(b) = current {
            if let Some(before) = before {
                self.note_drop(before, b, now);
            }
            CURRENT.store(b as u64, Ordering::Relaxed);
        }
        current
    }

    /// The estimate went from `before` to `after`: a large drop while we
    /// sent under what `before` allowed is probed again (`probe_due`).
    fn note_drop(&mut self, before: f64, after: f64, now: Instant) {
        if after < PROBE_DROP * before && self.sent_bps(now) < ALR_RATIO * before {
            self.prober.drop = Some((before, now));
        }
    }
}

/// The 64-bit sequence for a 16-bit one, nearest the latest we sent.
fn unwrap_seq(seq: u16, latest: u64) -> u64 {
    let base = latest & !0xffff;
    let candidates = [base.wrapping_sub(0x10000), base, base + 0x10000];
    candidates
        .into_iter()
        .map(|b| b | u64::from(seq))
        .min_by_key(|c| c.abs_diff(latest))
        .unwrap_or(u64::from(seq))
}

/// Append a one-byte header extension (the call's `id`, two bytes) to a
/// packet without extensions. False when the packet already has some.
pub fn add_extension(rtp: &mut Vec<u8>, id: u8, seq: u16) -> bool {
    super::abs_send_time::add_extensions(rtp, Some((id, seq)), None)
}

/// Each transport-wide feedback in a compound packet: (sequence, arrival
/// in µs on the receiver's clock) for every packet it says arrived.
pub fn feedback_packets(rtcp: &[u8]) -> Vec<Vec<(u16, i64)>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 4 <= rtcp.len() {
        let fmt = rtcp[at] & 0x1f;
        let pt = rtcp[at + 1];
        let len = (usize::from(u16::from_be_bytes([rtcp[at + 2], rtcp[at + 3]])) + 1) * 4;
        if at + len > rtcp.len() {
            break;
        }
        if pt == 205
            && fmt == 15
            && let Some(fb) = parse_feedback(&rtcp[at..at + len])
        {
            out.push(fb);
        }
        at += len;
    }
    out
}

fn parse_feedback(p: &[u8]) -> Option<Vec<(u16, i64)>> {
    if p.len() < 20 {
        return None;
    }
    let base = u16::from_be_bytes([p[12], p[13]]);
    let count = usize::from(u16::from_be_bytes([p[14], p[15]]));
    // 24-bit signed reference time in 64 ms units.
    let raw = (u32::from(p[16]) << 16) | (u32::from(p[17]) << 8) | u32::from(p[18]);
    let reference = if raw & 0x80_0000 != 0 {
        raw as i64 - 0x100_0000
    } else {
        raw as i64
    };
    let mut at = 20;
    let mut symbols = Vec::with_capacity(count);
    while symbols.len() < count {
        let chunk = u16::from_be_bytes([*p.get(at)?, *p.get(at + 1)?]);
        at += 2;
        if chunk & 0x8000 == 0 {
            let symbol = ((chunk >> 13) & 0x3) as u8;
            let run = usize::from(chunk & 0x1fff);
            for _ in 0..run.min(count - symbols.len()) {
                symbols.push(symbol);
            }
        } else if chunk & 0x4000 == 0 {
            for i in 0..14 {
                if symbols.len() == count {
                    break;
                }
                symbols.push(((chunk >> (13 - i)) & 1) as u8);
            }
        } else {
            for i in 0..7 {
                if symbols.len() == count {
                    break;
                }
                symbols.push(((chunk >> (12 - 2 * i)) & 3) as u8);
            }
        }
    }
    let mut time = reference * 64_000;
    let mut out = Vec::new();
    for (i, s) in symbols.iter().enumerate() {
        let seq = base.wrapping_add(i as u16);
        match s {
            1 => {
                time += i64::from(*p.get(at)?) * 250;
                at += 1;
                out.push((seq, time));
            }
            2 => {
                time += i64::from(i16::from_be_bytes([*p.get(at)?, *p.get(at + 1)?])) * 250;
                at += 2;
                out.push((seq, time));
            }
            _ => {}
        }
    }
    // Lost packets are the ones missing from `out` among `count`.
    Some(out)
}

struct PacketResult {
    send: Instant,
    size: usize,
    arrival_us: i64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Usage {
    Normal,
    Over,
    Under,
}

struct Estimator {
    delay_bps: f64,
    loss_bps: f64,
    // Trendline state.
    last_group: Option<(Instant, i64)>,
    group: Option<(Instant, Instant, i64)>,
    accumulated: f64,
    smoothed: f64,
    first_arrival: Option<i64>,
    window: VecDeque<(f64, f64)>,
    threshold: f64,
    last_threshold_update: Option<i64>,
    overuse_since: Option<i64>,
    usage: Usage,
    // Throughput of what arrived, for the decrease step.
    acked: VecDeque<(i64, usize)>,
    last_increase: Option<Instant>,
    last_loss_update: Option<Instant>,
    lost_window: (usize, usize),
}

impl Estimator {
    fn new(start: f64) -> Self {
        Estimator {
            delay_bps: start,
            // No cap from loss until reports say otherwise.
            loss_bps: MAX_BPS,
            last_group: None,
            group: None,
            accumulated: 0.0,
            smoothed: 0.0,
            first_arrival: None,
            window: VecDeque::new(),
            threshold: 12.5,
            last_threshold_update: None,
            overuse_since: None,
            usage: Usage::Normal,
            acked: VecDeque::new(),
            last_increase: None,
            last_loss_update: None,
            lost_window: (0, 0),
        }
    }

    fn acked_bps(&self) -> f64 {
        let (Some(first), Some(last)) = (self.acked.front(), self.acked.back()) else {
            return 0.0;
        };
        let span = (last.0 - first.0) as f64 / 1e6;
        if span < 0.2 {
            return 0.0;
        }
        let bytes: usize = self.acked.iter().map(|a| a.1).sum();
        bytes as f64 * 8.0 / span
    }

    fn update(&mut self, results: &[PacketResult], now: Instant) -> f64 {
        let mut sorted: Vec<&PacketResult> = results.iter().collect();
        sorted.sort_by_key(|r| r.send);
        for r in &sorted {
            self.acked.push_back((r.arrival_us, r.size));
            self.packet(r.send, r.arrival_us);
        }
        while let (Some(f), Some(l)) = (self.acked.front(), self.acked.back()) {
            if l.0 - f.0 > 1_000_000 {
                self.acked.pop_front();
            } else {
                break;
            }
        }
        self.rate_control(now);
        self.delay_bps.min(self.loss_bps).clamp(MIN_BPS, MAX_BPS)
    }

    /// Loss from a feedback window: (received, expected).
    fn loss(&mut self, received: usize, expected: usize, now: Instant) {
        self.lost_window.0 += received;
        self.lost_window.1 += expected;
        if self
            .last_loss_update
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(1))
            || self.lost_window.1 < 20
        {
            return;
        }
        let (got, want) = std::mem::take(&mut self.lost_window);
        let loss = 1.0 - got as f64 / want as f64;
        self.last_loss_update = Some(now);
        let estimate = self.loss_bps.min(self.delay_bps);
        if loss > 0.10 {
            self.loss_bps = (estimate * (1.0 - 0.5 * loss)).max(MIN_BPS);
        } else if loss < 0.02 {
            self.loss_bps = (self.loss_bps * 1.05).min(MAX_BPS);
        }
    }

    fn packet(&mut self, send: Instant, arrival: i64) {
        match self.group {
            Some((first, _, _)) if send.duration_since(first) <= BURST => {
                self.group = Some((
                    first,
                    send,
                    arrival.max(self.group.map_or(arrival, |g| g.2)),
                ));
            }
            _ => {
                if let Some((_, last_send, last_arrival)) = self.group.take() {
                    if let Some((prev_send, prev_arrival)) = self.last_group {
                        let send_delta = last_send.duration_since(prev_send).as_secs_f64() * 1000.0;
                        let arrival_delta = (last_arrival - prev_arrival) as f64 / 1000.0;
                        self.trend(arrival_delta - send_delta, last_arrival);
                    }
                    self.last_group = Some((last_send, last_arrival));
                }
                self.group = Some((send, send, arrival));
            }
        }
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
        // Adaptive threshold (GCC: k_up 0.0087, k_down 0.039, ms).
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
        self.usage = if modified > self.threshold {
            let since = *self.overuse_since.get_or_insert(now_ms);
            if now_ms - since >= 10 {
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

    /// A probe found the network takes `bps`: the delay-based estimate
    /// goes up to it at once (a loss-based cut still holds).
    fn probe(&mut self, bps: f64) {
        if bps > self.delay_bps {
            self.delay_bps = bps.min(MAX_BPS);
        }
    }

    fn rate_control(&mut self, now: Instant) {
        let dt = self
            .last_increase
            .map_or(0.0, |t| now.duration_since(t).as_secs_f64().min(1.0));
        self.last_increase = Some(now);
        match self.usage {
            Usage::Over => {
                let acked = self.acked_bps();
                let base = if acked > 0.0 { acked } else { self.delay_bps };
                self.delay_bps = (0.85 * base).max(MIN_BPS);
                // One cut per overuse episode.
                self.usage = Usage::Normal;
                self.overuse_since = None;
            }
            Usage::Normal => {
                // Don't run far ahead of what actually gets through.
                let acked = self.acked_bps();
                let cap = if acked > 0.0 {
                    1.5 * acked + 10_000.0
                } else {
                    MAX_BPS
                };
                self.delay_bps = (self.delay_bps * 1.08f64.powf(dt))
                    .min(cap.max(self.delay_bps))
                    .min(MAX_BPS);
            }
            Usage::Under => {}
        }
    }
}

/// Expected and received packet counts in a compound packet's feedback.
pub fn feedback_counts(rtcp: &[u8]) -> (usize, usize) {
    let mut at = 0;
    let (mut got, mut want) = (0, 0);
    while at + 4 <= rtcp.len() {
        let fmt = rtcp[at] & 0x1f;
        let pt = rtcp[at + 1];
        let len = (usize::from(u16::from_be_bytes([rtcp[at + 2], rtcp[at + 3]])) + 1) * 4;
        if at + len > rtcp.len() {
            break;
        }
        if pt == 205 && fmt == 15 && len >= 20 {
            want += usize::from(u16::from_be_bytes([rtcp[at + 14], rtcp[at + 15]]));
            if let Some(fb) = parse_feedback(&rtcp[at..at + len]) {
                got += fb.len();
            }
        }
        at += len;
    }
    (got, want)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn extension_is_added_as_teams_reads_it() {
        let mut p = vec![0x80, 111, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0xAA, 0xBB];
        assert!(add_extension(&mut p, 5, 0x1234));
        assert_eq!(super::super::twcc::sequence_number(&p, 5), Some(0x1234));
        assert_eq!(super::super::twcc::sequence_number(&p, 3), None);
        assert_eq!(&p[p.len() - 2..], &[0xAA, 0xBB]);
        assert!(!add_extension(&mut p, 5, 1), "only once");
    }

    /// A feedback packet: base 100, 4 packets (received, received,
    /// lost, received large), reference time 1 (64 ms).
    fn sample() -> Vec<u8> {
        let mut p = vec![0x8f, 205, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2];
        p.extend_from_slice(&100u16.to_be_bytes());
        p.extend_from_slice(&4u16.to_be_bytes());
        p.extend_from_slice(&[0, 0, 1, 7]);
        // Status vector, 2-bit symbols: 1, 1, 0, 2, then padding.
        let chunk: u16 = 0xC000 | (1 << 12) | (1 << 10) | (2 << 6);
        p.extend_from_slice(&chunk.to_be_bytes());
        p.extend_from_slice(&[4, 8]); // 1 ms, 2 ms
        p.extend_from_slice(&(-4i16).to_be_bytes()); // -1 ms
        while !p.len().is_multiple_of(4) {
            p.push(0);
        }
        let words = (p.len() / 4 - 1) as u16;
        p[2..4].copy_from_slice(&words.to_be_bytes());
        p
    }

    #[test]
    fn feedback_is_read() {
        let fb = feedback_packets(&sample());
        assert_eq!(fb, vec![vec![(100, 65_000), (101, 67_000), (103, 66_000)]]);
        assert_eq!(feedback_counts(&sample()), (3, 4));
    }

    #[test]
    fn sequence_unwraps_near_the_latest() {
        assert_eq!(unwrap_seq(65535, 65537), 65535);
        assert_eq!(unwrap_seq(1, 65537), 65537);
        assert_eq!(unwrap_seq(10, 5), 10);
    }

    #[test]
    fn steady_delivery_grows_and_queueing_cuts() {
        let mut e = Estimator::new(START_BPS);
        let t0 = Instant::now();
        let mut arrival = 0i64;
        // 2 s of 1200-byte packets every 10 ms arriving evenly: grows.
        for i in 0..200 {
            let send = t0 + Duration::from_millis(i * 10);
            arrival += 10_000;
            e.update(
                &[PacketResult {
                    send,
                    size: 1200,
                    arrival_us: arrival,
                }],
                send,
            );
        }
        let grown = e.delay_bps.min(e.loss_bps);
        assert!(grown > START_BPS, "{grown}");
        // Then each packet arrives 3 ms later than the last: queues build.
        for i in 200..400 {
            let send = t0 + Duration::from_millis(i * 10);
            arrival += 13_000;
            e.update(
                &[PacketResult {
                    send,
                    size: 1200,
                    arrival_us: arrival,
                }],
                send,
            );
        }
        assert!(e.delay_bps < grown, "{} < {grown}", e.delay_bps);
    }

    #[test]
    fn heavy_loss_cuts() {
        let mut e = Estimator::new(1_000_000.0);
        let t0 = Instant::now();
        e.loss(70, 100, t0);
        e.loss(70, 100, t0 + Duration::from_secs(2));
        assert!(e.loss_bps < 1_000_000.0);
    }
}

#[cfg(test)]
#[path = "send_bwe_more_tests.rs"]
mod more_tests;

#[cfg(test)]
#[path = "send_bwe_probe_tests.rs"]
mod probe_tests;
