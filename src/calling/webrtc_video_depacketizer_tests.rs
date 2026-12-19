// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Reassembling a camera's RTP payloads: a timestamp change mid-picture,
//! STAP-A with a bad length, FU-A pieces without their start, an access
//! unit that's only SVC layers, and waiting for an IDR after a loss.

use super::*;

fn pkt(seq: u16, ts: u32, marker: bool, payload: &[u8]) -> VideoPacket {
    VideoPacket {
        payload: payload.to_vec(),
        marker,
        seq,
        timestamp: ts,
        ssrc: 7,
    }
}

#[test]
fn a_new_timestamp_mid_picture_is_a_loss_until_the_next_idr() {
    let mut d = Depacketizer::default();
    // Part of picture 1 (no marker), then picture 2 starts: lost.
    assert_eq!(d.push(&pkt(1, 100, false, &[0x41, 1])), Output::Pending);
    assert_eq!(d.push(&pkt(2, 200, false, &[0x41, 2])), Output::Lost);
    // A non-IDR picture after a loss isn't shown.
    assert_eq!(d.push(&pkt(3, 200, true, &[0x41, 3])), Output::Lost);
    // An IDR picture is.
    match d.push(&pkt(4, 300, true, &[0x65, 4])) {
        Output::AccessUnit(au, idr) => {
            assert!(idr);
            assert_eq!(au, vec![0, 0, 0, 1, 0x65, 4]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn stap_a_fu_a_and_svc_layers() {
    let mut d = Depacketizer::default();
    // STAP-A: an IDR, then a size past the end (the rest is dropped).
    let stap = [24u8, 0, 2, 0x65, 9, 0, 9, 0x41];
    match d.push(&pkt(10, 1, true, &stap)) {
        Output::AccessUnit(au, idr) => {
            assert!(idr);
            assert_eq!(au, vec![0, 0, 0, 1, 0x65, 9]);
        }
        other => panic!("{other:?}"),
    }
    // A zero size ends the list.
    assert_eq!(
        d.push(&pkt(11, 2, true, &[24, 0, 0, 0, 2, 0x41, 1])),
        Output::Pending
    );
    // FU-A pieces without their start are dropped; an end without a start
    // completes nothing.
    assert_eq!(d.push(&pkt(12, 3, false, &[28, 0x05, 7])), Output::Pending);
    assert_eq!(d.push(&pkt(13, 3, true, &[28, 0x45, 8])), Output::Pending);
    // A one-byte FU-A is nothing; an unknown NAL type is skipped.
    assert_eq!(d.push(&pkt(14, 4, true, &[28])), Output::Pending);
    assert_eq!(d.push(&pkt(15, 5, true, &[0x1f, 1])), Output::Pending);
    // Only SVC prefix (14) and extension (20) NALs: nothing to decode.
    assert_eq!(d.push(&pkt(16, 6, true, &[0x0e, 1])), Output::Pending);
    assert_eq!(d.push(&pkt(17, 7, true, &[0x14, 1])), Output::Pending);
    // An empty payload.
    assert_eq!(d.push(&pkt(18, 8, true, &[])), Output::Pending);
    // A gap in sequence numbers: lost, then a non-IDR stays lost.
    assert_eq!(d.push(&pkt(20, 9, false, &[0x41, 1])), Output::Lost);
}

/// A keyframe request may be answered with an I picture that isn't IDR:
/// after a loss it is shown, as an IDR picture would be.
#[test]
fn an_i_picture_ends_the_wait_after_a_loss() {
    let mut d = Depacketizer::default();
    assert!(matches!(
        d.push(&pkt(1, 100, true, &[0x65, 0x88])),
        Output::AccessUnit(_, true)
    ));
    // seq 2 lost; a P picture (slice_type 5) waits.
    assert_eq!(d.push(&pkt(3, 300, true, &[0x41, 0x98])), Output::Lost);
    // first_mb 0, slice_type 7 (I): a keyframe.
    assert!(matches!(
        d.push(&pkt(4, 400, true, &[0x41, 0x88])),
        Output::AccessUnit(_, true)
    ));
    assert!(matches!(
        d.push(&pkt(5, 500, true, &[0x41, 0x98])),
        Output::AccessUnit(_, false)
    ));
}

/// slice_type 2 says only its own slice is I: a picture whose first slice
/// is I and a later one P (first_mb 1, slice_type 0) still needs what was
/// lost, so it doesn't end the wait. All slices I (2, 2) does.
#[test]
fn an_i_first_slice_with_p_slices_after_is_no_keyframe() {
    // STAP-A: two slices of one picture.
    let stap = |a: &[u8], b: &[u8]| {
        let mut p = vec![0x18];
        for n in [a, b] {
            p.extend_from_slice(&(n.len() as u16).to_be_bytes());
            p.extend_from_slice(n);
        }
        p
    };
    let mut d = Depacketizer::default();
    assert!(matches!(
        d.push(&pkt(1, 100, true, &[0x65, 0x88])),
        Output::AccessUnit(_, true)
    ));
    // seq 2 lost. first_mb 0 slice_type 2 (b1 011 = 0xB0), then first_mb 1
    // slice_type 0 (010 1 = 0x50): I then P.
    assert_eq!(
        d.push(&pkt(3, 300, true, &stap(&[0x41, 0xB0], &[0x41, 0x50]))),
        Output::Lost
    );
    // I then I (first_mb 1, slice_type 2: 010 011 = 0x4C).
    assert!(matches!(
        d.push(&pkt(4, 400, true, &stap(&[0x41, 0xB0], &[0x41, 0x4C]))),
        Output::AccessUnit(_, true)
    ));
    assert!(is_inter_slice(&[0x41, 0x50]));
    assert!(!is_inter_slice(&[0x41, 0x4C]));
    assert!(!is_inter_slice(&[0x65, 0x88]));
}

#[test]
fn i_pictures_are_told_from_their_first_slice() {
    // first_mb 0 + slice_type 7 / 2: I; 5 / 0: P; first_mb 1: not the start.
    assert!(starts_i_picture(&[0x41, 0x88]));
    assert!(starts_i_picture(&[0x01, 0xB0]));
    assert!(!starts_i_picture(&[0x41, 0x98]));
    assert!(!starts_i_picture(&[0x41, 0xC0]));
    assert!(!starts_i_picture(&[0x41, 0x48, 0x80]));
    // IDR, other NAL types, too short, no terminating 1 bit.
    assert!(!starts_i_picture(&[0x65, 0x88]));
    assert!(!starts_i_picture(&[0x67, 0x88]));
    assert!(!starts_i_picture(&[0x41]));
    assert!(!starts_i_picture(&[0x41, 0, 0, 0]));
}

fn order(r: &mut Reorder, seqs: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    for &s in seqs {
        r.push(pkt(s, 90 * s as u32, false, &[0x41]), &mut out);
    }
    out.iter().map(|p| p.seq).collect()
}

/// Packets that come out of order go on in order; a late or repeated one
/// is dropped; a missing one is waited for only so long.
#[test]
fn packets_out_of_order_are_put_back_in_order() {
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[10, 12, 11, 13]), [10, 11, 12, 13]);
    assert_eq!(r.counts.early, 1);
    // Late (11 again) and older ones are dropped.
    assert_eq!(order(&mut r, &[11, 9, 14]), [14]);
    assert_eq!(r.counts.late, 2);
    // Across the wrap of the sequence number.
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[65534, 0, 65535, 1]), [65534, 65535, 0, 1]);
    // 20 is lost: the packets after it wait, then go on with the gap.
    let mut r = Reorder::default();
    let after: Vec<u16> = (21..21 + REORDER_PACKETS as u16 + 1).collect();
    let mut seqs = vec![19];
    seqs.extend(&after);
    assert_eq!(order(&mut r, &seqs), [&[19u16][..], &after].concat());
    assert_eq!(r.counts.gaps, 1);
}

/// A stale packet far behind is dropped as late, not taken for a restart;
/// two in a row that carry on from each other are a restart.
#[test]
fn a_packet_far_behind_is_late_unless_the_next_carries_on() {
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[3000, 3001, 1500, 3002]), [3000, 3001, 3002]);
    assert_eq!((r.counts.late, r.counts.gaps), (1, 0));
    // The sender started over at 10: 10 is dropped, 11 carries on from it.
    assert_eq!(order(&mut r, &[10, 11, 12]), [11, 12]);
    assert_eq!(r.counts.gaps, 1);
    // Far ahead is a jump at once.
    assert_eq!(order(&mut r, &[5000, 5001]), [5000, 5001]);
    assert_eq!(r.counts.gaps, 2);
}

/// Two lone stale packets that happen to be consecutive, with packets in
/// order between them, aren't a restart.
#[test]
fn stale_packets_apart_are_each_late() {
    let mut r = Reorder::default();
    assert_eq!(
        order(&mut r, &[3000, 1500, 3001, 1501, 3002]),
        [3000, 3001, 3002]
    );
    assert_eq!((r.counts.late, r.counts.gaps), (2, 0));
}

/// A stream that goes quiet after a hole: what's held goes on when the
/// receive loop gives up on it, not when later packets come.
#[test]
fn held_packets_go_on_when_the_stream_goes_quiet() {
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[40, 42, 43]), [40]);
    let mut out = Vec::new();
    assert!(r.give_up_all(&mut out));
    assert_eq!(out.iter().map(|p| p.seq).collect::<Vec<_>>(), [42, 43]);
    assert_eq!(r.counts.gaps, 1);
    // Nothing held: nothing to give up.
    assert!(!r.give_up_all(&mut out));
    assert!(!Reorder::default().give_up_all(&mut out));
    // And it carries on in order.
    assert_eq!(order(&mut r, &[44]), [44]);
}

/// Several holes and then silence: everything held goes on at once, in
/// order, each hole a gap, not one hole per quiet period.
#[test]
fn a_quiet_stream_releases_everything_held_past_several_holes() {
    let mut r = Reorder::default();
    // 11, 13 and 15 are missing; the burst's tail (an IDR's packets)
    // arrives out of order behind them, across the wrap too.
    assert_eq!(order(&mut r, &[10, 16, 14, 12, 17]), [10]);
    let mut out = Vec::new();
    assert!(r.give_up_all(&mut out));
    assert_eq!(
        out.iter().map(|p| p.seq).collect::<Vec<_>>(),
        [12, 14, 16, 17]
    );
    assert_eq!(r.counts.gaps, 3);
    assert!(!r.give_up_all(&mut out));
    assert_eq!(order(&mut r, &[18]), [18]);
    // Across the wrap of the sequence number.
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[65534, 1, 65535]), [65534, 65535]);
    let mut out = Vec::new();
    assert!(r.give_up_all(&mut out));
    assert_eq!(out.iter().map(|p| p.seq).collect::<Vec<_>>(), [1]);
    assert_eq!(r.counts.gaps, 1);
    assert_eq!(order(&mut r, &[2]), [2]);
}

/// Codex's reproduction: a burst with 32 holes, then a camera recovering
/// at 10 fps (a picture every 9000 ticks). The first packet that takes
/// what's held past the window releases everything held, hole after hole,
/// with the recovery IDR; not one hole per packet that comes (3.2 s at
/// 10 fps, with the IDR held all along).
#[test]
fn a_late_packet_past_the_window_goes_on_past_every_hole() {
    let mut r = Reorder::default();
    let mut out = Vec::new();
    r.push(pkt(0, 1000, false, &[0x41]), &mut out);
    // 2, 4 .. 64 arrive; 1, 3 .. 63 are lost (32 holes).
    for s in (2..=64u16).step_by(2) {
        r.push(pkt(s, 1000, false, &[0x41]), &mut out);
    }
    assert_eq!(out.len(), 1);
    // The recovery IDR 100 ms later: still inside the 120 ms window.
    r.push(pkt(65, 1000 + 9000, true, &[0x65]), &mut out);
    assert_eq!(out.len(), 1);
    // The next picture, 100 ms after that: past it. Everything held goes
    // on now, the IDR and this picture with it.
    r.push(pkt(66, 1000 + 18_000, true, &[0x41]), &mut out);
    let seqs: Vec<u16> = out.iter().map(|p| p.seq).collect();
    let mut want: Vec<u16> = vec![0];
    want.extend((2..=64u16).step_by(2));
    want.extend([65, 66]);
    assert_eq!(seqs, want);
    assert_eq!(r.counts.gaps, 32);
}

/// `give_up` (a size or age limit in `push`) still goes on only to the
/// next hole.
#[test]
fn give_up_goes_on_to_the_next_hole_only() {
    let mut r = Reorder::default();
    assert_eq!(order(&mut r, &[40, 42, 45]), [40]);
    let mut out = Vec::new();
    assert!(r.give_up(&mut out));
    assert_eq!(out.iter().map(|p| p.seq).collect::<Vec<_>>(), [42]);
    assert_eq!(r.counts.gaps, 1);
    assert!(!Reorder::default().give_up(&mut out));
}

#[test]
fn idr_pictures_are_told_from_i_pictures() {
    assert!(has_idr_nal(&[0, 0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x65, 0x88]));
    assert!(has_idr_nal(&[0, 0, 1, 0x25, 0x88]));
    // A non-IDR slice (type 1), and no start code at all.
    assert!(!has_idr_nal(&[0, 0, 0, 1, 0x41, 0x88]));
    assert!(!has_idr_nal(&[0x65, 0x88]));
}

/// A meeting slot that shows another sender: its numbers start afresh.
#[test]
fn another_sender_starts_its_own_sequence() {
    let mut r = Reorder::default();
    let mut out = Vec::new();
    r.push(pkt(100, 0, false, &[0x41]), &mut out);
    let mut other = pkt(5000, 0, false, &[0x41]);
    other.ssrc = 8;
    r.push(other, &mut out);
    r.push(pkt(5001, 0, false, &[0x41]), &mut out);
    // (5001 is the first sender again, ssrc 7: a second change.)
    assert_eq!(
        out.iter().map(|p| p.seq).collect::<Vec<_>>(),
        [100, 5000, 5001]
    );
    assert_eq!(r.counts.ssrc_changes, 2);
}
