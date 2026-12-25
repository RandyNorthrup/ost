// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! RTCP packet building and parsing (RFC 3550).
//!
//! Builds compound RTCP packets (SR/RR + SDES) for periodic reporting,
//! and parses incoming RTCP packets to extract sender report timing info.

use std::time::{SystemTime, UNIX_EPOCH};

/// NTP epoch offset: seconds between 1900-01-01 and 1970-01-01.
const NTP_EPOCH_OFFSET: u64 = 2_208_988_800;

/// RTCP packet types (RFC 3550 section 12.1).
const PT_SR: u8 = 200;
const PT_RR: u8 = 201;
const PT_SDES: u8 = 202;

/// SDES item types.
const SDES_CNAME: u8 = 1;

/// What the call test received (its result's counts; the report blocks
/// come from [`super::recv_report`]).
#[derive(Debug, Clone, Default)]
pub struct RtpRecvStats {
    pub packets_received: u32,
    pub highest_seq: u32,
}

/// One report block (RFC 3550 6.4.1): what we received of `ssrc`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReportBlock {
    pub ssrc: u32,
    /// Lost since the last report, of 256.
    pub fraction: u8,
    /// Lost in all (24 bits).
    pub cumulative_lost: u32,
    /// The extended highest sequence number (cycles << 16 | number).
    pub highest_seq: u32,
    /// Interarrival jitter, in the stream's RTP clock units.
    pub jitter: u32,
    /// The middle 32 bits of the NTP time of the sender's last report on
    /// it, and the time since, in 1/65536 s (0 and 0 before one).
    pub lsr: u32,
    pub dlsr: u32,
}

/// Report blocks one SR or RR can carry (its 5-bit count).
pub const MAX_REPORT_BLOCKS: usize = 31;

/// Statistics for tracking sent RTP packets (used to build SR).
#[derive(Debug, Clone, Default)]
pub struct RtpSendStats {
    pub packets_sent: u32,
    pub bytes_sent: u32,
    pub ssrc: u32,
    pub last_rtp_timestamp: u32,
}

/// Parsed RTCP block from incoming compound packet.
#[derive(Debug)]
pub enum RtcpBlock {
    SenderReport {
        ssrc: u32,
        ntp_timestamp: u64,
        rtp_timestamp: u32,
        sender_packet_count: u32,
        sender_octet_count: u32,
    },
    ReceiverReport {
        ssrc: u32,
    },
    Sdes,
    Unknown(u8),
}

/// Check if a UDP packet is RTCP (demux from RTP/STUN on same port).
///
/// RTCP packet types in use are 200-207 in byte[1] (SR, RR, SDES, BYE,
/// APP, RTPFB, PSFB and XR; RFC 5761 section 4). RTP packets carry M|PT
/// there, and the payload types that would collide (72-79 with the
/// marker bit) are the ones RFC 5761 tells senders not to use.
pub fn is_rtcp_packet(data: &[u8]) -> bool {
    if data.len() < 8 {
        return false;
    }
    let pt = data[1];
    (200..=207).contains(&pt)
}

/// Get current NTP timestamp (seconds since 1900-01-01, 32.32 fixed point).
pub fn ntp_timestamp() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() + NTP_EPOCH_OFFSET;
    let frac = ((now.subsec_nanos() as u64) << 32) / 1_000_000_000;
    (secs << 32) | frac
}

/// Build a compound RTCP Sender Report + SDES packet, with a report
/// block on each stream in `blocks` (the first 31).
pub fn build_sender_report(
    send_stats: &RtpSendStats,
    blocks: &[ReportBlock],
    cname: &str,
) -> Vec<u8> {
    let blocks = &blocks[..blocks.len().min(MAX_REPORT_BLOCKS)];
    let mut buf = Vec::with_capacity(64 + 24 * blocks.len());

    let ntp = ntp_timestamp();
    // Header: V=2, P=0, RC, PT=200; its length is filled in below.
    buf.push(0x80 | blocks.len() as u8);
    buf.push(PT_SR);
    buf.extend_from_slice(&[0, 0]);
    buf.extend_from_slice(&send_stats.ssrc.to_be_bytes());
    // NTP timestamp, and the RTP timestamp it corresponds to.
    buf.extend_from_slice(&((ntp >> 32) as u32).to_be_bytes());
    buf.extend_from_slice(&(ntp as u32).to_be_bytes());
    buf.extend_from_slice(&send_stats.last_rtp_timestamp.to_be_bytes());
    buf.extend_from_slice(&send_stats.packets_sent.to_be_bytes());
    buf.extend_from_slice(&send_stats.bytes_sent.to_be_bytes());
    push_blocks(&mut buf, blocks);
    set_length(&mut buf, 0);

    append_sdes(&mut buf, send_stats.ssrc, cname);
    buf
}

/// Build a compound RTCP Receiver Report + SDES packet, with a report
/// block on each stream in `blocks` (the first 31).
pub fn build_receiver_report(local_ssrc: u32, blocks: &[ReportBlock], cname: &str) -> Vec<u8> {
    let blocks = &blocks[..blocks.len().min(MAX_REPORT_BLOCKS)];
    let mut buf = Vec::with_capacity(40 + 24 * blocks.len());
    buf.push(0x80 | blocks.len() as u8);
    buf.push(PT_RR);
    buf.extend_from_slice(&[0, 0]);
    buf.extend_from_slice(&local_ssrc.to_be_bytes());
    push_blocks(&mut buf, blocks);
    set_length(&mut buf, 0);

    append_sdes(&mut buf, local_ssrc, cname);
    buf
}

/// The report blocks, 24 bytes each.
fn push_blocks(buf: &mut Vec<u8>, blocks: &[ReportBlock]) {
    for b in blocks {
        buf.extend_from_slice(&b.ssrc.to_be_bytes());
        let lost = b.cumulative_lost & 0x00FF_FFFF;
        buf.push(b.fraction);
        buf.extend_from_slice(&lost.to_be_bytes()[1..]);
        buf.extend_from_slice(&b.highest_seq.to_be_bytes());
        buf.extend_from_slice(&b.jitter.to_be_bytes());
        buf.extend_from_slice(&b.lsr.to_be_bytes());
        buf.extend_from_slice(&b.dlsr.to_be_bytes());
    }
}

/// The length field of the packet starting at `start` (32-bit words
/// minus one).
fn set_length(buf: &mut [u8], start: usize) {
    let words = (buf.len() - start) / 4 - 1;
    buf[start + 2] = (words >> 8) as u8;
    buf[start + 3] = words as u8;
}

/// Append an SDES chunk to an RTCP compound packet.
fn append_sdes(buf: &mut Vec<u8>, ssrc: u32, cname: &str) {
    let sdes_start = buf.len();

    // Header: V=2, P=0, SC=1, PT=SDES
    buf.push(0x81);
    buf.push(PT_SDES);
    let len_pos = buf.len();
    buf.extend_from_slice(&[0, 0]);

    // SSRC/CSRC chunk
    buf.extend_from_slice(&ssrc.to_be_bytes());

    // CNAME item
    let cname_bytes = cname.as_bytes();
    buf.push(SDES_CNAME);
    buf.push(cname_bytes.len() as u8);
    buf.extend_from_slice(cname_bytes);

    // End item
    buf.push(0);

    // Pad to 4-byte boundary
    while !(buf.len() - sdes_start).is_multiple_of(4) {
        buf.push(0);
    }

    let sdes_words = (buf.len() - sdes_start) / 4 - 1;
    buf[len_pos] = (sdes_words >> 8) as u8;
    buf[len_pos + 1] = sdes_words as u8;
}

/// Parse incoming RTCP compound packet into blocks.
pub fn parse_rtcp(data: &[u8]) -> Vec<RtcpBlock> {
    let mut blocks = Vec::new();
    let mut offset = 0;

    while offset + 4 <= data.len() {
        let pt = data[offset + 1];
        let length_words = u16::from_be_bytes([data[offset + 2], data[offset + 3]]) as usize;
        let packet_len = (length_words + 1) * 4;

        if offset + packet_len > data.len() {
            break;
        }

        let pkt = &data[offset..offset + packet_len];

        match pt {
            PT_SR if pkt.len() >= 28 => {
                let ssrc = u32::from_be_bytes([pkt[4], pkt[5], pkt[6], pkt[7]]);
                let ntp_hi = u32::from_be_bytes([pkt[8], pkt[9], pkt[10], pkt[11]]);
                let ntp_lo = u32::from_be_bytes([pkt[12], pkt[13], pkt[14], pkt[15]]);
                let rtp_ts = u32::from_be_bytes([pkt[16], pkt[17], pkt[18], pkt[19]]);
                let pkt_count = u32::from_be_bytes([pkt[20], pkt[21], pkt[22], pkt[23]]);
                let oct_count = u32::from_be_bytes([pkt[24], pkt[25], pkt[26], pkt[27]]);

                blocks.push(RtcpBlock::SenderReport {
                    ssrc,
                    ntp_timestamp: ((ntp_hi as u64) << 32) | ntp_lo as u64,
                    rtp_timestamp: rtp_ts,
                    sender_packet_count: pkt_count,
                    sender_octet_count: oct_count,
                });
            }
            PT_RR if pkt.len() >= 8 => {
                let ssrc = u32::from_be_bytes([pkt[4], pkt[5], pkt[6], pkt[7]]);
                blocks.push(RtcpBlock::ReceiverReport { ssrc });
            }
            PT_SDES => {
                blocks.push(RtcpBlock::Sdes);
            }
            other => {
                blocks.push(RtcpBlock::Unknown(other));
            }
        }

        offset += packet_len;
    }

    blocks
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn test_ntp_timestamp_reasonable() {
        let ntp = ntp_timestamp();
        let secs = ntp >> 32;
        // Should be well past year 2020 in NTP epoch
        assert!(secs > NTP_EPOCH_OFFSET + 50 * 365 * 86400);
    }

    #[test]
    fn test_is_rtcp_packet() {
        // SR: byte[1] = 200
        let sr = [0x80, 200, 0, 6, 0, 0, 0, 0];
        assert!(is_rtcp_packet(&sr));

        // RTP PCMU: byte[1] = 0
        let rtp = [0x80, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(!is_rtcp_packet(&rtp));
    }

    #[test]
    fn test_build_and_parse_sr() {
        let send = RtpSendStats {
            ssrc: 0x12345678,
            packets_sent: 100,
            bytes_sent: 16000,
            last_rtp_timestamp: 16000,
        };
        let buf = build_sender_report(&send, &[], "test@example.com");

        // Should be parseable
        let blocks = parse_rtcp(&buf);
        assert!(!blocks.is_empty());
        match &blocks[0] {
            RtcpBlock::SenderReport {
                ssrc,
                sender_packet_count,
                ..
            } => {
                assert_eq!(*ssrc, 0x12345678);
                assert_eq!(*sender_packet_count, 100);
            }
            other => panic!("Expected SenderReport, got {:?}", other),
        }
    }

    #[test]
    fn test_build_and_parse_rr() {
        let block = ReportBlock {
            ssrc: 0x11223344,
            highest_seq: 100,
            ..Default::default()
        };
        let buf = build_receiver_report(0xAABBCCDD, &[block], "test@host");

        let blocks = parse_rtcp(&buf);
        assert!(!blocks.is_empty());
        match &blocks[0] {
            RtcpBlock::ReceiverReport { ssrc } => {
                assert_eq!(*ssrc, 0xAABBCCDD);
            }
            other => panic!("Expected ReceiverReport, got {:?}", other),
        }
    }
}

#[cfg(test)]
#[path = "rtcp_tests.rs"]
mod report_tests;
