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

/// A call's own estimate: the start rate until feedback comes, then what
/// the feedback says; settled SETTLE after the first.
#[test]
fn a_calls_estimate_settles_after_its_first_feedback() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    assert_eq!(s.bps(), START_BPS as u64);
    assert!(!s.settled(t0 + SETTLE * 2), "no feedback yet");
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
    }
    let at = t0 + Duration::from_millis(50);
    let est = s
        .on_rtcp(&feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at)
        .expect("an estimate");
    assert_eq!(s.bps(), est as u64);
    assert!(!s.settled(at + SETTLE / 2));
    assert!(s.settled(at + SETTLE));
}

/// Feedback that reports only losses cuts the estimate the senders read
/// at once, not only at the next packet that arrived.
#[test]
fn feedback_of_losses_only_cuts_the_estimate_at_once() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..24u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
    }
    let at = t0 + Duration::from_millis(300);
    s.on_rtcp(&feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at)
        .expect("an estimate");
    let before = s.bps();
    // The next 20 all lost: no packet to match, the loss controller cuts.
    assert_eq!(
        s.on_rtcp(&feedback(5, 20, &[20], &[]), at + Duration::from_secs(2)),
        None
    );
    assert!(s.bps() < before * 3 / 4, "{} after {before}", s.bps());
    assert_eq!(
        s.estimate(at + Duration::from_secs(2)).map(|e| e.0),
        Some(s.bps())
    );
    // And the `send estimate` line says so.
    assert_eq!(s.logged.map(|(b, _)| b as u64), Some(s.bps()));
}

/// A peer that agreed to transport-wide feedback but sends none: SETTLE
/// after the first packet the call has no estimate; feedback brings it
/// back.
#[test]
fn an_estimate_without_feedback_is_none() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    assert_eq!(
        s.estimate(t0 + SETTLE * 2),
        Some((START_BPS as u64, false)),
        "nothing sent yet"
    );
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
    }
    assert_eq!(s.estimate(t0 + SETTLE / 2), Some((START_BPS as u64, false)));
    assert_eq!(s.estimate(t0 + SETTLE), None);
    let at = t0 + SETTLE * 2;
    let est = s
        .on_rtcp(&feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at)
        .expect("an estimate");
    assert_eq!(s.estimate(at), Some((est as u64, false)));
    assert_eq!(s.estimate(at + SETTLE), Some((est as u64, true)));
}

/// A REMB holds (a 1:1 sender may follow it below its own rate) once it
/// has bounded the estimate without rising for REMB_STEADY of our sending
/// at least REMB_PUSH of it, and only while it bounds it: next to
/// transport-wide feedback still at its start rate, a higher REMB says
/// nothing about the link.
#[test]
fn a_remb_holds_while_it_bounds_the_estimate_and_doesnt_rise() {
    let remb = |bps| crate::calling::remb::build(5, bps, &[9]);
    let secs = |s: f64| Duration::from_secs_f64(s);
    let t0 = Instant::now();
    let mut seq = 0u16;
    // Sending over [from, to): a 1000-byte packet every `every` ms.
    let mut send = |s: &mut SendSide, from: f64, to: f64, every: u64| {
        let mut t = secs(from);
        while t < secs(to) {
            let mut p = crate::calling::rtp::encode(96, seq, 0, 1, &[0; 988]);
            seq = seq.wrapping_add(1);
            s.stamp(&mut p, t0 + t);
            t += Duration::from_millis(every);
        }
    };
    let mut s = SendSide::with(None, Some(1), true);
    // 800 kbit/s from a second before the REMB.
    send(&mut s, 0.0, 1.0, 10);
    s.on_rtcp(&remb(500_000), t0 + secs(1.0));
    send(&mut s, 1.0, 4.0, 10);
    assert!(!s.remb_holds(t0 + secs(1.0) + REMB_STEADY - Duration::from_millis(1)));
    assert!(s.remb_holds(t0 + secs(4.0)));
    // A rise past REMB_RISE starts over; one under it doesn't.
    s.on_rtcp(&remb(540_000), t0 + secs(4.0));
    assert!(s.remb_holds(t0 + secs(4.0)), "under REMB_RISE");
    s.on_rtcp(&remb(620_000), t0 + secs(4.0));
    send(&mut s, 4.0, 7.0, 10);
    assert!(!s.remb_holds(t0 + secs(4.0) + REMB_STEADY - Duration::from_millis(1)));
    assert!(s.remb_holds(t0 + secs(7.0)));
    // Sending under REMB_PUSH of it (400 kbit/s): it doesn't, and 3 s of
    // pushing again count from the start.
    send(&mut s, 7.0, 9.0, 20);
    assert!(!s.remb_holds(t0 + secs(9.0)));
    send(&mut s, 9.0, 13.0, 10);
    assert!(!s.remb_holds(t0 + secs(12.0)));
    assert!(s.remb_holds(t0 + secs(13.0)));
    // With transport-wide feedback at its start rate (600 kbit/s), a REMB
    // above it doesn't bound the estimate.
    let mut s = SendSide::with(Some(3), Some(1), true);
    s.twcc_heard = true;
    s.on_rtcp(&remb(700_000), t0);
    send(&mut s, 0.0, 6.0, 10);
    assert!(!s.remb_holds(t0 + secs(6.0)));
    s.on_rtcp(&remb(500_000), t0 + secs(6.0));
    assert!(s.remb_holds(t0 + secs(6.0)));
}

/// Four packets sent and reported on, then the same report 10,000 times
/// more: each packet counts once, for its arrival and its loss alike, and
/// the estimate doesn't move.
#[test]
fn a_report_repeated_counts_each_packet_once() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..4u64 {
        s.stamp(&mut rtp(), t0 + Duration::from_millis(i * 10));
    }
    let report = feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]);
    let at = t0 + Duration::from_millis(50);
    s.on_rtcp(&report, at).expect("an estimate");
    let before = s.bps();
    assert_eq!(s.estimator.acked.len(), 4);
    for i in 0..10_000u64 {
        assert_eq!(s.on_rtcp(&report, at + Duration::from_micros(i)), None);
    }
    assert_eq!(s.estimator.acked.len(), 4);
    assert_eq!(s.estimator.lost_window, (4, 4));
    assert_eq!(s.bps(), before);
}

/// Two of four packets reported lost, then reported again as arrived:
/// their arrivals count (once), their loss as the first report had it.
#[test]
fn a_packet_reported_lost_then_arrived_counts_once() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..4u64 {
        s.stamp(&mut rtp(), t0 + Duration::from_millis(i * 10));
    }
    let at = t0 + Duration::from_millis(50);
    // Two arrived (run-length, symbol 1), two not (symbol 0).
    s.on_rtcp(&feedback(1, 4, &[(1 << 13) | 2, 2], &[40, 40]), at)
        .expect("an estimate");
    assert_eq!(s.estimator.acked.len(), 2);
    s.on_rtcp(
        &feedback(3, 2, &[(1 << 13) | 2], &[4, 4]),
        at + Duration::from_millis(20),
    )
    .expect("an estimate");
    assert_eq!(s.estimator.acked.len(), 4);
    s.on_rtcp(
        &feedback(3, 2, &[(1 << 13) | 2], &[4, 4]),
        at + Duration::from_millis(40),
    );
    assert_eq!(s.estimator.acked.len(), 4);
    assert_eq!(s.estimator.lost_window, (2, 4));
}

/// Arrivals the peer reports running backwards (so the one-second span of
/// arrivals is never passed) for 60 s of sending: the window still keeps
/// only what was sent within the send history.
#[test]
fn arrivals_running_backwards_keep_the_window_bounded() {
    let mut e = Estimator::new(START_BPS);
    let t0 = Instant::now();
    for i in 0..6_000u64 {
        let sent = t0 + Duration::from_millis(i * 10);
        e.update(
            &[PacketResult {
                send: sent,
                size: 1200,
                arrival_us: 1_000_000_000 - i as i64 * 1000,
            }],
            sent,
        );
    }
    let kept = (HISTORY.as_millis() / 10) as usize + 1;
    assert_eq!(e.acked.len(), kept);
}

/// Sixty reports in one compound, each claiming 65,535 packets (half with
/// statuses that read: all lost in run-lengths; half without): none is
/// read and loss visits nothing. A real report on the hundred sent, sixty
/// times over, visits each of them once; sixty in one compound are read up
/// to the hundred in all. (Work counted, not timed.)
#[test]
fn reports_claiming_more_than_was_sent_cost_no_work() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..100u64 {
        s.stamp(&mut rtp(), t0 + Duration::from_millis(i * 10));
    }
    let mut compound = Vec::new();
    for i in 0..60 {
        if i % 2 == 0 {
            let mut chunks = vec![8191u16; 8];
            chunks.push(7);
            compound.extend(feedback(1, u16::MAX, &chunks, &[]));
        } else {
            compound.extend(feedback(1, u16::MAX, &[(1 << 13) | 8191], &[]));
        }
    }
    let at = t0 + Duration::from_secs(1);
    PARSED.with(|n| n.set(0));
    VISITED.with(|v| v.set(0));
    assert_eq!(s.on_rtcp(&compound, at), None);
    assert_eq!(PARSED.with(std::cell::Cell::get), 0);
    assert_eq!(VISITED.with(std::cell::Cell::get), 0);
    assert_eq!(s.estimator.lost_window, (0, 0));
    let all = feedback(1, 100, &[100], &[]);
    for i in 0..60u64 {
        s.on_rtcp(&all, at + Duration::from_millis(i));
    }
    assert_eq!(VISITED.with(std::cell::Cell::get), 100);
    // Sixty real-sized reports in one compound: read up to the hundred
    // sent, in all.
    PARSED.with(|n| n.set(0));
    s.on_rtcp(&all.repeat(60), at + Duration::from_millis(100));
    assert_eq!(PARSED.with(std::cell::Cell::get), 100);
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
    // No transport-wide feedback expected: the start rate until a REMB or a
    // report, and no estimate once SETTLE has passed without either.
    assert_eq!(s.bps(), START_BPS as u64);
    let first = s.epoch + Duration::from_millis(500);
    assert!(s.estimate(first + SETTLE / 2).is_some());
    assert_eq!(s.estimate(first + SETTLE), None);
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
    // The last one still bounds it a minute on: a congested link must not
    // go back to full rate because the REMBs stopped.
    assert_eq!(s.estimate_bps(), MAX_BPS);
    s.on_rtcp(
        &crate::calling::remb::build(5, 300_000, &[9]),
        t0 + Duration::from_secs(4),
    );
    let late = s.estimate_bps();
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
    assert_eq!(s.estimate_bps(), START_BPS);
    // (Transport-wide feedback has come, at the start rate.)
    s.twcc_heard = true;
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
    let later = s.estimate_bps();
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
    assert_eq!(s.estimate_bps(), START_BPS);
}

fn report(fraction: u8) -> Vec<u8> {
    let mut rr = vec![0x81, 201, 0, 7, 0, 0, 0, 1];
    rr.extend_from_slice(&9u32.to_be_bytes());
    rr.push(fraction);
    rr.extend_from_slice(&[0; 19]);
    rr
}

/// The peer's receiver reports, in a call without transport-wide
/// feedback: heavy loss cuts, a clean link lets it grow back; a report is
/// feedback even without loss (the start rate, and the call has an
/// estimate past SETTLE).
#[test]
fn loss_in_receiver_reports_caps_the_estimate() {
    let mut s = SendSide::with(None, Some(1), true);
    let t0 = Instant::now();
    assert_eq!(s.on_rtcp(&report(0), t0), Some(START_BPS));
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
    assert_eq!(s.on_rtcp(&report_of(&[(AUDIO, 0)]), t0), Some(START_BPS));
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
    assert_eq!(s.bps(), START_BPS as u64);
    let mut p = rtp();
    s.stamp(&mut p, t0);
    assert_eq!(s.estimate(t0 + SETTLE), None, "not feedback on our streams");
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
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
    }
    let at = t0 + Duration::from_millis(300);
    let est = s
        .on_rtcp(&feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at)
        .expect("an estimate");
    assert_eq!(s.on_rtcp(&report(200), at + Duration::from_secs(1)), None);
    assert_eq!(s.estimate_bps(), est);
}

/// A peer that agreed to transport-wide feedback but sends only REMB: the
/// REMB is the estimate, not the transport-wide start rate it never moves.
#[test]
fn silent_twcc_a_remb_alone_is_the_estimate() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    let t0 = Instant::now();
    let mut p = rtp();
    s.stamp(&mut p, t0);
    let at = t0 + Duration::from_secs(1);
    s.on_rtcp(&crate::calling::remb::build(5, 2_000_000, &[9]), at);
    let (bps, _) = s.estimate(at + SETTLE).expect("the REMB is feedback");
    assert!((bps as f64 - 2_000_000.0).abs() < 20_000.0, "{bps}");
}

/// A peer that agreed to transport-wide feedback but sends only receiver
/// reports: their loss bounds the estimate, and the call has one.
#[test]
fn silent_twcc_receiver_reports_bound_the_estimate() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    s.set_ssrcs(&[10]);
    let t0 = Instant::now();
    let mut p = rtp();
    s.stamp(&mut p, t0);
    let at = t0 + Duration::from_secs(1);
    // 30 % lost on our stream.
    assert!(
        s.on_rtcp(&report_of(&[(10, 77)]), at).is_some(),
        "a report is feedback"
    );
    let (bps, _) = s.estimate(at + SETTLE).expect("an estimate");
    assert!(bps < START_BPS as u64, "{bps}");
}

/// Transport-wide feedback that starts after a REMB: the estimate goes on
/// from the REMB's, not from the start rate, and the REMB still bounds it.
/// The receiver-report cap stops counting then.
#[test]
fn transport_wide_feedback_starting_late_takes_up_the_estimate() {
    let mut s = SendSide::with(Some(3), Some(1), true);
    s.set_ssrcs(&[10]);
    let t0 = Instant::now();
    s.on_rtcp(&crate::calling::remb::build(5, 1_200_000, &[9]), t0);
    s.on_rtcp(&report_of(&[(10, 77)]), t0 + Duration::from_millis(10));
    let capped = s.estimate_bps();
    assert!(capped < 1_200_000.0, "{capped}");
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(100 + i * 10));
    }
    let at = t0 + Duration::from_millis(400);
    let est = s
        .on_rtcp(&feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at)
        .expect("an estimate");
    assert!(est > START_BPS, "not back to the start rate: {est}");
    assert!(est >= capped * 0.9, "taken up from {capped}: {est}");
    assert!(est <= 1_200_000.0 + 1.0, "the REMB still bounds it: {est}");
    // The receiver-report cap no longer counts.
    let after = s.on_rtcp(&report_of(&[(10, 200)]), at + Duration::from_secs(2));
    assert_eq!(after, None);
    assert_eq!(s.estimate_bps(), est);
}

/// A REMB or a receiver report on one of our streams is the call's first
/// feedback, as transport-wide feedback is: past SETTLE from the first
/// packet the call still has an estimate, settled SETTLE after it.
#[test]
fn a_remb_or_a_report_is_feedback_for_the_estimate() {
    let remb = crate::calling::remb::build(5, 800_000, &[9]);
    let rr = report_of(&[(10, 0)]);
    for feedback in [&remb, &rr] {
        let mut s = SendSide::with(None, Some(1), true);
        s.set_ssrcs(&[10]);
        let t0 = Instant::now();
        let mut p = rtp();
        s.stamp(&mut p, t0);
        let heard = t0 + Duration::from_secs(1);
        assert!(s.on_rtcp(feedback, heard).is_some());
        assert!(matches!(s.estimate(t0 + SETTLE), Some((_, false))));
        assert!(matches!(s.estimate(heard + SETTLE), Some((_, true))));
    }
    // Without either, none past SETTLE.
    let mut s = SendSide::with(None, Some(1), true);
    let t0 = Instant::now();
    let mut p = rtp();
    s.stamp(&mut p, t0);
    assert_eq!(s.estimate(t0 + SETTLE), None);
}

/// A loss cap grown back to the ceiling on a clean link keeps bounding the
/// estimate there: it never falls back to the start rate.
#[test]
fn a_loss_cap_grown_back_stays_at_the_ceiling() {
    let mut s = SendSide::with(None, Some(1), true);
    let t0 = Instant::now();
    let cut = s.on_rtcp(&report(77), t0).unwrap();
    assert!(cut < START_BPS);
    let mut last = cut;
    for i in 1..=60u64 {
        s.on_rtcp(&report(0), t0 + Duration::from_secs(i));
        let now = s.estimate_bps();
        assert!(now >= last, "report {i}: {now} after {last}");
        last = now;
    }
    assert_eq!(last, MAX_BPS);
}

/// A steady REMB with heavy loss in the peer's reports (Codex's case): the
/// loss cap under the REMB bounds the estimate, and that measurement holds
/// as the REMB alone would, so a 1:1 camera follows it down.
#[test]
fn a_loss_cap_under_a_steady_remb_holds_too() {
    let secs = |s: f64| Duration::from_secs_f64(s);
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    let mut seq = 0u16;
    let mut held = false;
    for tick in 0..100u64 {
        let at = t0 + secs(tick as f64 / 10.0);
        if tick % 10 == 0 {
            s.on_rtcp(&crate::calling::remb::build(5, 300_000, &[9]), at);
            // 20 % lost on our stream, each second.
            s.on_rtcp(&report_of(&[(10, 51)]), at);
        }
        // 600 kbit/s: 75 kB a second, ten 750-byte packets each 100 ms.
        for _ in 0..10 {
            let mut p = crate::calling::rtp::encode(96, seq, 0, 1, &[0; 738]);
            seq = seq.wrapping_add(1);
            s.stamp(&mut p, at);
        }
        held |= s.remb_holds(at);
    }
    assert!(s.estimate_bps() < 300_000.0, "{}", s.estimate_bps());
    assert!(held, "the loss-bound estimate is a measurement too");
}

/// A 1:1 call to a peer without transport-wide feedback, behind a
/// 1500 kbit/s uplink: what goes over it beyond the link is lost, and the
/// peer reports it each second for what went 0.5 to 1.5 s before (the
/// queue drains what was sent at the old rate). For 15 s the sender keeps
/// its own 2000 kbit/s (a 1:1 camera below its floor doesn't follow the
/// estimate yet), then sends what the estimate allows (at most
/// 4000 kbit/s). Each cut waits for the one before it to take effect, so
/// the estimate stays above 700 kbit/s and ends near the link; cutting
/// again from a cap not followed yet took it to the 80 kbit/s floor.
#[test]
fn report_loss_cuts_behind_a_narrow_uplink_stop_near_the_link() {
    const LINK: f64 = 1_500_000.0;
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 4_000_000, &[9]), t0);
    // (tick, the loss of what went then)
    let mut sent: Vec<(u64, f64)> = Vec::new();
    let mut lowest = f64::MAX;
    let mut seq = 0u16;
    for tick in 0..400u64 {
        let at = t0 + Duration::from_millis(tick * 100);
        let rate = if tick < 150 {
            2_000_000.0
        } else {
            s.estimate_bps().min(4_000_000.0)
        };
        sent.push((tick, (1.0 - LINK / rate).max(0.0)));
        // 100 ms at `rate`, in packets of 1250 bytes.
        for _ in 0..(rate / 8.0 / 10.0 / 1250.0) as usize {
            let mut p = crate::calling::rtp::encode(96, seq, 0, 10, &[0; 1238]);
            seq = seq.wrapping_add(1);
            s.stamp(&mut p, at);
        }
        if tick % 10 == 0 && tick >= 15 {
            let window: Vec<f64> = sent
                .iter()
                .filter(|(t, _)| *t + 15 > tick && *t + 5 <= tick)
                .map(|(_, l)| *l)
                .collect();
            let loss = window.iter().sum::<f64>() / window.len() as f64;
            s.on_rtcp(&report_of(&[(10, (loss * 256.0) as u8)]), at);
            lowest = lowest.min(s.estimate_bps());
        }
    }
    assert!(lowest > 700_000.0, "fell to {lowest}");
    let end = s.estimate_bps();
    assert!((1_200_000.0..=1_800_000.0).contains(&end), "{end}");
}

/// Which bound holds the estimate: the start rate, the REMB, the report
/// cap under it, and the transport-wide estimate once its feedback came.
/// The estimate is logged when it moves by LOG_STEP or its bound changes.
#[test]
fn the_estimate_says_what_bounds_it_and_is_logged_on_a_change() {
    let t0 = Instant::now();
    let mut s = SendSide::with(Some(3), Some(1), true);
    s.set_ssrcs(&[10]);
    assert_eq!(s.bounded(), (START_BPS, Bound::TransportWide));
    let mut none = SendSide::with(None, None, true);
    assert_eq!(none.bounded(), (START_BPS, Bound::Start));
    assert!(none.note_estimate(), "the first is logged");
    assert!(!none.note_estimate(), "unchanged");

    s.on_rtcp(&crate::calling::remb::build(5, 1_000_000, &[9]), t0);
    assert_eq!(s.bounded(), (1_000_000.0, Bound::Remb));
    s.on_rtcp(&report_of(&[(10, 77)]), t0 + Duration::from_millis(10));
    let (cap, by) = s.bounded();
    assert_eq!(by, Bound::ReportLoss);
    assert!(cap < 1_000_000.0);
    // Logged at each of those (on_rtcp); a move under LOG_STEP isn't.
    assert_eq!(s.logged, Some((cap, Bound::ReportLoss)));
    s.report_loss_cap = Some(cap * 1.02);
    assert!(!s.note_estimate());
    s.report_loss_cap = Some(cap * 1.06);
    assert!(s.note_estimate());

    for i in 0..4u64 {
        s.stamp(&mut rtp(), t0 + Duration::from_millis(100 + i * 10));
    }
    s.on_rtcp(
        &feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]),
        t0 + Duration::from_millis(400),
    );
    assert_eq!(s.bounded().1, Bound::TransportWide);
}

/// With transport-wide feedback, a REMB stands while the peer keeps
/// sending them and stops bounding the estimate REMB_STALE after the last.
#[test]
fn a_remb_the_peer_stopped_sending_stops_bounding_a_transport_wide_estimate() {
    let t0 = Instant::now();
    let mut s = SendSide::with(Some(3), Some(1), true);
    s.on_rtcp(&crate::calling::remb::build(5, 300_000, &[9]), t0);
    let mut base = 1u16;
    let mut fb = |s: &mut SendSide, at: Instant| {
        for i in 0..4u64 {
            s.stamp(&mut rtp(), at - Duration::from_millis(100 - i * 10));
        }
        s.on_rtcp(&feedback(base, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]), at);
        base += 4;
    };
    fb(&mut s, t0 + Duration::from_secs(1));
    // (The transport-wide estimate took up the REMB's 300 kbit/s.)
    assert_eq!(s.latest_remb, Some(300_000.0), "the REMB stands");
    assert!(s.estimate_bps() <= 300_000.0);
    // One more REMB at 4 s: at 5 s it still stands.
    s.on_rtcp(
        &crate::calling::remb::build(5, 300_000, &[9]),
        t0 + Duration::from_secs(4),
    );
    fb(&mut s, t0 + REMB_STALE);
    assert_eq!(s.latest_remb, Some(300_000.0), "still sent");
    fb(&mut s, t0 + Duration::from_secs(4) + REMB_STALE);
    assert_eq!(s.latest_remb, None, "stale");
    assert_eq!(s.bounded().1, Bound::TransportWide);
}

/// A second of sending on `ssrc` at `kbps` up to `until` (from `t0`),
/// in 1250-byte packets.
fn send_for(s: &mut SendSide, t0: Instant, ssrc: u32, kbps: u64, until: Duration) {
    let n = kbps * 1000 / 8 / 1250;
    for i in 0..n {
        let mut p = crate::calling::rtp::encode(96, i as u16, 0, ssrc, &[0; 1238]);
        let at = t0 + until - Duration::from_secs(1)
            + Duration::from_secs(1) * (i + 1) as u32 / n as u32;
        s.stamp(&mut p, at);
    }
}

/// A cut waits for the one before it: while we still send over its cap,
/// a lossy report doesn't cut again; the report that sees what we send
/// on our own streams come down (retransmissions on top don't count)
/// marks it taken (its loss is still of the old rate), and the one after
/// that cuts again, from what we send then.
#[test]
fn a_report_loss_cut_waits_for_the_one_before_it_to_take_effect() {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 2_500_000, &[9]), t0);
    let secs = Duration::from_secs;
    send_for(&mut s, t0, 10, 2000, secs(1));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(1));
    let cap = s.estimate_bps();
    // From what we sent (about 2000 kbit/s, headers counted), not the
    // REMB's 2500.
    assert!((1_740_000.0..1_800_000.0).contains(&cap), "{cap}");
    send_for(&mut s, t0, 10, 2000, secs(2));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(2));
    assert_eq!(s.estimate_bps(), cap, "not followed yet: no new cut");
    // Down to the cap, and 400 kbit/s of retransmissions (SSRC 11).
    send_for(&mut s, t0, 10, 1700, secs(3));
    send_for(&mut s, t0, 11, 400, secs(3));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(3));
    assert_eq!(
        s.estimate_bps(),
        cap,
        "taken now: the loss is still the old rate's"
    );
    send_for(&mut s, t0, 10, 1700, secs(4));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(4));
    let next = s.estimate_bps();
    assert!(next < cap * 0.9, "cut again: {next}");
}

/// A sender that stays over the cap (an encoder over its target): the
/// next cut comes CUT_WAIT_MAX after the last, and not before.
#[test]
fn a_cut_not_taken_is_followed_by_the_next_after_cut_wait_max() {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 2_500_000, &[9]), t0);
    let secs = Duration::from_secs;
    send_for(&mut s, t0, 10, 2000, secs(1));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(1));
    let cap = s.estimate_bps();
    for at in 2..=4 {
        send_for(&mut s, t0, 10, 1950, secs(at));
        s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(at));
        assert_eq!(s.estimate_bps(), cap, "at {at} s");
    }
    send_for(&mut s, t0, 10, 1950, secs(5));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(5));
    let next = s.estimate_bps();
    assert!((next - cap * 0.875).abs() < 1.0, "{cap} {next}");
}

/// A call behind `link` (bit/s) for two minutes, the REMB steady at 4000,
/// sending what `rate` makes of the estimate, all of it through or lost at
/// the link. The estimate and the loss at its end.
fn behind(link: f64, rate: impl Fn(f64) -> f64) -> (f64, f64) {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.want_video(10, 2500);
    let mut loss = 0.0;
    for at in 1..=120u64 {
        let now = t0 + Duration::from_secs(at);
        s.on_rtcp(
            &crate::calling::remb::build(5, 4_000_000, &[9]),
            now - Duration::from_millis(1),
        );
        let kbps = (rate(s.estimate_bps()) / 1000.0) as u64;
        send_for(&mut s, t0, 10, kbps, Duration::from_secs(at));
        loss = (1.0 - link / (kbps as f64 * 1000.0)).max(0.0);
        s.on_rtcp(&report_of(&[(10, (loss * 256.0) as u8)]), now);
    }
    (s.estimate_bps(), loss)
}

/// A sender that follows each cut but stays over it, by more than
/// CUT_TAKEN (an encoder up to a third over its target, or 50 kbit/s of
/// audio on top of a small video), is cut on until the link takes what it
/// sends: its loss doesn't stay for the rest of the call. So is one whose
/// picture needs no more than its top rate: the first cut hardly moves it.
#[test]
fn a_sender_a_little_over_every_cap_is_cut_until_the_link_takes_it() {
    let ended = |link: f64, what: &str, rate: &dyn Fn(f64) -> f64| {
        let (est, loss) = behind(link, rate);
        assert!(loss <= 0.11, "{what}: {loss} lost at {est}");
        assert!(est > 0.7 * link, "{what}: down to {est}");
    };
    for over in [1.1, 1.2, 1.3, 1.34] {
        let what = format!("{over} times its target");
        ended(1_500_000.0, &what, &|e| over * e.min(2_500_000.0));
        let what = format!("{what}, 2500 at most");
        ended(1_500_000.0, &what, &|e| (over * e).min(2_500_000.0));
    }
    ended(400_000.0, "audio", &|e| e.min(575_000.0) + 50_000.0);
}

/// One that follows no cut at all (an encoder at its floor, or a picture
/// it can't keep to its rate) doesn't take the estimate down with it: it
/// stays near what the link takes. Nor does one whose rate swings a
/// little: its dips aren't cuts it followed.
#[test]
fn a_sender_that_follows_no_cut_keeps_an_estimate_near_the_link() {
    for (link, sends, swing) in [
        (1_500_000.0, 2_200_000.0, 0.0),
        (1_500_000.0, 4_600_000.0, 0.0),
        (400_000.0, 4_600_000.0, 0.0),
        (1_500_000.0, 2_200_000.0, 0.03),
        (1_500_000.0, 2_200_000.0, 0.1),
    ] {
        // Five seconds over, five under.
        let second = std::cell::Cell::new(0u64);
        let (est, _) = behind(link, |_| {
            second.set(second.get() + 1);
            let up = (second.get() / 5).is_multiple_of(2);
            sends * if up { 1.0 + swing } else { 1.0 - swing }
        });
        let share = est / link;
        assert!((0.7..0.85).contains(&share), "{sends} +-{swing}: {est}");
    }
}

/// Loss while we send far under the estimate (a still screen, audio): the
/// cut is from the estimate, not from those few packets.
#[test]
fn an_application_limited_sender_is_cut_from_the_estimate() {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 4_000_000, &[9]), t0);
    send_for(&mut s, t0, 10, 300, Duration::from_secs(1));
    s.on_rtcp(&report_of(&[(10, 51)]), t0 + Duration::from_secs(1));
    let cap = s.estimate_bps();
    assert!(
        (cap - 4_000_000.0 * (1.0 - 0.5 * 51.0 / 256.0)).abs() < 1.0,
        "{cap}"
    );
}

/// A cut the sender didn't follow, then it sends little (the camera off,
/// audio only) and a lossy report comes CUT_WAIT_MAX after the cut: the
/// queue's loss doesn't take the cap down to those few packets.
#[test]
fn a_sender_that_just_came_down_is_not_cut_to_what_it_sends_then() {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 2_500_000, &[9]), t0);
    let secs = Duration::from_secs;
    send_for(&mut s, t0, 10, 2000, secs(1));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(1));
    let cap = s.estimate_bps();
    send_for(&mut s, t0, 10, 50, secs(5));
    s.on_rtcp(&report_of(&[(10, 64)]), t0 + secs(5));
    assert_eq!(s.estimate_bps(), cap);
}

/// Audio only on a link that loses 12 % whatever goes: one cut from the
/// estimate, and no more while we send far under the cap; once we send
/// near it, the loss cuts again.
#[test]
fn an_application_limited_sender_gets_one_cut_for_loss_that_is_not_its_own() {
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 4_000_000, &[9]), t0);
    let secs = Duration::from_secs;
    send_for(&mut s, t0, 10, 50, secs(1));
    s.on_rtcp(&report_of(&[(10, 31)]), t0 + secs(1));
    let cap = s.estimate_bps();
    assert!(cap > 3_700_000.0, "{cap}");
    for at in 2..=20 {
        send_for(&mut s, t0, 10, 50, secs(at));
        s.on_rtcp(&report_of(&[(10, 31)]), t0 + secs(at));
    }
    assert_eq!(s.estimate_bps(), cap, "not walked down");
    send_for(&mut s, t0, 10, 3600, secs(21));
    s.on_rtcp(&report_of(&[(10, 31)]), t0 + secs(21));
    send_for(&mut s, t0, 10, 3600, secs(22));
    s.on_rtcp(&report_of(&[(10, 31)]), t0 + secs(22));
    assert!(s.estimate_bps() < cap, "near the cap, cut again");
}

/// A 1:1 camera held to 575 kbit/s (and 50 of audio) on a 400 kbit/s
/// uplink, the REMB steady at 4000: far under the estimate, yet too much
/// for the link. With video wanted, the loss cuts on until it is near the
/// link, not once (as for audio only).
#[test]
fn a_camera_far_under_the_estimate_is_still_cut_down_to_the_link() {
    const LINK: f64 = 400_000.0;
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.want_video(10, 575);
    let secs = Duration::from_secs;
    for at in 1..=60u64 {
        s.on_rtcp(
            &crate::calling::remb::build(5, 4_000_000, &[9]),
            t0 + secs(at) - Duration::from_millis(1),
        );
        let kbps = (625_000.0f64).min(s.estimate_bps()) / 1000.0;
        send_for(&mut s, t0, 10, kbps as u64, secs(at));
        let loss = (1.0 - LINK / (kbps * 1000.0)).max(0.0);
        s.on_rtcp(&report_of(&[(10, (loss * 256.0) as u8)]), t0 + secs(at));
    }
    let est = s.estimate_bps();
    assert!(est < 700_000.0, "{est}");
}

/// A sender that follows the cap but stays 10 % over it (an encoder
/// overshooting, under the scaler's 135 %), behind a 1500 kbit/s link with
/// the loss reported 0.5-1.5 s late: it never counts as having taken a
/// cut, and cutting from what it sends would settle over the link (about
/// 1812 kbit/s sent, 17 % lost). As it came down since each cut, the next
/// is from the cap: the loss ends under 10 %.
#[test]
fn a_sender_that_follows_the_cap_but_overshoots_it_is_cut_under_the_link() {
    const LINK: f64 = 1_500_000.0;
    let t0 = Instant::now();
    let mut s = SendSide::with(None, Some(1), true);
    s.set_ssrcs(&[10]);
    s.on_rtcp(&crate::calling::remb::build(5, 4_000_000, &[9]), t0);
    let mut sent: Vec<(u64, f64)> = Vec::new();
    let mut seq = 0u16;
    let mut last_rate = 0.0;
    for tick in 0..900u64 {
        let at = t0 + Duration::from_millis(tick * 100);
        let rate = (1.1 * s.estimate_bps()).min(4_000_000.0);
        last_rate = rate;
        sent.push((tick, (1.0 - LINK / rate).max(0.0)));
        for _ in 0..(rate / 8.0 / 10.0 / 1250.0) as usize {
            let mut p = crate::calling::rtp::encode(96, seq, 0, 10, &[0; 1238]);
            seq = seq.wrapping_add(1);
            s.stamp(&mut p, at);
        }
        if tick % 10 == 0 && tick >= 15 {
            let window: Vec<f64> = sent
                .iter()
                .filter(|(t, _)| *t + 15 > tick && *t + 5 <= tick)
                .map(|(_, l)| *l)
                .collect();
            let loss = window.iter().sum::<f64>() / window.len() as f64;
            s.on_rtcp(&report_of(&[(10, (loss * 256.0) as u8)]), at);
        }
    }
    let loss = 1.0 - LINK / last_rate;
    assert!(loss < 0.10, "{loss} at {last_rate}");
}
