// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Report blocks in sender and receiver reports, and the parser's edges.

use super::*;

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn block(ssrc: u32) -> ReportBlock {
    ReportBlock {
        ssrc,
        fraction: 25,
        cumulative_lost: 7,
        highest_seq: 0x0001_0064,
        jitter: 12,
        lsr: 0x1234_5678,
        dlsr: 0x0001_8000,
    }
}

const SEND: RtpSendStats = RtpSendStats {
    packets_sent: 50,
    bytes_sent: 8000,
    ssrc: 0xAAAA,
    last_rtp_timestamp: 160 * 50,
};

#[test]
fn a_sender_report_carries_each_block_as_given() {
    let sr = build_sender_report(&SEND, &[block(0xBBBB)], "ost");
    // V=2, one report block, SR: 28 + 24 bytes, then the SDES.
    assert_eq!(sr[0], 0x81);
    assert_eq!(sr[1], 200);
    assert_eq!(u16::from_be_bytes([sr[2], sr[3]]), 12);
    let b = &sr[28..52];
    assert_eq!(word(b, 0), 0xBBBB);
    assert_eq!(b[4], 25);
    assert_eq!(&b[5..8], &[0, 0, 7]);
    // The extended highest: a cycle and 100.
    assert_eq!(word(b, 8), 0x0001_0064);
    assert_eq!(word(b, 12), 12);
    assert_eq!(word(b, 16), 0x1234_5678);
    assert_eq!(word(b, 20), 0x0001_8000);
    // The SDES chunk names us with our CNAME.
    let sdes = &sr[52..];
    assert_eq!(sdes[1], 202);
    assert_eq!(word(sdes, 4), 0xAAAA);
    assert_eq!(&sdes[8..13], &[1, 3, b'o', b's', b't']);
    assert_eq!(sdes.len() % 4, 0);
    match &parse_rtcp(&sr)[..] {
        [
            RtcpBlock::SenderReport {
                ssrc,
                rtp_timestamp,
                sender_packet_count,
                sender_octet_count,
                ..
            },
            RtcpBlock::Sdes,
        ] => {
            assert_eq!(*ssrc, 0xAAAA);
            assert_eq!(*rtp_timestamp, 8000);
            assert_eq!((*sender_packet_count, *sender_octet_count), (50, 8000));
        }
        other => panic!("{other:?}"),
    }
    // No blocks: a bare SR.
    let sr = build_sender_report(&SEND, &[], "ost");
    assert_eq!((sr[0], u16::from_be_bytes([sr[2], sr[3]])), (0x80, 6));
}

#[test]
fn a_receiver_report_carries_its_blocks() {
    let rr = build_receiver_report(0xCCCC, &[block(0xDDDD), block(0xEEEE)], "a-longer-cname");
    assert_eq!((rr[0], rr[1]), (0x82, 201));
    assert_eq!(u16::from_be_bytes([rr[2], rr[3]]), 13);
    assert_eq!(word(&rr, 4), 0xCCCC);
    assert_eq!(word(&rr, 8), 0xDDDD);
    assert_eq!(&rr[12..16], &[25, 0, 0, 7]);
    assert_eq!(word(&rr, 16), 0x0001_0064);
    assert_eq!(word(&rr, 24), 0x1234_5678);
    assert_eq!(word(&rr, 28), 0x0001_8000);
    assert_eq!(word(&rr, 32), 0xEEEE);
    assert!(matches!(
        parse_rtcp(&rr)[..],
        [RtcpBlock::ReceiverReport { ssrc: 0xCCCC }, RtcpBlock::Sdes]
    ));
    // Nothing received: no block.
    let rr = build_receiver_report(0xCCCC, &[], "x");
    assert_eq!((rr[0], u16::from_be_bytes([rr[2], rr[3]])), (0x80, 1));
}

#[test]
fn a_report_carries_at_most_31_blocks() {
    let many: Vec<ReportBlock> = (1..=40).map(block).collect();
    for p in [
        build_sender_report(&SEND, &many, "x"),
        build_receiver_report(1, &many, "x"),
    ] {
        assert_eq!(p[0] & 0x1f, 31);
        let words = usize::from(u16::from_be_bytes([p[2], p[3]]));
        let head = if p[1] == 200 { 28 } else { 8 };
        assert_eq!((words + 1) * 4, head + 31 * 24);
        // The SDES follows the last block.
        assert_eq!(p[head + 31 * 24 + 1], 202);
    }
}

#[test]
fn the_cumulative_count_is_24_bits() {
    let mut b = block(1);
    b.cumulative_lost = 0x0100_0007;
    let rr = build_receiver_report(1, &[b], "x");
    assert_eq!(&rr[12..16], &[25, 0, 0, 7]);
}

#[test]
fn the_parser_names_other_types_and_stops_at_a_cut_packet() {
    // An APP packet (204), then an SR cut short by its length.
    let mut data = vec![0x80, 204, 0, 1, 0, 0, 0, 1];
    data.extend_from_slice(&[0x80, 200, 0, 6, 0, 0, 0, 2]);
    let blocks = parse_rtcp(&data);
    assert!(matches!(blocks[..], [RtcpBlock::Unknown(204)]));
    // A short SR or RR (by its length field) is not read as one.
    let short_sr = [0x80, 200, 0, 1, 0, 0, 0, 2];
    assert!(matches!(
        parse_rtcp(&short_sr)[..],
        [RtcpBlock::Unknown(200)]
    ));
    let short_rr = [0x80, 201, 0, 0];
    assert!(matches!(
        parse_rtcp(&short_rr)[..],
        [RtcpBlock::Unknown(201)]
    ));
    assert!(parse_rtcp(&[0x80, 200]).is_empty());
    assert!(!is_rtcp_packet(&[0x80, 200, 0, 0]));
}

#[test]
fn rtcp_feedback_and_extended_reports_are_rtcp() {
    for pt in 200..=207u8 {
        assert!(is_rtcp_packet(&[0x80, pt, 0, 1, 0, 0, 0, 1]), "pt {pt}");
    }
    // RTP with the marker bit: payload type 96 is 0xE0 in byte 1.
    assert!(!is_rtcp_packet(&[0x80, 0xE0, 0, 1, 0, 0, 0, 1]));
    assert!(!is_rtcp_packet(&[0x80, 208, 0, 1, 0, 0, 0, 1]));
}
