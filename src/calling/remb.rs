// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Receiver Estimated Maximum Bitrate (draft-alvestrand-rmcat-remb-03):
//! RTCP PSFB (payload type 206) with FMT 15, the `REMB` identifier, the
//! bitrate as a 6-bit exponent and 18-bit mantissa, and the SSRCs it is
//! for. In a 1:1 call Teams reads ours to size the camera it sends us and
//! sends its own for what we send.

const PT_PSFB: u8 = 206;
const FMT_REMB: u8 = 15;

/// One REMB: the receiver's estimate (bit/s) and the streams it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remb {
    pub sender_ssrc: u32,
    pub bitrate_bps: u64,
    pub ssrcs: Vec<u32>,
}

/// The exponent and mantissa a bitrate is sent as (rounded down).
fn encode_bitrate(bps: u64) -> (u8, u32) {
    let mut exp = 0u8;
    let mut mantissa = bps;
    while mantissa >= 1 << 18 {
        mantissa >>= 1;
        exp += 1;
    }
    (exp, mantissa as u32)
}

/// A REMB packet (at most 255 SSRCs are named).
pub fn build(sender_ssrc: u32, bitrate_bps: u64, ssrcs: &[u32]) -> Vec<u8> {
    let ssrcs = &ssrcs[..ssrcs.len().min(255)];
    let (exp, mantissa) = encode_bitrate(bitrate_bps);
    let words = 4 + ssrcs.len();
    let mut p = Vec::with_capacity(4 * (words + 1));
    p.push(0x80 | FMT_REMB);
    p.push(PT_PSFB);
    p.extend_from_slice(&(words as u16).to_be_bytes());
    p.extend_from_slice(&sender_ssrc.to_be_bytes());
    p.extend_from_slice(&0u32.to_be_bytes());
    p.extend_from_slice(b"REMB");
    p.push(ssrcs.len() as u8);
    p.push((exp << 2) | (mantissa >> 16) as u8);
    p.extend_from_slice(&(mantissa as u16).to_be_bytes());
    for s in ssrcs {
        p.extend_from_slice(&s.to_be_bytes());
    }
    p
}

/// Each REMB in a (decrypted) compound RTCP packet.
pub fn parse(rtcp: &[u8]) -> Vec<Remb> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 4 <= rtcp.len() {
        let fmt = rtcp[at] & 0x1f;
        let pt = rtcp[at + 1];
        let len = (usize::from(u16::from_be_bytes([rtcp[at + 2], rtcp[at + 3]])) + 1) * 4;
        if at + len > rtcp.len() {
            break;
        }
        let p = &rtcp[at..at + len];
        at += len;
        if pt != PT_PSFB || fmt != FMT_REMB || p.len() < 20 || &p[12..16] != b"REMB" {
            continue;
        }
        let count = usize::from(p[16]);
        let exp = u32::from(p[17] >> 2);
        let mantissa =
            (u64::from(p[17] & 0x03) << 16) | u64::from(u16::from_be_bytes([p[18], p[19]]));
        let Some(list) = p.get(20..20 + 4 * count) else {
            continue;
        };
        out.push(Remb {
            sender_ssrc: u32::from_be_bytes([p[4], p[5], p[6], p[7]]),
            // (A shift that overflows is a nonsense rate: saturate.)
            bitrate_bps: if mantissa == 0 {
                0
            } else if exp > mantissa.leading_zeros() {
                u64::MAX
            } else {
                mantissa << exp
            },
            ssrcs: list
                .chunks_exact(4)
                .map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
                .collect(),
        });
    }
    out
}

/// The fraction lost (0.0-1.0) in each report block of the sender and
/// receiver reports of a compound RTCP packet, with the SSRC reported on.
pub fn report_losses(rtcp: &[u8]) -> Vec<(u32, f64)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at + 4 <= rtcp.len() {
        let count = usize::from(rtcp[at] & 0x1f);
        let pt = rtcp[at + 1];
        let len = (usize::from(u16::from_be_bytes([rtcp[at + 2], rtcp[at + 3]])) + 1) * 4;
        if at + len > rtcp.len() {
            break;
        }
        let p = &rtcp[at..at + len];
        at += len;
        // SR: 8 bytes of header and SSRC + 20 of sender info; RR: 8.
        let first = match pt {
            200 => 28,
            201 => 8,
            _ => continue,
        };
        for i in 0..count {
            let Some(b) = p.get(first + 24 * i..first + 24 * i + 24) else {
                break;
            };
            out.push((
                u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
                f64::from(b[4]) / 256.0,
            ));
        }
    }
    out
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn builds_the_packet_as_the_draft_lays_it_out() {
        // 1 Mbit/s: exponent 2, mantissa 250000 (0x3D090).
        let p = build(0x01020304, 1_000_000, &[0xAABBCCDD]);
        assert_eq!(
            p,
            vec![
                0x8F,
                206,
                0,
                5, // V=2 FMT=15 PT=206, 5 words after the first
                1,
                2,
                3,
                4, // sender
                0,
                0,
                0,
                0, // media source (unused)
                b'R',
                b'E',
                b'M',
                b'B', //
                1,
                (2 << 2) | 0x03,
                0xD0,
                0x90, // 1 SSRC, exp 2, mantissa
                0xAA,
                0xBB,
                0xCC,
                0xDD,
            ]
        );
    }

    #[test]
    fn round_trips_within_the_mantissa_precision() {
        for bps in [
            0u64, 1, 30_000, 262_143, 262_144, 1_000_000, 2_500_000, 40_000_000,
        ] {
            let p = build(7, bps, &[11, 22]);
            let r = parse(&p);
            assert_eq!(r.len(), 1);
            assert_eq!(r[0].sender_ssrc, 7);
            assert_eq!(r[0].ssrcs, vec![11, 22]);
            assert!(r[0].bitrate_bps <= bps);
            // Rounded down by under 1/2^17 of itself.
            assert!(
                bps - r[0].bitrate_bps <= bps >> 17,
                "{bps} -> {}",
                r[0].bitrate_bps
            );
        }
    }

    #[test]
    fn parses_a_remb_after_other_packets_in_a_compound() {
        let mut c = vec![0x80, 201, 0, 1, 0, 0, 0, 9]; // empty receiver report
        c.extend(build(5, 800_000, &[1]));
        let r = parse(&c);
        assert_eq!(r.len(), 1);
        assert!((r[0].bitrate_bps as i64 - 800_000).abs() < 8);
        // A truncated or foreign packet is ignored.
        assert!(parse(&c[..c.len() - 2]).is_empty());
        assert!(parse(&[0x81, 206, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2]).is_empty());
        // FMT 15 of PSFB but another identifier is no REMB.
        let mut other = build(5, 800_000, &[1]);
        other[15] = b'X';
        assert_eq!(&other[12..16], b"REMX");
        assert!(parse(&other).is_empty());
    }

    #[test]
    fn a_rate_beyond_64_bits_saturates() {
        let mut p = build(5, 800_000, &[1]);
        // Exponent 47 on a 17-bit mantissa wraps a plain shift to 0.
        p[17] = (47 << 2) | 0x02;
        p[18] = 0;
        p[19] = 0;
        assert_eq!(parse(&p)[0].bitrate_bps, u64::MAX);
        // The largest one that fits is exact.
        p[17] = (46 << 2) | 0x03;
        p[18] = 0xff;
        p[19] = 0xff;
        assert_eq!(parse(&p)[0].bitrate_bps, 0x3ffff << 46);
    }

    #[test]
    fn a_count_beyond_the_packet_is_dropped() {
        let mut p = build(5, 800_000, &[1]);
        p[16] = 3;
        assert!(parse(&p).is_empty());
    }

    #[test]
    fn reads_loss_from_report_blocks() {
        let block = |ssrc: u32, fraction: u8| {
            let mut b = ssrc.to_be_bytes().to_vec();
            b.push(fraction);
            b.extend_from_slice(&[0; 19]);
            b
        };
        let mut rr = vec![0x81, 201, 0, 7, 0, 0, 0, 1];
        rr.extend(block(42, 64));
        let mut sr = vec![0x81, 200, 0, 12];
        sr.extend_from_slice(&[0; 24]);
        sr.extend(block(43, 128));
        let mut all = sr;
        all.extend(rr);
        assert_eq!(report_losses(&all), vec![(43, 0.5), (42, 0.25)]);
        assert!(report_losses(&[0x80, 201, 0, 1, 0, 0, 0, 1]).is_empty());
    }
}
