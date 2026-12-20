// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Packet pacing for what we send of a camera or a shared screen
//! (TASK-0921): a frame's packets go out spread over time at a multiple
//! of the stream's target bitrate, as WebRTC's pacer sends them (libwebrtc
//! paces at 2.5 times the target), instead of back to back.
//!
//! A keyframe is many times a frame's usual size. Sent at once, it reaches
//! a Wi-Fi link as one burst, and that is what gets lost: on testpc2's
//! Wi-Fi, Teams desktop asked for a keyframe about 0.4 s after our own
//! 2 s keyframes at 960x540 30 fps (2026-12-20), and on main's smaller
//! frames its requests weren't tied to them. Spread at 2.5 times the rate,
//! a keyframe takes a few frame intervals and an ordinary frame well under
//! one.
//!
//! `OST_VIDEO_PACING=0` sends each packet as it comes, as before (for
//! live comparisons).

use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The pacing rate as a multiple of the stream's target bitrate
/// (libwebrtc's `kDefaultPaceMultiplier`).
pub const PACING_FACTOR: f64 = 2.5;
/// The target below which the pacer still paces as if it were this (a
/// stream that hasn't said yet, or one cut very low).
pub const MIN_TARGET_BPS: u64 = 300_000;
/// How far ahead of its slot a packet may go: the timer wakes at
/// millisecond steps, so a few packets may leave together (libwebrtc
/// processes its queue every 5 ms).
pub const BURST: Duration = Duration::from_millis(5);
/// No packet waits longer than this: a queue that would takes the rate up
/// to send it within this time (a very large frame on a low target).
pub const MAX_QUEUE_DELAY: Duration = Duration::from_millis(250);
/// The least time a growing queue is given to drain in, once its oldest
/// packet has waited [`MAX_QUEUE_DELAY`] or more.
const MIN_DRAIN: Duration = Duration::from_millis(10);

/// Whether packets are paced (`OST_VIDEO_PACING=0` turns it off).
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("OST_VIDEO_PACING").is_none_or(|v| v != "0"))
}

/// The packets of one line waiting to go, and when the next may.
pub struct PacketPacer {
    queue: VecDeque<(Instant, Vec<u8>)>,
    /// The bytes waiting.
    bytes: usize,
    /// When everything sent so far has gone at the pacing rate: the next
    /// packet's slot.
    free_at: Option<Instant>,
    /// Off: each packet may go as soon as it's queued.
    paced: bool,
    /// The longest a packet waited since [`PacketPacer::take_max_wait`].
    max_wait: Duration,
}

impl PacketPacer {
    pub fn new(paced: bool) -> Self {
        Self {
            queue: VecDeque::new(),
            bytes: 0,
            free_at: None,
            paced,
            max_wait: Duration::ZERO,
        }
    }

    /// Queue a packet behind the others.
    pub fn push(&mut self, packet: Vec<u8>, now: Instant) {
        self.bytes += packet.len();
        self.queue.push_back((now, packet));
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// The rate the queue goes out at, in bytes a second: the target's
    /// pacing rate, or faster when the oldest packet would otherwise wait
    /// longer than [`MAX_QUEUE_DELAY`].
    fn rate(&self, target_bps: u64, now: Instant) -> f64 {
        let paced = target_bps.max(MIN_TARGET_BPS) as f64 * PACING_FACTOR / 8.0;
        let drain = self.queue.front().map_or(0.0, |(at, _)| {
            let left = MAX_QUEUE_DELAY
                .saturating_sub(now.saturating_duration_since(*at))
                .max(MIN_DRAIN);
            self.bytes as f64 / left.as_secs_f64()
        });
        paced.max(drain)
    }

    /// When the next packet may go (`now` once its slot has come; None:
    /// nothing is waiting).
    pub fn next_at(&self, now: Instant) -> Option<Instant> {
        self.queue.front()?;
        Some(match self.free_at {
            Some(free) if self.paced && free > now + BURST => free - BURST,
            _ => now,
        })
    }

    /// The next packet, if its slot has come, at a target of `target_bps`.
    pub fn pop(&mut self, target_bps: u64, now: Instant) -> Option<Vec<u8>> {
        if self.next_at(now)? > now {
            return None;
        }
        let rate = self.rate(target_bps, now);
        let (queued, packet) = self.queue.pop_front()?;
        self.bytes -= packet.len();
        self.max_wait = self.max_wait.max(now.saturating_duration_since(queued));
        let start = self.free_at.map_or(now, |f| f.max(now));
        self.free_at = Some(start + Duration::from_secs_f64(packet.len() as f64 / rate));
        Some(packet)
    }

    /// The longest a packet waited since the last call (for the log).
    pub fn take_max_wait(&mut self) -> Duration {
        std::mem::take(&mut self.max_wait)
    }
}

/// When the frames in a pacer were handed over, for the log: how long
/// each keyframe took from handover to its last packet out. That is the
/// delay pacing adds to it (about a millisecond without pacing), bounded
/// by [`MAX_QUEUE_DELAY`].
#[derive(Default)]
pub struct FrameClock {
    frames: VecDeque<Frame>,
}

struct Frame {
    timestamp: u32,
    handed: Instant,
    packets: u32,
    bytes: usize,
    keyframe: bool,
}

/// A keyframe sent: its packets and bytes, and how long it was queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyframeSent {
    pub packets: u32,
    pub bytes: usize,
    pub queued: Duration,
}

/// Frames tracked at most (a stalled queue can't grow this without end).
const CLOCKED_FRAMES: usize = 64;

impl FrameClock {
    /// A media packet went into the pacer at `now`.
    pub fn handed(&mut self, packet: &[u8], now: Instant) {
        let Some(timestamp) = rtp_timestamp(packet) else {
            return;
        };
        if self.frames.back().is_none_or(|f| f.timestamp != timestamp) {
            self.frames.push_back(Frame {
                timestamp,
                handed: now,
                packets: 0,
                bytes: 0,
                keyframe: starts_keyframe(packet),
            });
            while self.frames.len() > CLOCKED_FRAMES {
                self.frames.pop_front();
            }
        }
        if let Some(f) = self.frames.back_mut() {
            f.packets += 1;
            f.bytes += packet.len();
        }
    }

    /// A media packet left at `now`: a keyframe's last one (the marker
    /// bit) gives how long the keyframe was queued.
    pub fn sent(&mut self, packet: &[u8], now: Instant) -> Option<KeyframeSent> {
        let timestamp = rtp_timestamp(packet)?;
        if packet[1] & 0x80 == 0 {
            return None;
        }
        // Frames before this one ended without a marker seen: gone.
        while self
            .frames
            .front()
            .is_some_and(|f| f.timestamp != timestamp)
        {
            self.frames.pop_front();
        }
        let f = self.frames.pop_front()?;
        f.keyframe.then(|| KeyframeSent {
            packets: f.packets,
            bytes: f.bytes,
            queued: now.saturating_duration_since(f.handed),
        })
    }
}

fn rtp_timestamp(packet: &[u8]) -> Option<u32> {
    let b = packet.get(4..8)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Whether an H.264 RTP packet (RFC 6184) starts a keyframe: an SPS or an
/// IDR slice alone, first in a STAP-A, or a FU-A's first fragment of one.
fn starts_keyframe(packet: &[u8]) -> bool {
    let Some(header) = super::rtp::full_header_len(packet) else {
        return false;
    };
    let p = &packet[header..];
    let nal = |b: &u8| b & 0x1f;
    match p.first().map(nal) {
        Some(5 | 7) => true,
        Some(24) => p.get(3).is_some_and(|b| matches!(nal(b), 5 | 7)),
        Some(28) => p.get(1).is_some_and(|b| b & 0x80 != 0 && nal(b) == 5),
        _ => false,
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const PACKET: usize = 1100;
    /// 600 kbit/s paced at 2.5 times: 187.5 kB/s, a 1100-byte packet
    /// every 5.87 ms.
    const TARGET: u64 = 600_000;

    /// When each queued packet leaves, the pacer asked as a forwarder asks
    /// it: at each wake-up, everything due.
    fn departures(pacer: &mut PacketPacer, target: u64, start: Instant) -> Vec<Duration> {
        let mut now = start;
        let mut out = Vec::new();
        while let Some(at) = pacer.next_at(now) {
            now = now.max(at);
            while let Some(_p) = pacer.pop(target, now) {
                out.push(now - start);
            }
            // The timer's millisecond steps.
            now += Duration::from_millis(1);
        }
        out
    }

    #[test]
    fn a_keyframe_goes_out_spread_at_two_and_a_half_times_the_target() {
        let t0 = Instant::now();
        let mut p = PacketPacer::new(true);
        // A 33 kB keyframe: 30 packets queued at once.
        for _ in 0..30 {
            p.push(vec![0; PACKET], t0);
        }
        let d = departures(&mut p, TARGET, t0);
        assert_eq!(d.len(), 30);
        // The first goes at once; the rest at the pacing rate: 30 packets
        // take 176 ms at 187.5 kB/s, less the burst allowance.
        assert_eq!(d[0], Duration::ZERO);
        let last = d[29].as_secs_f64();
        assert!((0.160..0.180).contains(&last), "last after {last} s");
        // Never more than two together (the 5 ms burst allowance).
        for w in d.windows(3) {
            assert!(w[2] > w[0], "three at once at {:?}", w[0]);
        }
    }

    #[test]
    fn a_small_frame_goes_out_at_once_when_nothing_waits() {
        let t0 = Instant::now();
        let mut p = PacketPacer::new(true);
        p.push(vec![0; 400], t0);
        p.push(vec![0; 400], t0);
        assert_eq!(departures(&mut p, TARGET, t0), vec![Duration::ZERO; 2]);
        // The next frame, a frame interval later, goes at once too.
        let t1 = t0 + Duration::from_millis(33);
        p.push(vec![0; PACKET], t1);
        assert_eq!(p.next_at(t1), Some(t1));
        assert!(p.pop(TARGET, t1).is_some());
    }

    #[test]
    fn a_higher_target_paces_faster() {
        let t0 = Instant::now();
        let mut slow = PacketPacer::new(true);
        let mut fast = PacketPacer::new(true);
        for _ in 0..20 {
            slow.push(vec![0; PACKET], t0);
            fast.push(vec![0; PACKET], t0);
        }
        let slow = departures(&mut slow, TARGET, t0);
        let fast = departures(&mut fast, 4 * TARGET, t0);
        assert!(fast[19] * 3 < slow[19], "{:?} vs {:?}", fast[19], slow[19]);
        // An unknown target (0) paces as the floor does.
        let mut floor = PacketPacer::new(true);
        let mut zero = PacketPacer::new(true);
        for _ in 0..10 {
            floor.push(vec![0; PACKET], t0);
            zero.push(vec![0; PACKET], t0);
        }
        assert_eq!(
            departures(&mut floor, MIN_TARGET_BPS, t0),
            departures(&mut zero, 0, t0)
        );
    }

    #[test]
    fn the_pacer_never_falls_behind_the_stream() {
        let t0 = Instant::now();
        let mut p = PacketPacer::new(true);
        // A 150 kB keyframe on the lowest target would take 640 ms at the
        // pacing rate: it goes within the queue's bound instead.
        for _ in 0..136 {
            p.push(vec![0; PACKET], t0);
        }
        let d = departures(&mut p, 0, t0);
        assert_eq!(d.len(), 136);
        assert!(
            d[135] <= MAX_QUEUE_DELAY + Duration::from_millis(15),
            "last after {:?}",
            d[135]
        );
        assert!(p.take_max_wait() >= Duration::from_millis(200));
        assert_eq!(p.take_max_wait(), Duration::ZERO);

        // A steady stream at its target never builds a queue: 30 frames a
        // second of 2.5 kB (600 kbit/s), each out well within its interval.
        let mut p = PacketPacer::new(true);
        let mut now = t0;
        for _ in 0..90 {
            p.push(vec![0; 1250], now);
            p.push(vec![0; 1250], now);
            let d = departures(&mut p, TARGET, now);
            assert_eq!(d.len(), 2);
            assert!(d[1] < Duration::from_millis(10), "frame took {:?}", d[1]);
            now += Duration::from_micros(33_333);
        }
    }

    /// An H.264 packet of frame `ts` carrying `payload`, the frame's last
    /// with `marker`.
    fn h264(ts: u32, marker: bool, payload: &[u8]) -> Vec<u8> {
        let mut p = super::super::rtp::encode(107, 1, ts, 9, payload);
        if marker {
            p[1] |= 0x80;
        }
        p
    }

    #[test]
    fn keyframes_are_told_by_their_first_packet() {
        // SPS, IDR, a STAP-A with the SPS first, an IDR's first fragment.
        for first in [
            vec![0x67, 1],
            vec![0x65, 1],
            vec![0x78, 0, 2, 0x67, 1],
            vec![0x7c, 0x85, 1],
        ] {
            assert!(starts_keyframe(&h264(1, false, &first)), "{first:?}");
        }
        // A P slice, a later fragment of an IDR, a STAP-A of other units.
        for first in [
            vec![0x41, 1],
            vec![0x7c, 0x05, 1],
            vec![0x78, 0, 2, 0x41, 1],
        ] {
            assert!(!starts_keyframe(&h264(1, false, &first)), "{first:?}");
        }
    }

    #[test]
    fn a_keyframe_is_clocked_from_handover_to_its_last_packet() {
        let t0 = Instant::now();
        let mut c = FrameClock::default();
        // A keyframe of 3 packets, then a P frame, handed over together.
        c.handed(&h264(100, false, &[0x67, 1]), t0);
        c.handed(&h264(100, false, &[0x7c, 0x85, 1]), t0);
        c.handed(&h264(100, true, &[0x7c, 0x45, 1]), t0);
        c.handed(&h264(200, true, &[0x41, 1]), t0);
        let ms = Duration::from_millis;
        assert_eq!(c.sent(&h264(100, false, &[0x67, 1]), t0), None);
        assert_eq!(
            c.sent(&h264(100, false, &[0x7c, 0x85, 1]), t0 + ms(6)),
            None
        );
        let k = c
            .sent(&h264(100, true, &[0x7c, 0x45, 1]), t0 + ms(12))
            .unwrap();
        assert_eq!((k.packets, k.queued), (3, ms(12)));
        assert_eq!(k.bytes, 12 + 2 + 2 * (12 + 3));
        // The P frame isn't a keyframe: nothing to log.
        assert_eq!(c.sent(&h264(200, true, &[0x41, 1]), t0 + ms(14)), None);
        // A keyframe whose frame before it never showed its marker.
        c.handed(&h264(300, false, &[0x41, 1]), t0);
        c.handed(&h264(400, true, &[0x65, 1]), t0 + ms(30));
        let k = c.sent(&h264(400, true, &[0x65, 1]), t0 + ms(40)).unwrap();
        assert_eq!((k.packets, k.queued), (1, ms(10)));
    }

    #[test]
    fn unpaced_everything_goes_at_once() {
        let t0 = Instant::now();
        let mut p = PacketPacer::new(false);
        for _ in 0..30 {
            p.push(vec![0; PACKET], t0);
        }
        assert_eq!(departures(&mut p, TARGET, t0), vec![Duration::ZERO; 30]);
    }
}
