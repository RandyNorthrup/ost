// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The send side's estimate from transport-wide feedback.

use super::*;

/// A transport-wide feedback packet for `count` packets from `base`, with
/// its packet status `chunks` and receive `deltas` (1-byte, 250 µs each).
fn feedback(base: u16, count: u16, chunks: &[u16], deltas: &[u8]) -> Vec<u8> {
    let mut p = vec![0x8f, 205, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2];
    p.extend_from_slice(&base.to_be_bytes());
    p.extend_from_slice(&count.to_be_bytes());
    p.extend_from_slice(&[0, 0, 1, 7]);
    for c in chunks {
        p.extend_from_slice(&c.to_be_bytes());
    }
    p.extend_from_slice(deltas);
    while !p.len().is_multiple_of(4) {
        p.push(0);
    }
    let words = (p.len() / 4 - 1) as u16;
    p[2..4].copy_from_slice(&words.to_be_bytes());
    p
}

fn rtp() -> Vec<u8> {
    vec![0x80, 111, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0xAA, 0xBB]
}

/// Run-length and 1-bit chunks are read as Teams' receiver sends them.
#[test]
fn run_length_and_one_bit_chunks_are_read() {
    // Four received in a row (run-length, symbol 1).
    let fb = feedback_packets(&feedback(1, 4, &[(1 << 13) | 4], &[4, 4, 4, 4]));
    assert_eq!(
        fb,
        vec![vec![(1, 65_000), (2, 66_000), (3, 67_000), (4, 68_000)]]
    );
    // Received, lost, received (1-bit vector).
    let fb = feedback_packets(&feedback(10, 3, &[0x8000 | (1 << 13) | (1 << 11)], &[8, 8]));
    assert_eq!(fb, vec![vec![(10, 66_000), (12, 68_000)]]);
    // A run longer than the count stops at the count; a short packet, or
    // deltas missing, is nothing.
    assert_eq!(
        feedback_packets(&feedback(1, 2, &[(1 << 13) | 9], &[4, 4]))[0].len(),
        2
    );
    assert!(parse_feedback(&[0u8; 12]).is_none());
    assert!(feedback_packets(&feedback(1, 3, &[(1 << 13) | 3], &[])).is_empty());
}

/// Packets stamped and fed back give an estimate; feedback naming
/// nothing we sent gives none.
#[test]
fn feedback_on_what_was_sent_updates_the_estimate() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
        assert!(p.len() > rtp().len(), "the extension added");
    }
    let est = s
        .on_rtcp(
            &feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]),
            t0 + Duration::from_millis(50),
        )
        .expect("an estimate");
    assert!(est > 0.0);
    assert_eq!(
        s.on_rtcp(&feedback(5000, 2, &[(1 << 13) | 2], &[4, 4]), t0),
        None,
        "not ours"
    );
    // Old packets are forgotten as new ones go.
    let mut p = rtp();
    s.stamp(&mut p, t0 + HISTORY + Duration::from_secs(1));
    assert_eq!(s.history.len(), 1);
}

/// Both on one id: the sequence number goes on, abs-send-time does not
/// (one id never names two elements).
#[test]
fn one_id_for_both_stamps_transport_wide_only() {
    let mut s = SendSide::with(Some(3), Some(3), true);
    let mut p = rtp();
    s.stamp(&mut p, s.epoch + Duration::from_millis(500));
    assert_eq!(crate::calling::twcc::sequence_number(&p, 3), Some(1));
    assert_eq!(crate::calling::abs_send_time::read(&p, 3), None);
    assert_eq!(s.history.len(), 1);
}

/// abs-send-time alone: stamped on every packet, no sequence history.
#[test]
fn abs_send_time_is_stamped_without_transport_wide() {
    let mut s = SendSide::with(None, Some(1), true);
    let mut p = rtp();
    s.stamp(&mut p, s.epoch + Duration::from_millis(500));
    assert_eq!(
        crate::calling::abs_send_time::read(&p, 1),
        Some(1 << 17),
        "half a second after the epoch"
    );
    assert_eq!(super::super::twcc::sequence_number(&p, 3), None);
    assert!(s.history.is_empty());
    // The payload is where it was after the extension.
    assert_eq!(&p[p.len() - 2..], &[0xAA, 0xBB]);
    // No transport-wide feedback expected: nothing to estimate from yet.
    assert_eq!(s.bps(), 0);
}

/// Both extensions in one header: the sequence number still feeds the
/// feedback matching, the send time ticks on.
#[test]
fn abs_send_time_and_transport_wide_share_one_header() {
    let mut s = SendSide::with(Some(5), Some(2), false);
    let epoch = s.epoch;
    let (mut a, mut b) = (rtp(), rtp());
    s.stamp(&mut a, epoch + Duration::from_millis(10));
    s.stamp(&mut b, epoch + Duration::from_millis(20));
    for (p, n) in [(&a, 1u16), (&b, 2)] {
        assert_eq!(super::super::twcc::sequence_number(p, 5), Some(n));
        assert_eq!(p[0] & 0x10, 0x10);
        assert_eq!(&p[12..14], &[0xBE, 0xDE]);
    }
    let (ta, tb) = (
        crate::calling::abs_send_time::read(&a, 2).unwrap(),
        crate::calling::abs_send_time::read(&b, 2).unwrap(),
    );
    assert!(tb > ta);
    assert_eq!(s.history.len(), 2);
}

/// A packet the pacer held is stamped when it goes out, not when it was
/// queued: the stamp is the time given at the send.
#[test]
fn abs_send_time_is_the_time_of_the_stamp() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    let epoch = s.epoch;
    let (mut early, mut late) = (rtp(), rtp());
    s.stamp(&mut early, epoch + Duration::from_millis(100));
    s.stamp(&mut late, epoch + Duration::from_millis(300));
    let read = |p: &[u8]| crate::calling::abs_send_time::read(p, 1).unwrap();
    // 200 ms apart, in 1/2^18 s.
    let gap = f64::from(read(&late) - read(&early)) / 262_144.0;
    assert!((gap - 0.2).abs() < 1e-4, "{gap}");
}

/// REMB from the peer bounds the estimate (without transport-wide
/// feedback); it follows each new one, and the last one stands until the
/// next (no REMB is not "no limit").
#[test]
fn the_peers_remb_is_the_estimate() {
    let mut s = SendSide::with(None, Some(1), true);
    let t0 = Instant::now();
    let est = s
        .on_rtcp(&crate::calling::remb::build(5, 800_000, &[9]), t0)
        .expect("an estimate");
    assert!((est - 800_000.0).abs() < 8.0, "{est}");
    let est = s
        .on_rtcp(
            &crate::calling::remb::build(5, 2_000_000, &[9]),
            t0 + Duration::from_secs(1),
        )
        .unwrap();
    assert!((est - 2_000_000.0).abs() < 16.0);
    // Never under the floor, nor over the ceiling.
    let est = s
        .on_rtcp(
            &crate::calling::remb::build(5, 1_000, &[9]),
            t0 + Duration::from_secs(2),
        )
        .unwrap();
    assert_eq!(est, MIN_BPS);
    let est = s
        .on_rtcp(
            &crate::calling::remb::build(5, 40_000_000, &[9]),
            t0 + Duration::from_secs(3),
        )
        .unwrap();
    assert_eq!(est, MAX_BPS);
    assert!(s.estimate_at(t0 + Duration::from_secs(5)).is_some());
    // The last one still bounds it a minute on: a congested link must not
    // go back to full rate because the REMBs stopped.
    assert_eq!(s.estimate_at(t0 + Duration::from_secs(60)), Some(MAX_BPS));
    s.on_rtcp(
        &crate::calling::remb::build(5, 300_000, &[9]),
        t0 + Duration::from_secs(4),
    );
    let late = s.estimate_at(t0 + Duration::from_secs(600)).unwrap();
    assert!((late - 300_000.0).abs() < 8.0, "{late}");
    assert!(s.bps() > 0);
}

/// With transport-wide feedback too, the lower of the two counts, and a
/// REMB stays a bound until the next one replaces it.
#[test]
fn remb_bounds_the_transport_wide_estimate() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    let t0 = Instant::now();
    // Nothing yet but the start rate.
    assert_eq!(s.estimate_at(t0), Some(START_BPS));
    let est = s
        .on_rtcp(&crate::calling::remb::build(5, 300_000, &[9]), t0)
        .unwrap();
    assert!((est - 300_000.0).abs() < 8.0, "{est}");
    assert!((s.bps() as f64 - 300_000.0).abs() < 8.0);
    // A REMB above the transport-wide estimate changes nothing.
    let est = s
        .on_rtcp(
            &crate::calling::remb::build(5, 3_000_000, &[9]),
            t0 + Duration::from_secs(1),
        )
        .unwrap();
    assert_eq!(est, START_BPS);
    // No newer one for a long time: the last still bounds it.
    s.on_rtcp(
        &crate::calling::remb::build(5, 300_000, &[9]),
        t0 + Duration::from_secs(2),
    );
    let later = s.estimate_at(t0 + Duration::from_secs(120)).unwrap();
    assert!((later - 300_000.0).abs() < 8.0, "{later}");
}

/// Without REMB negotiated, a REMB (or a report) is not an estimate: the
/// call keeps its own rate.
#[test]
fn remb_is_ignored_when_not_negotiated() {
    let mut s = SendSide::with(None, None, false);
    assert_eq!(
        s.on_rtcp(
            &crate::calling::remb::build(5, 800_000, &[9]),
            Instant::now()
        ),
        None
    );
    // ... and with transport-wide feedback only, it leaves that alone.
    let mut s = SendSide::new(5);
    assert_eq!(
        s.on_rtcp(
            &crate::calling::remb::build(5, 100_000, &[9]),
            Instant::now()
        ),
        None
    );
    assert_eq!(s.estimate_at(Instant::now()), Some(START_BPS));
}

fn report(fraction: u8) -> Vec<u8> {
    let mut rr = vec![0x81, 201, 0, 7, 0, 0, 0, 1];
    rr.extend_from_slice(&9u32.to_be_bytes());
    rr.push(fraction);
    rr.extend_from_slice(&[0; 19]);
    rr
}

/// The peer's receiver reports, in a call without transport-wide
/// feedback: heavy loss cuts, a clean link lets it grow back; without
/// REMB or loss there's no estimate at all.
#[test]
fn loss_in_receiver_reports_caps_the_estimate() {
    let mut s = SendSide::with(None, Some(1), true);
    let t0 = Instant::now();
    assert_eq!(s.on_rtcp(&report(0), t0), None);
    assert_eq!(s.bps(), 0, "no loss, nothing known");
    // 30 % lost, nothing else known: from the start rate.
    let est = s.on_rtcp(&report(77), t0 + Duration::from_secs(1)).unwrap();
    assert!(
        (est - START_BPS * (1.0 - 0.5 * 77.0 / 256.0)).abs() < 1.0,
        "{est}"
    );
    // With a REMB higher than the cap, the cap holds.
    let est = s
        .on_rtcp(
            &crate::calling::remb::build(5, 3_000_000, &[9]),
            t0 + Duration::from_secs(2),
        )
        .unwrap();
    assert!(est < START_BPS, "{est}");
    // A clean link: it grows 5 % a report.
    let more = s.on_rtcp(&report(0), t0 + Duration::from_secs(3)).unwrap();
    assert!(more > est);
    // Reports closer than 900 ms count once.
    let same = s
        .on_rtcp(&report(0), t0 + Duration::from_millis(3100))
        .unwrap();
    assert_eq!(same, more);
}

/// A receiver report with a block per `(ssrc, fraction lost)`.
fn report_of(blocks: &[(u32, u8)]) -> Vec<u8> {
    let mut rr = vec![
        0x80 | blocks.len() as u8,
        201,
        0,
        (1 + 6 * blocks.len()) as u8,
    ];
    rr.extend_from_slice(&0x77u32.to_be_bytes());
    for (ssrc, fraction) in blocks {
        rr.extend_from_slice(&ssrc.to_be_bytes());
        rr.push(*fraction);
        rr.extend_from_slice(&[0; 19]);
    }
    rr
}

/// Audio's block (0 % lost) before or after video's (20 %), in one report
/// or in two within the gate: the video's loss counts, and the blocks of
/// streams that are not ours don't.
#[test]
fn the_worst_loss_on_our_streams_caps_the_estimate() {
    const AUDIO: u32 = 10;
    const VIDEO: u32 = 11;
    let cut = START_BPS * (1.0 - 0.5 * 51.0 / 256.0);
    let blocks: [&[(u32, u8)]; 2] = [&[(AUDIO, 0), (VIDEO, 51)], &[(VIDEO, 51), (AUDIO, 0)]];
    for order in blocks {
        let mut s = SendSide::with(None, Some(1), true);
        s.set_ssrcs(&[AUDIO, VIDEO]);
        let est = s.on_rtcp(&report_of(order), Instant::now()).unwrap();
        assert!((est - cut).abs() < 1.0, "{order:?}: {est}");
    }
    // Two reports a little apart (audio's first): the loss from the second
    // is kept for the cap's next turn.
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[AUDIO, VIDEO]);
    let t0 = Instant::now();
    assert_eq!(s.on_rtcp(&report_of(&[(AUDIO, 0)]), t0), None);
    s.on_rtcp(&report_of(&[(VIDEO, 51)]), t0 + Duration::from_millis(100));
    let est = s
        .on_rtcp(&report_of(&[(AUDIO, 0)]), t0 + Duration::from_secs(1))
        .unwrap();
    assert!((est - cut).abs() < 1.0, "{est}");
    // The other way round: video first.
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[AUDIO, VIDEO]);
    let est = s.on_rtcp(&report_of(&[(VIDEO, 51)]), t0).unwrap();
    assert!((est - cut).abs() < 1.0, "{est}");
    s.on_rtcp(&report_of(&[(AUDIO, 0)]), t0 + Duration::from_millis(100));
    // A block about someone else's stream (the peer's own video, say).
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[AUDIO, VIDEO]);
    assert_eq!(s.on_rtcp(&report_of(&[(99, 200)]), t0), None);
    assert_eq!(s.bps(), 0);
}

/// An abs-send-time id the one-byte form can't hold must not take the
/// transport-wide sequence with it.
#[test]
fn transport_wide_is_stamped_when_abs_send_time_does_not_fit() {
    let mut s = SendSide::with(Some(3), Some(15), true);
    let epoch = s.epoch;
    let (mut a, mut b) = (rtp(), rtp());
    s.stamp(&mut a, epoch + Duration::from_millis(10));
    s.stamp(&mut b, epoch + Duration::from_millis(20));
    assert_eq!(super::super::twcc::sequence_number(&a, 3), Some(1));
    assert_eq!(super::super::twcc::sequence_number(&b, 3), Some(2));
    assert_eq!(s.history.len(), 2);
}

/// A packet that can't be stamped (it has extensions already) doesn't use
/// up a sequence number.
#[test]
fn the_sequence_advances_with_stamped_packets_only() {
    let mut s = SendSide::new(3);
    let t0 = Instant::now();
    let mut taken = rtp();
    taken[0] |= 0x10;
    s.stamp(&mut taken, t0);
    let mut p = rtp();
    s.stamp(&mut p, t0);
    assert_eq!(super::super::twcc::sequence_number(&p, 3), Some(1));
}

/// With transport-wide feedback the loss it reports counts, not the
/// receiver reports' (the same packets, counted twice).
#[test]
fn receiver_reports_do_not_cut_a_call_with_transport_wide_feedback() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    let t0 = Instant::now();
    assert_eq!(s.on_rtcp(&report(200), t0), None);
    assert_eq!(s.estimate_at(t0), Some(START_BPS));
}
