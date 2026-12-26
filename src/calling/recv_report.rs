// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What we receive, for the report blocks of our RTCP (RFC 3550 6.4):
//! for each stream the peer sends us, fraction and cumulative lost, the
//! extended highest sequence number, interarrival jitter, and LSR/DLSR
//! from the peer's last sender report on it (TASK-0925). Without them a
//! sender hears of no loss, jitter or round trip from us, and its
//! bandwidth estimate for us stays low.
//!
//! The counting follows WebRTC's receiver (libwebrtc at 798c0a59f68c,
//! modules/rtp_rtcp/source/receive_statistics_impl.cc), as the senders we
//! talk to are WebRTC stacks:
//! - every packet counts as received, duplicates and late ones too, so they
//!   lower the loss (`UpdateCounters`, :121-157); the cumulative loss
//!   sent is clamped to 0..0x7FFFFF (:265-283);
//! - a jump of more than 50 (`kDefaultMaxReorderingThreshold`,
//!   rtp_rtcp_config.h:16; video too, as it is without NACK,
//!   video/rtp_video_stream_receiver2.cc:1257-1259) waits for the next
//!   packet: if that one follows it, the stream restarted and the gap is
//!   no loss (`UpdateOutOfOrder`, :72-119);
//! - the jitter moves only on a packet with a new RTP timestamp (a video
//!   frame's packets share one) and ignores jumps of 5 s or more
//!   (`UpdateJitter`, :149-157, :159-178);
//! - a stream silent for 8 s gives no block (`kStatisticsTimeout`, :39,
//!   :247); fraction = 255 * lost / expected since the last report
//!   (:255-262).
//!
//! Report blocks go out about once a second for video and every 5 s for
//! audio (rtcp_sender.cc:624-660), in our sender report when we send on
//! that line, else in a receiver report; at most 31 in one packet
//! (`kMaxNumberOfReportBlocks`, receiver_report.h:29), the order rotating
//! when there are more (receive_statistics_impl.cc:403-418).
//!
//! A peer can send any number of SSRCs: at most [`MAX_SOURCES`] are
//! counted.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::rtcp::{MAX_REPORT_BLOCKS, ReportBlock};

/// Streams counted at once, as many as SRTP keeps streams for (an SSRC
/// SRTP drops goes here too: [`Receivers::forget`]). A new SSRC takes the
/// place of the one silent longest, once that one has been silent
/// [`TIMEOUT`]; else it isn't counted.
pub const MAX_SOURCES: usize = super::srtp::MAX_STREAMS;
/// A stream silent this long gives no block (and its place may go).
pub const TIMEOUT: Duration = Duration::from_secs(8);
/// A sequence jump larger than this waits for the next packet.
const MAX_REORDERING: i64 = 50;
/// Video's RTP clock (Hz): jitter ignores a timestamp jump of 5 s of it.
const VIDEO_CLOCK: i64 = 90_000;

/// Which of our lines a stream arrives on, and so which of our reports
/// carries its block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Audio,
    Camera,
    Share,
}

impl Line {
    const ALL: [Line; 3] = [Line::Audio, Line::Camera, Line::Share];

    fn index(self) -> usize {
        match self {
            Line::Audio => 0,
            Line::Camera => 1,
            Line::Share => 2,
        }
    }

    /// How often the line reports: WebRTC's defaults, 5 s for audio and
    /// 1 s for video.
    pub fn interval(self) -> Duration {
        match self {
            Line::Audio => Duration::from_secs(5),
            Line::Camera | Line::Share => Duration::from_secs(1),
        }
    }
}

/// Which report a line's blocks go out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    SenderReport,
    ReceiverReport,
}

/// One received stream's counts.
#[derive(Debug)]
struct Source {
    ssrc: u32,
    line: Line,
    /// Any packet of it (for its place in the table).
    seen: Instant,
    /// The last packet in order (for the timeout and the jitter).
    last_arrival: Option<Instant>,
    last_timestamp: u32,
    clock: u32,
    packets: u64,
    /// Extended sequence numbers: the highest in order, and where the
    /// last report stood.
    seq_max: i64,
    last_report_seq_max: i64,
    /// A packet that jumped too far, waiting for the next one.
    out_of_order: Option<u16>,
    cumulative_loss: i64,
    last_report_loss: i64,
    loss_offset: i64,
    jitter_q4: i64,
    /// The peer's last sender report on it: NTP's middle 32 bits, and when
    /// it arrived.
    sender_report: Option<(u32, Instant)>,
}

impl Source {
    fn new(ssrc: u32, line: Line, at: Instant) -> Self {
        Source {
            ssrc,
            line,
            seen: at,
            last_arrival: None,
            last_timestamp: 0,
            clock: 0,
            packets: 0,
            seq_max: -1,
            last_report_seq_max: -1,
            out_of_order: None,
            cumulative_loss: 0,
            last_report_loss: 0,
            loss_offset: 0,
            jitter_q4: 0,
            sender_report: None,
        }
    }

    /// `seq` extended next to the highest so far (the shorter way round).
    fn unwrap(&self, seq: u16) -> i64 {
        if self.packets <= 1 {
            return i64::from(seq);
        }
        let last = self.seq_max.max(0);
        let diff = seq.wrapping_sub(last as u16) as i16;
        last + i64::from(diff)
    }

    fn on_packet(&mut self, seq: u16, timestamp: u32, clock: u32, at: Instant) {
        self.seen = at;
        self.packets += 1;
        self.cumulative_loss -= 1;
        let ext = self.unwrap(seq);
        if self.packets == 1 {
            self.seq_max = ext - 1;
            self.last_report_seq_max = ext - 1;
        } else if self.out_of_order_or_old(seq, ext) {
            return;
        }
        // In order: what it skipped is lost (until it arrives late).
        self.cumulative_loss += ext - self.seq_max;
        self.seq_max = ext;
        // (Clock 0: a packet whose clock isn't the stream's, such as a
        // tone at another rate; counted, but the jitter left alone.)
        if clock == 0 {
            return;
        }
        if timestamp != self.last_timestamp && self.packets > 1 {
            self.jitter(timestamp, clock, at);
        }
        self.last_timestamp = timestamp;
        self.last_arrival = Some(at);
    }

    /// A packet that isn't the next in order: true when it counts no
    /// further (old, or a jump waiting for its follower).
    fn out_of_order_or_old(&mut self, seq: u16, ext: i64) -> bool {
        if let Some(jumped) = self.out_of_order.take() {
            // The jump counts as received after all.
            self.cumulative_loss -= 1;
            if seq == jumped.wrapping_add(1) {
                // Two in a row there: the stream restarted. Its gap is no
                // loss, for this interval either.
                self.last_report_seq_max = ext - 2;
                self.seq_max = ext - 2;
                return false;
            }
        }
        if (ext - self.seq_max).abs() > MAX_REORDERING {
            self.out_of_order = Some(seq);
            self.cumulative_loss += 1;
            return true;
        }
        ext <= self.seq_max
    }

    fn jitter(&mut self, timestamp: u32, clock: u32, at: Instant) {
        let Some(last) = self.last_arrival else {
            return;
        };
        if clock != self.clock {
            // The clock changed (another codec): the estimate in the new
            // one's units.
            if self.clock != 0 && clock != 0 {
                self.jitter_q4 = self.jitter_q4 * i64::from(clock) / i64::from(self.clock);
            }
            self.clock = clock;
        }
        // The time between the two arrivals in RTP units (whole ones,
        // truncated, from µs as WebRTC's TimeDelta).
        let since = at.saturating_duration_since(last).as_micros();
        let arrival = i64::try_from(since * u128::from(clock) / 1_000_000).unwrap_or(i64::MAX);
        let sent = i64::from(timestamp.wrapping_sub(self.last_timestamp) as i32);
        let d = arrival - sent;
        if d.abs() < 5 * VIDEO_CLOCK {
            self.jitter_q4 += ((d.abs() << 4) - self.jitter_q4 + 8) >> 4;
        }
    }

    /// Its report block, and the interval starting again; None when it
    /// has gone quiet.
    fn block(&mut self, now: Instant) -> Option<ReportBlock> {
        let last = self.last_arrival?;
        if now.saturating_duration_since(last) >= TIMEOUT {
            return None;
        }
        let expected = self.seq_max - self.last_report_seq_max;
        let lost = self.cumulative_loss - self.last_report_loss;
        let fraction = if expected > 0 && lost > 0 {
            (255 * lost / expected).min(255) as u8
        } else {
            0
        };
        let mut cumulative = self.cumulative_loss + self.loss_offset;
        if cumulative < 0 {
            // Never below 0 (WebRTC: senders misread a negative count).
            cumulative = 0;
            self.loss_offset = -self.cumulative_loss;
        }
        let (lsr, dlsr) = match self.sender_report {
            Some((lsr, at)) => (lsr, dlsr(now.saturating_duration_since(at))),
            None => (0, 0),
        };
        self.last_report_loss = self.cumulative_loss;
        self.last_report_seq_max = self.seq_max;
        Some(ReportBlock {
            ssrc: self.ssrc,
            fraction,
            cumulative_lost: cumulative.min(0x7F_FFFF) as u32,
            highest_seq: self.seq_max as u32,
            jitter: (self.jitter_q4 >> 4).clamp(0, i64::from(u32::MAX)) as u32,
            lsr,
            dlsr,
        })
    }
}

/// A delay in 1/65536 s (DLSR's unit).
fn dlsr(d: Duration) -> u32 {
    let units = d.as_secs_f64() * 65536.0;
    units.min(f64::from(u32::MAX)) as u32
}

/// Per line: when it last reported, and when by our sender report.
#[derive(Debug, Default, Clone, Copy)]
struct LineState {
    reported: Option<Instant>,
    by_sender_report: Option<Instant>,
    next_receiver_report: Option<Instant>,
    /// Where the next report starts, when there are more than 31.
    rotate: usize,
    /// Reports that carried blocks, by our SR and by an RR, and the
    /// blocks in them (for the log).
    tally: Tally,
}

/// One line's reports with blocks so far.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    pub sender_reports: u64,
    pub receiver_reports: u64,
    pub blocks: u64,
}

/// Every stream the peer sends us in one call.
#[derive(Debug)]
pub struct Receivers {
    sources: Vec<Source>,
    lines: [LineState; 3],
    /// For the receiver reports' spread (0.5-1.5 of the interval).
    rng: u64,
    /// SSRCs not counted for want of room (for the log).
    pub refused: u64,
}

impl Default for Receivers {
    fn default() -> Self {
        Self::new()
    }
}

impl Receivers {
    pub fn new() -> Self {
        let mut seed = [0u8; 8];
        let _ = getrandom::fill(&mut seed);
        Receivers {
            sources: Vec::new(),
            lines: [LineState::default(); 3],
            rng: u64::from_le_bytes(seed) | 1,
            refused: 0,
        }
    }

    /// An authenticated RTP packet arrived at `at` (when it left the
    /// socket): SSRC, sequence number and timestamp from its header, the
    /// payload's RTP clock (0: counted, the jitter left alone). False when
    /// it isn't counted (no room).
    pub fn on_rtp(
        &mut self,
        line: Line,
        ssrc: u32,
        seq: u16,
        timestamp: u32,
        clock: u32,
        at: Instant,
    ) -> bool {
        let i = match self.sources.iter().position(|s| s.ssrc == ssrc) {
            Some(i) => i,
            None => match self.place(at) {
                Some(i) => {
                    self.sources[i] = Source::new(ssrc, line, at);
                    i
                }
                None if self.sources.len() < MAX_SOURCES => {
                    self.sources.push(Source::new(ssrc, line, at));
                    self.sources.len() - 1
                }
                None => {
                    self.refused += 1;
                    return false;
                }
            },
        };
        let s = &mut self.sources[i];
        s.line = line;
        s.on_packet(seq, timestamp, clock, at);
        true
    }

    /// A full table's place for a new stream: the one silent longest, if
    /// it has been silent [`TIMEOUT`].
    fn place(&self, at: Instant) -> Option<usize> {
        if self.sources.len() < MAX_SOURCES {
            return None;
        }
        self.sources
            .iter()
            .enumerate()
            .filter(|(_, s)| at.saturating_duration_since(s.seen) >= TIMEOUT)
            .min_by_key(|(_, s)| s.seen)
            .map(|(i, _)| i)
    }

    /// The peer's sender report on `ssrc` (its 64-bit NTP time) arrived
    /// at `at`: the LSR and DLSR of its block. A stream we hold no counts
    /// for is ignored.
    pub fn on_sender_report(&mut self, ssrc: u32, ntp: u64, at: Instant) {
        if let Some(s) = self.sources.iter_mut().find(|s| s.ssrc == ssrc) {
            s.sender_report = Some(((ntp >> 16) as u32, at));
        }
    }

    /// The line's report blocks now (at most 31; none for a stream silent
    /// [`TIMEOUT`]), each stream's interval starting again.
    pub fn take_blocks(&mut self, line: Line, now: Instant, via: Via) -> Vec<ReportBlock> {
        let mine: Vec<usize> = (0..self.sources.len())
            .filter(|&i| self.sources[i].line == line)
            .collect();
        let state = &mut self.lines[line.index()];
        let mut blocks = Vec::new();
        let start = if mine.is_empty() {
            0
        } else {
            state.rotate % mine.len()
        };
        let mut next = start;
        for k in 0..mine.len() {
            if blocks.len() == MAX_REPORT_BLOCKS {
                break;
            }
            let at = (start + k) % mine.len();
            if let Some(b) = self.sources[mine[at]].block(now) {
                blocks.push(b);
            }
            next = at + 1;
        }
        state.rotate = next;
        state.reported = Some(now);
        if via == Via::SenderReport {
            state.by_sender_report = Some(now);
        }
        if !blocks.is_empty() {
            match via {
                Via::SenderReport => state.tally.sender_reports += 1,
                Via::ReceiverReport => state.tally.receiver_reports += 1,
            }
            state.tally.blocks += blocks.len() as u64;
        }
        blocks
    }

    /// Whether a receiver report on `line` is due: when no sender report
    /// of ours has carried its blocks for two intervals, every interval
    /// spread over 0.5-1.5 of it as WebRTC does (the first at once).
    pub fn receiver_report_due(&mut self, line: Line, now: Instant) -> bool {
        let interval = line.interval();
        let state = self.lines[line.index()];
        if state
            .by_sender_report
            .is_some_and(|t| now.saturating_duration_since(t) < 2 * interval)
        {
            return false;
        }
        if state.next_receiver_report.is_some_and(|t| now < t) {
            return false;
        }
        // xorshift64: a spread, not a secret.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let spread = 0.5 + (self.rng % 1001) as f64 / 1000.0;
        self.lines[line.index()].next_receiver_report = Some(now + interval.mul_f64(spread));
        true
    }

    /// SRTP dropped this SSRC's stream: its counts go too (a stream that
    /// comes back starts clean, as SRTP's does).
    pub fn forget(&mut self, ssrc: u32) {
        self.sources.retain(|s| s.ssrc != ssrc);
    }

    /// Each line's reports with blocks so far (audio, camera, share).
    pub fn tally(&self) -> [Tally; 3] {
        self.lines.map(|l| l.tally)
    }

    /// Streams counted now (tests and the log).
    pub fn len(&self) -> usize {
        self.sources.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    /// The lines, for the reporter.
    pub fn lines() -> [Line; 3] {
        Line::ALL
    }
}

/// The call's receive counts, shared by the receive loop (which counts)
/// and the senders and reporter (which report). A std mutex: held only
/// for a count or a report, never across an await.
pub type Shared = Arc<Mutex<Receivers>>;

pub fn shared() -> Shared {
    Arc::new(Mutex::new(Receivers::new()))
}

/// Our sender report on a line we send, with the blocks of what we
/// receive on it (which then needs no receiver report).
pub fn sender_report(
    reports: &Shared,
    send: &super::rtcp::RtpSendStats,
    line: Line,
    cname: &str,
) -> Vec<u8> {
    let blocks = reports
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take_blocks(line, Instant::now(), Via::SenderReport);
    super::rtcp::build_sender_report(send, &blocks, cname)
}

/// SSRC, sequence number and timestamp of an RTP packet's header.
pub fn header(rtp: &[u8]) -> Option<(u32, u16, u32)> {
    let h = rtp.get(..12)?;
    Some((
        u32::from_be_bytes([h[8], h[9], h[10], h[11]]),
        u16::from_be_bytes([h[2], h[3]]),
        u32::from_be_bytes([h[4], h[5], h[6], h[7]]),
    ))
}

#[cfg(test)]
#[path = "recv_report_tests.rs"]
mod tests;
