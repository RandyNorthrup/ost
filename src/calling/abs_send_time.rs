// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The absolute send time RTP header extension
//! (http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time): a 24-bit
//! 6.18 fixed-point number of seconds (wrapping every 64 s) stamped on
//! each packet as it is sent. Teams' 1:1 calls run receive-side bandwidth
//! estimation on it (with REMB, see `recv_bwe` and `remb`), not
//! transport-wide congestion control: we stamp it on what we send and read
//! it off what we receive.

use std::time::Duration;

/// The extension's id in our offers (Teams uses 1 too; the transport-wide
/// sequence extension's is 3).
pub const EXTENSION_ID: u8 = 1;

/// The URI as Teams writes it (with backslashes).
pub const EXTENSION_URI: &str = r"http:\\www.webrtc.org\experiments\rtp-hdrext\abs-send-time";

/// Whether an `a=extmap` URI is this extension, in either slash style.
fn is_abs_send_time(uri: &str) -> bool {
    uri.trim()
        .replace('\\', "/")
        .eq_ignore_ascii_case("http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time")
}

/// The id an SDP gives the extension (the first `a=extmap` naming it).
pub fn offered_extension_id(sdp: &str) -> Option<u8> {
    offered_extension(sdp).map(|(id, _)| id)
}

/// The id and the URI as written (Teams writes backslashes, Chrome and
/// Teams web slashes; an answer echoes it exactly) of the extension an SDP
/// offers.
pub fn offered_extension(sdp: &str) -> Option<(u8, String)> {
    sdp.lines().find_map(|l| {
        let rest = l.trim_end().strip_prefix("a=extmap:")?;
        let (id, uri) = rest.split_once(' ')?;
        // (The uri may be followed by extension attributes.)
        let uri = uri.split_whitespace().next()?;
        if !is_abs_send_time(uri) {
            return None;
        }
        Some((id.split('/').next()?.parse().ok()?, uri.to_string()))
    })
}

/// Whether an SDP line is an `a=extmap` for this extension.
pub fn is_extmap_line(line: &str) -> bool {
    line.trim_end()
        .strip_prefix("a=extmap:")
        .and_then(|r| r.split_once(' '))
        .and_then(|(_, uri)| uri.split_whitespace().next())
        .is_some_and(is_abs_send_time)
}

/// Whether an SDP has `a=rtcp-fb:… goog-remb` (any payload type).
pub fn offers_remb(sdp: &str) -> bool {
    sdp.lines().any(|l| {
        l.trim_end()
            .strip_prefix("a=rtcp-fb:")
            .and_then(|r| r.split_once(' '))
            .is_some_and(|(_, fb)| fb.trim() == "goog-remb")
    })
}

/// The 24-bit timestamp for `elapsed` since any fixed point.
pub fn timestamp(elapsed: Duration) -> u32 {
    ((elapsed.as_nanos() << 18) / 1_000_000_000) as u32 & 0x00ff_ffff
}

/// The signed distance from timestamp `from` to `to` in seconds (they wrap
/// at 64 s, so the shorter way round).
pub fn delta_seconds(from: u32, to: u32) -> f64 {
    let d = (to.wrapping_sub(from) & 0x00ff_ffff) as i32;
    let d = if d >= 0x0080_0000 { d - 0x0100_0000 } else { d };
    f64::from(d) / 262_144.0
}

/// Add the extensions to an RTP packet that has none yet, in one one-byte
/// header (RFC 8285 4.2): the transport-wide sequence number (id, number)
/// and/or the absolute send time (id, timestamp). False (the packet
/// untouched) when there is nothing to add, an id doesn't fit the one-byte
/// form, both have the same id, or the packet already has extensions.
pub fn add_extensions(rtp: &mut Vec<u8>, twcc: Option<(u8, u16)>, abs: Option<(u8, u32)>) -> bool {
    let fits = |id: u8| (1..=14).contains(&id);
    if twcc.is_none() && abs.is_none()
        || twcc.is_some_and(|(id, _)| !fits(id))
        || abs.is_some_and(|(id, _)| !fits(id))
        || twcc.zip(abs).is_some_and(|((a, _), (b, _))| a == b)
        || rtp.len() < 12
        || rtp[0] & 0x10 != 0
    {
        return false;
    }
    let at = 12 + 4 * usize::from(rtp[0] & 0x0f);
    if rtp.len() < at {
        return false;
    }
    let mut body = Vec::with_capacity(8);
    if let Some((id, seq)) = twcc {
        body.push((id << 4) | 1);
        body.extend_from_slice(&seq.to_be_bytes());
    }
    if let Some((id, ts)) = abs {
        body.push((id << 4) | 2);
        body.extend_from_slice(&ts.to_be_bytes()[1..]);
    }
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let mut ext = vec![0xBE, 0xDE];
    ext.extend_from_slice(&((body.len() / 4) as u16).to_be_bytes());
    ext.extend_from_slice(&body);
    rtp[0] |= 0x10;
    rtp.splice(at..at, ext);
    true
}

/// The absolute send time with id `id` in an RTP packet (one-byte or
/// two-byte header extensions), if it has one.
pub fn read(rtp: &[u8], id: u8) -> Option<u32> {
    let b0 = *rtp.first()?;
    if b0 & 0x10 == 0 {
        return None;
    }
    let start = 12 + 4 * usize::from(b0 & 0x0f);
    let profile = u16::from_be_bytes([*rtp.get(start)?, *rtp.get(start + 1)?]);
    let words = usize::from(u16::from_be_bytes([
        *rtp.get(start + 2)?,
        *rtp.get(start + 3)?,
    ]));
    let ext = rtp.get(start + 4..start + 4 + words * 4)?;
    let mut i = 0;
    let three = |at: usize| -> Option<u32> {
        Some(u32::from_be_bytes([
            0,
            *ext.get(at)?,
            *ext.get(at + 1)?,
            *ext.get(at + 2)?,
        ]))
    };
    if profile == 0xBEDE {
        while i < ext.len() {
            let eid = ext[i] >> 4;
            let len = usize::from(ext[i] & 0x0f) + 1;
            if eid == 0 {
                i += 1;
                continue;
            }
            if eid == 15 {
                break;
            }
            if eid == id && len == 3 {
                return three(i + 1);
            }
            i += 1 + len;
        }
    } else if profile & 0xfff0 == 0x1000 {
        while i + 1 < ext.len() {
            let eid = ext[i];
            if eid == 0 {
                i += 1;
                continue;
            }
            let len = usize::from(ext[i + 1]);
            if eid == id && len == 3 {
                return three(i + 2);
            }
            i += 2 + len;
        }
    }
    None
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn rtp() -> Vec<u8> {
        let mut p = vec![0x80, 96, 0, 7, 0, 0, 0, 1, 0, 0, 0, 2];
        p.extend_from_slice(&[1, 2, 3, 4, 5]);
        p
    }

    #[test]
    fn timestamps_are_6_18_fixed_point_seconds() {
        assert_eq!(timestamp(Duration::from_secs(1)), 1 << 18);
        assert_eq!(timestamp(Duration::from_millis(500)), 1 << 17);
        // Wraps every 64 s.
        assert_eq!(timestamp(Duration::from_secs(64)), 0);
        assert_eq!(timestamp(Duration::from_millis(64_500)), 1 << 17);
        assert_eq!(timestamp(Duration::from_millis(63_999)) >> 18, 63);
    }

    #[test]
    fn deltas_wrap_the_short_way_round() {
        assert!((delta_seconds(0, 1 << 18) - 1.0).abs() < 1e-9);
        assert!((delta_seconds(1 << 18, 0) + 1.0).abs() < 1e-9);
        let near_end = 0x00ff_ffff - 1000;
        let d = delta_seconds(near_end, 1000);
        assert!((d - 2001.0 / 262_144.0).abs() < 1e-9, "{d}");
        assert!(delta_seconds(1000, near_end) < 0.0);
    }

    #[test]
    fn stamps_alone() {
        let mut p = rtp();
        let ts = 0x00ab_cdef;
        assert!(add_extensions(&mut p, None, Some((1, ts))));
        assert_eq!(p[0] & 0x10, 0x10);
        // Header, profile 0xBEDE, one word: id 1 len 3, the time, a pad.
        assert_eq!(&p[12..20], &[0xBE, 0xDE, 0, 1, 0x12, 0xab, 0xcd, 0xef]);
        assert_eq!(&p[20..], &[1, 2, 3, 4, 5]);
        assert_eq!(read(&p, 1), Some(ts));
        assert_eq!(read(&p, 2), None);
    }

    #[test]
    fn stamps_with_the_transport_wide_sequence_in_one_extension() {
        let mut p = rtp();
        assert!(add_extensions(
            &mut p,
            Some((3, 0x1234)),
            Some((1, 0x0001_0203))
        ));
        // 3 + 4 bytes of elements, padded to two words.
        assert_eq!(&p[12..16], &[0xBE, 0xDE, 0, 2]);
        assert_eq!(
            &p[16..24],
            &[0x31, 0x12, 0x34, 0x12, 0x01, 0x02, 0x03, 0x00]
        );
        assert_eq!(&p[24..], &[1, 2, 3, 4, 5]);
        assert_eq!(read(&p, 1), Some(0x0001_0203));
        assert_eq!(super::super::twcc::sequence_number(&p, 3), Some(0x1234));
    }

    #[test]
    fn refuses_what_does_not_fit() {
        let mut p = rtp();
        assert!(!add_extensions(&mut p, None, None));
        assert!(!add_extensions(&mut p, None, Some((15, 1))));
        assert!(!add_extensions(&mut p, None, Some((0, 1))));
        assert_eq!(p, rtp());
        assert!(add_extensions(&mut p, None, Some((1, 1))));
        // Already has extensions.
        assert!(!add_extensions(&mut p, None, Some((1, 2))));
    }

    #[test]
    fn refuses_two_elements_with_one_id() {
        let mut p = rtp();
        assert!(!add_extensions(&mut p, Some((3, 1)), Some((3, 2))));
        assert_eq!(p, rtp());
        assert!(add_extensions(&mut p, Some((3, 1)), Some((4, 2))));
    }

    #[test]
    fn reads_the_two_byte_form_and_skips_other_extensions() {
        let mut p = vec![0x90, 96, 0, 7, 0, 0, 0, 1, 0, 0, 0, 2];
        // Two-byte form: id 9 (2 bytes), then id 1 (3 bytes).
        p.extend_from_slice(&[0x10, 0x00, 0, 3, 9, 2, 0xaa, 0xbb, 1, 3, 1, 2, 3, 0]);
        p.extend_from_slice(&[9, 9]);
        assert_eq!(read(&p, 1), Some(0x010203));
        // One-byte form with a leading other extension and padding.
        let mut q = vec![0x90, 96, 0, 7, 0, 0, 0, 1, 0, 0, 0, 2];
        q.extend_from_slice(&[0xBE, 0xDE, 0, 2, 0x41, 1, 2, 0, 0x22, 4, 5, 6]);
        q.extend_from_slice(&[9]);
        assert_eq!(read(&q, 2), Some(0x040506));
        assert_eq!(read(&q, 4), None);
        assert_eq!(read(&rtp(), 1), None);
    }

    #[test]
    fn finds_teams_extmap_in_either_slash_style() {
        let teams = format!(
            "m=video 9 RTP/SAVP 107\r\na=extmap:1 {}\r\na=extmap:3 http:\\\\skype.com\\experiments\\rtp-hdrext\\fast_bandwidth_feedback#version_3\r\n",
            EXTENSION_URI
        );
        assert_eq!(offered_extension_id(&teams), Some(1));
        let plain = "a=extmap:6 http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time\r\n";
        assert_eq!(offered_extension_id(plain), Some(6));
        let directed =
            "a=extmap:6/sendrecv http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time\r\n";
        assert_eq!(offered_extension_id(directed), Some(6));
        assert_eq!(offered_extension_id("a=extmap:3 urn:other\r\n"), None);
    }

    #[test]
    fn keeps_the_uri_as_written() {
        let teams = format!("a=extmap:1 {EXTENSION_URI}\r\n");
        assert_eq!(
            offered_extension(&teams),
            Some((1, EXTENSION_URI.to_string()))
        );
        let chrome = "a=extmap:2 http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time\r\n";
        assert_eq!(
            offered_extension(chrome),
            Some((
                2,
                "http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time".to_string()
            ))
        );
        assert!(is_extmap_line(chrome.trim_end()));
        assert!(is_extmap_line(&teams));
        assert!(!is_extmap_line("a=extmap:3 urn:other"));
        assert!(!is_extmap_line("a=rtcp-fb:* goog-remb"));
    }

    #[test]
    fn finds_goog_remb() {
        assert!(offers_remb("a=rtcp-fb:* goog-remb\r\n"));
        assert!(offers_remb("a=rtcp-fb:107 goog-remb\r\n"));
        assert!(!offers_remb("a=rtcp-fb:* transport-cc\r\n"));
    }
}
