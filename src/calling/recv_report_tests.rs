// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Report blocks from streams of known loss, order, wrap, jitter and
//! silence (TASK-0925).

use super::*;

const AUDIO: u32 = 48_000;
const VIDEO: u32 = 90_000;

fn ms(base: Instant, n: u64) -> Instant {
    base + Duration::from_millis(n)
}

/// Audio packets `seqs` of SSRC 7, 20 ms apart in time and in timestamp,
/// from `t0`.
fn audio(r: &mut Receivers, seqs: &[u16], t0: Instant) {
    for (i, &seq) in seqs.iter().enumerate() {
        let at = ms(t0, 20 * i as u64);
        r.on_rtp(Line::Audio, 7, seq, u32::from(seq) * 960, AUDIO, at);
    }
}

fn one(r: &mut Receivers, line: Line, now: Instant) -> ReportBlock {
    let b = r.take_blocks(line, now, Via::ReceiverReport);
    assert_eq!(b.len(), 1, "{b:?}");
    b[0]
}

#[test]
fn a_stream_of_known_loss() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    // 1..=100 with ten missing: 90 of 100 arrive.
    let seqs: Vec<u16> = (1..=100).filter(|s| s % 10 != 5).collect();
    audio(&mut r, &seqs, t0);
    let b = one(&mut r, Line::Audio, ms(t0, 2000));
    assert_eq!(b.ssrc, 7);
    assert_eq!(b.cumulative_lost, 10);
    // 255 * 10 / 100 (WebRTC's scale).
    assert_eq!(b.fraction, 25);
    assert_eq!(b.highest_seq, 100);
    // The next interval had no loss: its fraction is 0, the count stays.
    audio(&mut r, &(101..=150).collect::<Vec<_>>(), ms(t0, 2100));
    let b = one(&mut r, Line::Audio, ms(t0, 3200));
    assert_eq!((b.fraction, b.cumulative_lost, b.highest_seq), (0, 10, 150));
    // Ten of the next eleven lost.
    audio(&mut r, &[161], ms(t0, 3300));
    let b = one(&mut r, Line::Audio, ms(t0, 3400));
    assert_eq!((b.fraction, b.cumulative_lost), (231, 20));
}

#[test]
fn a_duplicate_counts_as_received() {
    // Meant: as WebRTC (and RFC 3550 A.3) count, every packet that
    // arrives is received, so one lost and one duplicated report no loss.
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2, 3, 3, 5, 6], t0);
    let b = one(&mut r, Line::Audio, ms(t0, 500));
    assert_eq!((b.cumulative_lost, b.fraction, b.highest_seq), (0, 0, 6));
}

#[test]
fn more_duplicates_than_losses_never_go_below_zero() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 1, 1, 1, 2], t0);
    assert_eq!(one(&mut r, Line::Audio, ms(t0, 200)).cumulative_lost, 0);
    // Losses after it count from there (WebRTC's offset).
    audio(&mut r, &[5, 6], ms(t0, 300));
    let b = one(&mut r, Line::Audio, ms(t0, 400));
    assert_eq!(b.cumulative_lost, 2);
}

#[test]
fn reordering_is_no_loss() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2, 4, 3, 5, 7, 6, 8], t0);
    let b = one(&mut r, Line::Audio, ms(t0, 500));
    assert_eq!((b.cumulative_lost, b.fraction, b.highest_seq), (0, 0, 8));
}

#[test]
fn the_highest_number_is_extended_across_a_wrap() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    let seqs: Vec<u16> = (65530..=65535).chain(0..=5).collect();
    audio(&mut r, &seqs, t0);
    let b = one(&mut r, Line::Audio, ms(t0, 500));
    assert_eq!(b.highest_seq, (1 << 16) | 5);
    assert_eq!((b.cumulative_lost, b.fraction), (0, 0));
    // A late packet from before the wrap is no new cycle.
    audio(&mut r, &[65534, 6], ms(t0, 600));
    let b = one(&mut r, Line::Audio, ms(t0, 800));
    assert_eq!(b.highest_seq, (1 << 16) | 6);
}

#[test]
fn a_restart_far_lower_is_no_loss() {
    // The same SSRC starts again at a far lower number: no 100 % for the
    // interval, no loss in all.
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &(40_000..40_050).collect::<Vec<_>>(), t0);
    one(&mut r, Line::Audio, ms(t0, 1100));
    audio(&mut r, &(100..150).collect::<Vec<_>>(), ms(t0, 1200));
    let b = one(&mut r, Line::Audio, ms(t0, 2300));
    assert_eq!((b.fraction, b.cumulative_lost), (0, 0));
    // And the block follows the new numbers (from the jump on, one cycle
    // on), not the old stream's last.
    assert_eq!(
        b.highest_seq,
        (1 << 16) | 149,
        "the restarted stream's highest"
    );
}

#[test]
fn a_hold_drops_the_block_and_the_return_counts_no_loss() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &(1..=50).collect::<Vec<_>>(), t0);
    // Packets counted before the hold (the held call still counts them).
    one(&mut r, Line::Audio, ms(t0, 1000));
    // On hold: nothing arrives. Under 8 s the block stays, then it goes.
    assert_eq!(
        r.take_blocks(Line::Audio, ms(t0, 980 + 7_900), Via::ReceiverReport)
            .len(),
        1
    );
    assert!(
        r.take_blocks(Line::Audio, ms(t0, 980 + 8_000), Via::ReceiverReport)
            .is_empty()
    );
    // Back from hold, the numbers jumped by 3000: the restart rule, no loss.
    audio(&mut r, &(3050..3100).collect::<Vec<_>>(), ms(t0, 30_000));
    let b = one(&mut r, Line::Audio, ms(t0, 31_100));
    assert_eq!((b.fraction, b.cumulative_lost, b.highest_seq), (0, 0, 3099));
}

#[test]
fn a_single_far_packet_waits_for_its_follower() {
    // One packet far ahead and then the stream as before: the far one was
    // a stray, the stream goes on without loss.
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2, 3, 900, 4, 5], t0);
    let b = one(&mut r, Line::Audio, ms(t0, 500));
    assert_eq!((b.cumulative_lost, b.highest_seq), (0, 5));
}

#[test]
fn video_jitter_moves_only_with_a_new_timestamp() {
    // Frames 40 ms apart (3600 at 90 kHz), five packets each, arriving
    // 2 ms apart from the frame's time. WebRTC measures each frame's first
    // packet against the previous frame's last: 32 ms after it, 8 ms
    // (720) early, every frame: the jitter converges on 720.
    let t0 = Instant::now();
    let mut r = Receivers::new();
    let mut seq = 0u16;
    for frame in 0..400u64 {
        for p in 0..5u64 {
            let at = ms(t0, 40 * frame + 2 * p);
            r.on_rtp(Line::Camera, 9, seq, (frame * 3600) as u32, VIDEO, at);
            seq += 1;
        }
    }
    let b = one(&mut r, Line::Camera, ms(t0, 40 * 400));
    assert!((715..=725).contains(&b.jitter), "jitter {}", b.jitter);
    assert_eq!(b.cumulative_lost, 0);
}

#[test]
fn audio_jitter_follows_a_late_packet_and_falls_back() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    // 20 ms (960) apart; packet 2 is 5 ms (240) late.
    let late = |i: u64| if i == 2 { 5 } else { 0 };
    for i in 0..3u64 {
        r.on_rtp(
            Line::Audio,
            7,
            i as u16,
            (i * 960) as u32,
            AUDIO,
            ms(t0, 20 * i + late(i)),
        );
    }
    // One |D| of 240: (240 * 16 + 8) >> 4 in Q4, 15 after >> 4.
    assert_eq!(
        r.take_blocks(Line::Audio, ms(t0, 100), Via::ReceiverReport)[0].jitter,
        15
    );
    for i in 3..200u64 {
        r.on_rtp(
            Line::Audio,
            7,
            i as u16,
            (i * 960) as u32,
            AUDIO,
            ms(t0, 20 * i),
        );
    }
    let b = one(&mut r, Line::Audio, ms(t0, 20 * 200));
    assert!(b.jitter < 2, "jitter {}", b.jitter);
}

#[test]
fn audio_jitter_is_measured_across_the_timestamps_wrap() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    // 20 ms (960) apart; packet 2's timestamp is the first past 2^32, and
    // it's 5 ms (240) late. That counts as any late packet's does: taken
    // for a jump of 2^32 it would be left out (0).
    let ts = |i: u32| (u32::MAX - 1000).wrapping_add(i * 960);
    assert!(ts(2) < ts(1));
    for (i, late) in [(0u32, 0u64), (1, 0), (2, 5)] {
        let at = ms(t0, 20 * u64::from(i) + late);
        r.on_rtp(Line::Audio, 7, i as u16, ts(i), AUDIO, at);
    }
    assert_eq!(one(&mut r, Line::Audio, ms(t0, 100)).jitter, 15);
}

#[test]
fn a_timestamp_jump_of_seconds_leaves_the_jitter() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    for i in 0..10u64 {
        r.on_rtp(
            Line::Camera,
            9,
            i as u16,
            (i * 3600) as u32,
            VIDEO,
            ms(t0, 40 * i),
        );
    }
    // The next frame's timestamp says 10 s later; it arrives 40 ms later.
    r.on_rtp(Line::Camera, 9, 10, 9 * 3600 + 900_000, VIDEO, ms(t0, 400));
    assert_eq!(one(&mut r, Line::Camera, ms(t0, 450)).jitter, 0);
}

#[test]
fn lsr_and_dlsr_come_from_the_senders_last_report() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2, 3], t0);
    // A report on a stream we don't receive is no stream.
    r.on_sender_report(99, 0x1122_3344_5566_7788, t0);
    assert_eq!(r.len(), 1);
    let b = one(&mut r, Line::Audio, ms(t0, 100));
    assert_eq!((b.lsr, b.dlsr), (0, 0));
    r.on_sender_report(7, 0x1122_3344_5566_7788, ms(t0, 100));
    let b = one(&mut r, Line::Audio, ms(t0, 1600));
    assert_eq!(b.lsr, 0x3344_5566);
    // 1.5 s in 1/65536 s.
    assert_eq!(b.dlsr, 98_304);
}

#[test]
fn each_line_reports_its_own_streams() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2], t0);
    r.on_rtp(Line::Camera, 20, 1, 0, VIDEO, t0);
    r.on_rtp(Line::Share, 30, 1, 0, VIDEO, t0);
    for (line, ssrc) in [(Line::Audio, 7), (Line::Camera, 20), (Line::Share, 30)] {
        assert_eq!(one(&mut r, line, ms(t0, 100)).ssrc, ssrc);
    }
}

#[test]
fn at_most_31_blocks_and_the_rest_next_time() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    for ssrc in 0..40u32 {
        r.on_rtp(Line::Camera, ssrc, 1, 0, VIDEO, t0);
    }
    let ssrcs = |b: Vec<ReportBlock>| b.iter().map(|b| b.ssrc).collect::<Vec<_>>();
    let first = ssrcs(r.take_blocks(Line::Camera, ms(t0, 100), Via::SenderReport));
    assert_eq!(first, (0..31).collect::<Vec<_>>());
    let second = ssrcs(r.take_blocks(Line::Camera, ms(t0, 200), Via::SenderReport));
    assert_eq!(second, (31..40).chain(0..22).collect::<Vec<_>>());
}

#[test]
fn the_table_holds_64_streams_and_a_silent_one_makes_room() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    for ssrc in 0..MAX_SOURCES as u32 {
        assert!(r.on_rtp(Line::Camera, ssrc, 1, 0, VIDEO, ms(t0, u64::from(ssrc))));
    }
    // Full, all heard from lately: a new SSRC isn't counted.
    assert!(!r.on_rtp(Line::Camera, 1000, 1, 0, VIDEO, ms(t0, 100)));
    assert_eq!((r.len(), r.refused), (MAX_SOURCES, 1));
    // All but SSRC 0 go on; once 0 has been silent 8 s it makes room.
    for ssrc in 1..MAX_SOURCES as u32 {
        r.on_rtp(Line::Camera, ssrc, 2, 3600, VIDEO, ms(t0, 7_000));
    }
    assert!(r.on_rtp(Line::Camera, 1000, 1, 0, VIDEO, ms(t0, 8_000)));
    assert_eq!(r.len(), MAX_SOURCES);
    let b = r.take_blocks(Line::Camera, ms(t0, 8_100), Via::ReceiverReport);
    assert!(b.iter().any(|b| b.ssrc == 1000));
    assert!(!b.iter().any(|b| b.ssrc == 0));
}

#[test]
fn a_receiver_report_only_when_no_sender_report_carries_the_line() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    // Nothing reported yet: due at once.
    assert!(r.receiver_report_due(Line::Camera, t0));
    // Then after 0.5-1.5 s, not before.
    assert!(!r.receiver_report_due(Line::Camera, ms(t0, 499)));
    assert!(r.receiver_report_due(Line::Camera, ms(t0, 1_501)));
    // Our camera's sender reports carry the line: no receiver report while
    // they come, one again two seconds after the last.
    r.take_blocks(Line::Camera, ms(t0, 3_000), Via::SenderReport);
    assert!(!r.receiver_report_due(Line::Camera, ms(t0, 4_999)));
    assert!(r.receiver_report_due(Line::Camera, ms(t0, 5_000)));
    // Audio's interval is 5 s.
    r.take_blocks(Line::Audio, t0, Via::SenderReport);
    assert!(!r.receiver_report_due(Line::Audio, ms(t0, 9_999)));
    assert!(r.receiver_report_due(Line::Audio, ms(t0, 10_000)));
    assert!(!r.receiver_report_due(Line::Audio, ms(t0, 12_499)));
    assert!(r.receiver_report_due(Line::Audio, ms(t0, 17_501)));
}

#[test]
fn the_spread_stays_within_half_and_one_and_a_half_intervals() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    let mut at = t0;
    assert!(r.receiver_report_due(Line::Camera, at));
    let mut gaps = Vec::new();
    for _ in 0..200 {
        let from = at;
        loop {
            at += Duration::from_millis(10);
            if r.receiver_report_due(Line::Camera, at) {
                break;
            }
        }
        gaps.push(at.duration_since(from).as_millis());
    }
    assert!(gaps.iter().all(|g| (500..=1510).contains(g)), "{gaps:?}");
    let mean = gaps.iter().sum::<u128>() / gaps.len() as u128;
    assert!((850..=1150).contains(&mean), "mean {mean}");
}

#[test]
fn no_block_before_media() {
    let mut r = Receivers::new();
    assert!(
        r.take_blocks(Line::Audio, Instant::now(), Via::ReceiverReport)
            .is_empty()
    );
}

#[test]
fn the_header_gives_ssrc_sequence_and_timestamp() {
    let mut p = vec![
        0x80, 111, 0x12, 0x34, 0, 0, 0x03, 0xC0, 0xAA, 0xBB, 0xCC, 0xDD,
    ];
    assert_eq!(header(&p), Some((0xAABB_CCDD, 0x1234, 960)));
    p.truncate(11);
    assert_eq!(header(&p), None);
}

#[test]
fn our_sender_report_carries_the_lines_blocks_and_stands_for_a_receiver_report() {
    let t0 = Instant::now();
    let reports = shared();
    {
        let mut r = reports.lock().unwrap();
        audio(&mut r, &[1, 2, 4], t0);
        assert!(r.receiver_report_due(Line::Audio, t0));
    }
    let send = super::super::rtcp::RtpSendStats {
        packets_sent: 3,
        bytes_sent: 300,
        ssrc: 0xAAAA,
        last_rtp_timestamp: 960,
    };
    let sr = sender_report(&reports, &send, Line::Audio, "ost");
    // One block: on SSRC 7, one of four lost.
    assert_eq!((sr[0], sr[1]), (0x81, 200));
    assert_eq!(&sr[28..32], &7u32.to_be_bytes());
    assert_eq!(&sr[32..36], &[63, 0, 0, 1]);
    // The block in our SR is read as a receiver report's would be by the
    // send estimate (remb::report_losses, an SR's blocks from byte 28).
    assert_eq!(
        crate::calling::remb::report_losses(&sr),
        vec![(7, 63.0 / 256.0)]
    );
    // While our sender reports carry the line, no receiver report on it.
    let mut r = reports.lock().unwrap();
    assert!(!r.receiver_report_due(Line::Audio, Instant::now() + Duration::from_secs(9)));
}

#[test]
fn the_tally_counts_reports_that_carried_blocks() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    r.take_blocks(Line::Audio, t0, Via::ReceiverReport);
    audio(&mut r, &[1, 2], t0);
    r.take_blocks(Line::Audio, ms(t0, 100), Via::ReceiverReport);
    r.take_blocks(Line::Audio, ms(t0, 200), Via::SenderReport);
    let t = r.tally()[0];
    assert_eq!((t.sender_reports, t.receiver_reports, t.blocks), (1, 1, 2));
    assert_eq!(r.tally()[1], Tally::default());
}

#[test]
fn a_stream_srtp_drops_goes_and_comes_back_clean() {
    let t0 = Instant::now();
    let mut r = Receivers::new();
    audio(&mut r, &[1, 2, 5], t0);
    r.forget(7);
    assert!(r.is_empty());
    audio(&mut r, &[100, 101], ms(t0, 100));
    let b = one(&mut r, Line::Audio, ms(t0, 200));
    assert_eq!((b.cumulative_lost, b.highest_seq), (0, 101));
}
