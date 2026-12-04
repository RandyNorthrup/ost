//! Report blocks in sender and receiver reports, and the parser's edges.

use super::*;

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn received() -> RtpRecvStats {
    RtpRecvStats {
        packets_received: 90,
        highest_seq: 100,
        jitter: 12,
        last_sr_ntp: 0x1234_5678,
        last_sr_recv_time: Some(std::time::Instant::now() - std::time::Duration::from_millis(1500)),
        packets_lost: 0x0100_0007,
        expected_prior: 0,
        received_prior: 0,
        ..Default::default()
    }
}

#[test]
fn a_sender_report_reports_on_the_peer_once_it_sent_something() {
    let send = RtpSendStats {
        packets_sent: 50,
        bytes_sent: 8000,
        ssrc: 0xAAAA,
        last_rtp_timestamp: 160 * 50,
    };
    let sr = build_sender_report(&send, &received(), 0xBBBB, "ost");
    // V=2, one report block, SR: 28 + 24 bytes, then the SDES.
    assert_eq!(sr[0], 0x81);
    assert_eq!(sr[1], 200);
    assert_eq!(u16::from_be_bytes([sr[2], sr[3]]), 12);
    let block = &sr[28..52];
    assert_eq!(word(block, 0), 0xBBBB);
    // 100 expected, 90 received: 10 % lost of 256.
    assert_eq!(block[4], 25);
    // The cumulative count is 24 bits.
    assert_eq!(&block[5..8], &[0, 0, 7]);
    assert_eq!(word(block, 8), 100);
    assert_eq!(word(block, 12), 12);
    assert_eq!(word(block, 16), 0x1234_5678);
    // 1.5 s since that report, in 1/65536 s.
    let dlsr = word(block, 20);
    assert!((0x1_8000..0x1_9000).contains(&dlsr), "{dlsr:#x}");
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
    // Nothing expected: no loss to report.
    let mut none = received();
    none.highest_seq = 0;
    let sr = build_sender_report(&send, &none, 0xBBBB, "ost");
    assert_eq!(sr[28 + 4], 0);
}

#[test]
fn a_receiver_report_carries_its_block_and_delay() {
    let rr = build_receiver_report(0xCCCC, &received(), 0xDDDD, "a-longer-cname");
    assert_eq!((rr[0], rr[1]), (0x81, 201));
    assert_eq!(u16::from_be_bytes([rr[2], rr[3]]), 7);
    assert_eq!(word(&rr, 4), 0xCCCC);
    assert_eq!(word(&rr, 8), 0xDDDD);
    assert_eq!(&rr[12..16], &[0, 0, 0, 7]);
    assert_eq!(word(&rr, 16), 100);
    assert_eq!(word(&rr, 24), 0x1234_5678);
    assert!(word(&rr, 28) >= 0x1_8000);
    // No SR seen yet: no delay.
    let mut fresh = received();
    fresh.last_sr_recv_time = None;
    let rr = build_receiver_report(0xCCCC, &fresh, 0xDDDD, "x");
    assert_eq!(word(&rr, 28), 0);
    // Nothing received: no block.
    let rr = build_receiver_report(0xCCCC, &RtpRecvStats::default(), 0xDDDD, "x");
    assert_eq!(rr[0], 0x80);
    assert!(matches!(
        parse_rtcp(&rr)[..],
        [RtcpBlock::ReceiverReport { ssrc: 0xCCCC }, RtcpBlock::Sdes]
    ));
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
