// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The edges of a camera's video path that no other test reaches: a
//! packet held twice, an access unit or a fragmented unit at its size
//! limit, a new timestamp after a picture that left nothing, the frame
//! checks of tiny or short pictures, the person's window beside edge
//! luma, the PACSI of a picture nothing refers to, the frame-size and
//! rate choices at their bounds, and a sender's want withdrawn.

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

fn seqs(out: &[VideoPacket]) -> Vec<u16> {
    out.iter().map(|p| p.seq).collect()
}

/// A packet that comes early twice is held once and handed on once; with
/// nothing held, giving up hands on nothing and counts no gap.
#[test]
fn a_packet_held_twice_goes_on_once() {
    let mut r = Reorder::default();
    let mut out = Vec::new();
    assert!(!r.give_up(&mut out), "nothing seen yet");
    r.push(pkt(10, 0, false, &[1]), &mut out);
    r.push(pkt(12, 0, false, &[3]), &mut out);
    r.push(pkt(12, 0, false, &[3]), &mut out);
    assert_eq!(seqs(&out), [10]);
    assert_eq!(r.counts.early, 1);
    r.push(pkt(11, 0, false, &[2]), &mut out);
    assert_eq!(seqs(&out), [10, 11, 12]);
    assert!(!r.give_up(&mut out), "nothing held");
    assert!(!r.give_up_all(&mut out), "nothing held");
    assert_eq!(seqs(&out), [10, 11, 12]);
    assert_eq!(r.counts.gaps, 0);
}

/// A picture that loses a NAL unit to `MAX_ACCESS_UNIT` (single NAL or
/// STAP-A) is reported as a loss, even when an IDR slice came before the
/// cut, so the receiver asks for a keyframe and skips non-IDR pictures
/// until a whole keyframe arrives (TASK-1163).
#[test]
fn an_access_unit_past_the_limit_is_reported_as_a_loss() {
    let mib = 1usize << 20;
    let mut idr = vec![0xab; mib];
    idr[0] = 0x65;
    let mut sei = vec![0xcd; mib];
    sei[0] = 0x06;
    let mut d = Depacketizer::default();
    // Three 1 MiB units (3 MiB + 12 B) fit; the fourth crosses 4 MiB.
    assert_eq!(d.push(&pkt(0, 90, false, &idr)), Output::Pending);
    assert_eq!(d.push(&pkt(1, 90, false, &sei)), Output::Pending);
    assert_eq!(d.push(&pkt(2, 90, false, &sei)), Output::Pending);
    assert_eq!(d.push(&pkt(3, 90, false, &sei)), Output::Lost);
    // The rest of that picture stays lost, a whole IDR slice in it too,
    // and also when packets go missing in it.
    assert_eq!(d.push(&pkt(4, 90, false, &[0x65, 0x88])), Output::Pending);
    assert_eq!(d.push(&pkt(6, 90, true, &[0x65, 0x88])), Output::Lost);
    // A following P picture is dropped until a whole keyframe arrives.
    assert_eq!(d.push(&pkt(7, 180, true, &[0x41, 0x98])), Output::Lost);
    assert_eq!(
        d.push(&pkt(8, 270, true, &[0x65, 0x88])),
        Output::AccessUnit(vec![0, 0, 0, 1, 0x65, 0x88], true)
    );
    assert_eq!(
        d.push(&pkt(9, 360, true, &[0x41, 0x98])),
        Output::AccessUnit(vec![0, 0, 0, 1, 0x41, 0x98], false)
    );

    // STAP-A: a unit that crosses the limit by one byte cuts the picture
    // even when an IDR came first and another follows in the same STAP-A.
    let mut d = Depacketizer::default();
    let mut near = vec![0x11; MAX_ACCESS_UNIT - 10];
    near[0] = 0x65;
    // au now holds MAX_ACCESS_UNIT - 6 bytes; a 3-byte NAL needs 7 bytes.
    assert_eq!(d.push(&pkt(10, 90, false, &near)), Output::Pending);
    let stap = [24u8, 0, 3, 0x06, 1, 2, 0, 2, 0x65, 0x88];
    assert_eq!(d.push(&pkt(11, 90, true, &stap)), Output::Lost);
    assert_eq!(d.push(&pkt(12, 180, true, &[0x41, 0x98])), Output::Lost);
    assert_eq!(
        d.push(&pkt(13, 270, true, &[0x65, 0x88])),
        Output::AccessUnit(vec![0, 0, 0, 1, 0x65, 0x88], true)
    );

    // A cut picture whose marker never arrives: a later timestamp with a
    // whole keyframe still recovers, while a non-IDR picture stays lost.
    let mut d = Depacketizer::default();
    assert_eq!(d.push(&pkt(20, 90, false, &near)), Output::Pending);
    assert_eq!(d.push(&pkt(21, 90, false, &[0x06, 1, 2])), Output::Lost);
    assert_eq!(d.push(&pkt(22, 180, true, &[0x41, 0x98])), Output::Lost);
    assert_eq!(d.push(&pkt(23, 270, false, &near)), Output::Pending);
    assert_eq!(d.push(&pkt(24, 270, false, &[0x06, 1, 2])), Output::Lost);
    assert_eq!(
        d.push(&pkt(25, 360, true, &[0x65, 0x88])),
        Output::AccessUnit(vec![0, 0, 0, 1, 0x65, 0x88], true)
    );
}

/// A fragmented unit (FU-A) that would pass `MAX_ACCESS_UNIT` — on a
/// middle fragment, by one byte on its end fragment, or at its start
/// after an earlier NAL — is reported as a loss and waits for a keyframe
/// (TASK-1163).
#[test]
fn a_fragmented_unit_past_the_limit_is_reported_as_a_loss() {
    let mib = 1usize << 20;
    let fragment = |hdr: u8, len: usize, fill: u8| {
        let mut p = vec![fill; len + 2];
        p[0] = 0x7c; // FU-A, NRI 3
        p[1] = hdr;
        p
    };
    let mut d = Depacketizer::default();
    // Start (S, IDR type 5), three middles, end (E).
    assert_eq!(
        d.push(&pkt(0, 90, false, &fragment(0x85, mib, 1))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(1, 90, false, &fragment(0x05, mib, 2))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(2, 90, false, &fragment(0x05, mib, 3))),
        Output::Pending
    );
    // Piece 3 would take the NAL + start code past 4 MiB.
    assert_eq!(
        d.push(&pkt(3, 90, false, &fragment(0x05, mib, 4))),
        Output::Lost
    );
    assert_eq!(
        d.push(&pkt(4, 90, true, &fragment(0x45, mib, 5))),
        Output::Lost
    );
    // Wait for a keyframe holds until a whole IDR arrives.
    assert_eq!(d.push(&pkt(5, 180, true, &[0x41, 0x98])), Output::Lost);
    assert_eq!(
        d.push(&pkt(6, 270, true, &[0x65, 0x88])),
        Output::AccessUnit(vec![0, 0, 0, 1, 0x65, 0x88], true)
    );

    // One byte over the limit on the end fragment (4 + 1 + 4 MiB - 4).
    let mut d = Depacketizer::default();
    assert_eq!(
        d.push(&pkt(10, 90, false, &fragment(0x85, mib, 1))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(11, 90, false, &fragment(0x05, mib, 2))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(12, 90, false, &fragment(0x05, mib, 3))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(13, 90, true, &fragment(0x45, mib - 4, 4))),
        Output::Lost
    );
    assert_eq!(d.push(&pkt(14, 180, true, &[0x41, 0x98])), Output::Lost);

    // A FU-A start fragment after an earlier NAL already filled the limit.
    let mut d = Depacketizer::default();
    let mut full = vec![0x22; MAX_ACCESS_UNIT - 4];
    full[0] = 0x65;
    assert_eq!(d.push(&pkt(20, 90, false, &full)), Output::Pending);
    assert_eq!(
        d.push(&pkt(21, 90, true, &fragment(0xc6, 1, 9))),
        Output::Lost
    );
    assert_eq!(d.push(&pkt(22, 180, true, &[0x41, 0x98])), Output::Lost);
}

/// A picture that ends inside its only unit, a fragmented one (FU-A), is
/// reported as a loss when the next picture begins, though no packet is
/// missing; and its pieces don't go into that next picture (TASK-1163).
#[test]
fn a_picture_left_inside_a_fragmented_unit_is_reported_as_a_loss() {
    let key = [0x65, 0x88];
    let whole = Output::AccessUnit(vec![0, 0, 0, 1, 0x65, 0x88], true);
    let start = [0x7c, 0x81, 0x98, 1];
    // The next picture: a slice of its own, or the end of a fragmented unit.
    for next in [&[0x41, 0x98][..], &[0x7c, 0x41, 2]] {
        let mut d = Depacketizer::default();
        assert_eq!(d.push(&pkt(0, 90, true, &key)), whole);
        assert_eq!(d.push(&pkt(1, 180, false, &start)), Output::Pending);
        assert_eq!(d.push(&pkt(2, 270, true, next)), Output::Lost, "{next:?}");
        // The next keyframe ends the wait.
        assert_eq!(d.push(&pkt(3, 360, true, &key)), whole);
    }
}

/// A picture that fits `MAX_ACCESS_UNIT` to the byte — across single NAL
/// units, a fragmented unit (FU-A), or both — is handed on whole and
/// unchanged, while one byte more is reported as a loss (TASK-1163).
#[test]
fn a_picture_that_fits_the_access_unit_limit_exactly_is_handed_on_whole() {
    let mib = 1usize << 20;
    // Four single NAL units of (1 MiB - 4) bytes each: 4 * 1 MiB == MAX_ACCESS_UNIT.
    // The IDR slices are full of 0x88: first_mb 0, slice_type 7, a first slice.
    let mut units = Vec::new();
    for (idx, fill) in [0x88u8, 2, 3, 4].into_iter().enumerate() {
        let mut nal = vec![fill; mib - 4];
        nal[0] = if idx == 0 { 0x65 } else { 0x06 };
        units.push(nal);
    }
    let mut d = Depacketizer::default();
    for (seq, nal) in units.iter().enumerate() {
        let out = d.push(&pkt(seq as u16, 90, seq == 3, nal));
        if seq < 3 {
            assert_eq!(out, Output::Pending);
        } else {
            let Output::AccessUnit(au, idr) = out else {
                panic!("exact-limit single NALs dropped: {out:?}");
            };
            assert!(idr);
            assert_eq!(au.len(), MAX_ACCESS_UNIT);
            for (k, want) in units.iter().enumerate() {
                let off = k * mib;
                assert_eq!(&au[off..off + 4], &START);
                assert_eq!(&au[off + 4..off + mib], want.as_slice());
            }
        }
    }
    // Ignored SVC NALs (single and FU-A) don't trip the limit on a full picture.
    let mut d = Depacketizer::default();
    let mut exact = vec![0x88; MAX_ACCESS_UNIT - 4];
    exact[0] = 0x65;
    assert_eq!(d.push(&pkt(0, 90, false, &exact)), Output::Pending);
    assert_eq!(d.push(&pkt(1, 90, false, &[0x6e, 1, 2])), Output::Pending);
    assert_eq!(
        d.push(&pkt(2, 90, false, &[0x7c, 0x94, 1, 2])),
        Output::Pending
    );
    let Output::AccessUnit(au, idr) = d.push(&pkt(3, 90, true, &[0x7c, 0x54, 3, 4])) else {
        panic!("SVC NAL tripped the limit");
    };
    assert!(idr);
    assert_eq!(au.len(), MAX_ACCESS_UNIT);
    assert_eq!(&au[4..], exact.as_slice());
    // One byte over the limit with single NALs: lost.
    let mut over = units[3].clone();
    over.push(9);
    let mut d = Depacketizer::default();
    for (seq, nal) in units[..3].iter().enumerate() {
        assert_eq!(d.push(&pkt(seq as u16, 90, false, nal)), Output::Pending);
    }
    assert_eq!(d.push(&pkt(3, 90, true, &over)), Output::Lost);

    // FU-A fitting MAX_ACCESS_UNIT to the byte: 4-byte start code + 1-byte
    // NAL header + (3 * 1 MiB) + (1 MiB - 5) == MAX_ACCESS_UNIT.
    let fragment = |hdr: u8, len: usize, fill: u8| {
        let mut p = vec![fill; len + 2];
        p[0] = 0x7c;
        p[1] = hdr;
        p
    };
    let mut d = Depacketizer::default();
    assert_eq!(
        d.push(&pkt(0, 90, false, &fragment(0x85, mib, 0x88))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(1, 90, false, &fragment(0x05, mib, 2))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(2, 90, false, &fragment(0x05, mib, 3))),
        Output::Pending
    );
    let Output::AccessUnit(au, idr) = d.push(&pkt(3, 90, true, &fragment(0x45, mib - 5, 4))) else {
        panic!("exact-limit FU-A dropped");
    };
    assert!(idr);
    assert_eq!(au.len(), MAX_ACCESS_UNIT);
    assert_eq!(&au[..5], &[0, 0, 0, 1, 0x65]);
    for (k, (len, fill)) in [(mib, 0x88u8), (mib, 2), (mib, 3), (mib - 5, 4)]
        .into_iter()
        .enumerate()
    {
        let start = 5 + k * mib;
        assert!(
            au[start..start + len].iter().all(|&b| b == fill),
            "FU-A body {k}"
        );
    }

    // Preceding SPS (7 bytes with start code) + FU-A filling the rest to the byte.
    let sps = [0x67u8, 0x42, 0xe0];
    let fu_body = MAX_ACCESS_UNIT - (4 + sps.len()) - 4 - 1;
    let first_half = fu_body / 2;
    let second_half = fu_body - first_half;
    let mut d = Depacketizer::default();
    assert_eq!(d.push(&pkt(0, 90, false, &sps)), Output::Pending);
    assert_eq!(
        d.push(&pkt(1, 90, false, &fragment(0x85, first_half, 0x88))),
        Output::Pending
    );
    let Output::AccessUnit(au, idr) = d.push(&pkt(2, 90, true, &fragment(0x45, second_half, 8)))
    else {
        panic!("exact-limit SPS + FU-A dropped");
    };
    assert!(idr);
    assert_eq!(au.len(), MAX_ACCESS_UNIT);
    assert_eq!(&au[..7], &[0, 0, 0, 1, 0x67, 0x42, 0xe0]);
    assert_eq!(&au[7..12], &[0, 0, 0, 1, 0x65]);
    assert!(au[12..12 + first_half].iter().all(|&b| b == 0x88));
    assert!(au[12 + first_half..].iter().all(|&b| b == 8));
    // One byte more in that FU-A: lost.
    let mut d = Depacketizer::default();
    assert_eq!(d.push(&pkt(0, 90, false, &sps)), Output::Pending);
    assert_eq!(
        d.push(&pkt(1, 90, false, &fragment(0x85, first_half, 0x88))),
        Output::Pending
    );
    assert_eq!(
        d.push(&pkt(2, 90, true, &fragment(0x45, second_half + 1, 8))),
        Output::Lost
    );
}

/// A picture that left nothing (only an SVC prefix, which is left out)
/// isn't a loss when the next picture's timestamp comes.
#[test]
fn a_new_timestamp_after_a_picture_that_left_nothing_isnt_a_loss() {
    let mut d = Depacketizer::default();
    assert_eq!(d.push(&pkt(1, 90, false, &[0x6e, 1, 2])), Output::Pending);
    // A P slice (first_mb 0, slice_type 0) of the next picture.
    let out = d.push(&pkt(2, 180, true, &[0x61, 0xe0]));
    assert_eq!(out, Output::AccessUnit(vec![0, 0, 0, 1, 0x61, 0xe0], false));
}

/// Planes of one luma, grey chroma.
fn flat(w: usize, h: usize, luma: u8) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let c = vec![128u8; w.div_ceil(2) * h.div_ceil(2)];
    (vec![luma; w * h], c.clone(), c)
}

/// The frame statistics of a picture too narrow, too short or with too
/// little luma say so; a picture of edge luma only has no background, no
/// person and no person's box.
#[test]
fn frame_stats_say_when_a_picture_is_too_small_or_has_nobody() {
    let (y, u, v) = flat(16, 16, 40);
    let strides = (16, 8, 8);
    assert_eq!(frame_stats(&y, &u, &v, strides, 15, 16), "15x16 too small");
    assert_eq!(frame_stats(&y, &u, &v, strides, 16, 15), "16x15 too small");
    assert_eq!(
        frame_stats(&y[..16 * 15], &u, &v, strides, 16, 16),
        "16x16 too small"
    );
    let s = frame_stats(&y, &u, &v, strides, 16, 16);
    assert!(s.contains("| bg 0% |"), "{s}");
    assert!(s.contains("| edge 100.0% Y40.0"), "{s}");
    assert!(s.contains("| person 0% |"), "{s}");
    assert!(!s.contains("person box"), "{s}");
}

/// Luma for a cut-out picture `w` x `h`: background in the left half,
/// the person in the right.
fn cut_out(w: usize, h: usize) -> Vec<u8> {
    let mut y = vec![0u8; w * h * 3 / 2 + 1];
    for row in 0..h {
        for x in w / 2..w {
            y[row * w + x] = 200;
        }
    }
    y
}

/// The person's window wants a picture at least 4 x 4 with all its luma,
/// and is the person's own box: luma between the background's and the
/// person's (an edge) counts as neither.
#[test]
fn a_person_window_needs_the_whole_picture_and_is_the_persons_box_only() {
    assert_eq!(person_window(&cut_out(3, 16), 3, 16), None);
    assert_eq!(person_window(&cut_out(16, 3), 16, 3), None);
    assert_eq!(person_window(&cut_out(16, 16)[..255], 16, 16), None);
    assert!(person_window(&cut_out(16, 16), 16, 16).is_some());

    // Background at the sides, the person in columns 12-19, edge luma in
    // 8-11 and 20-23.
    let (w, h) = (32usize, 16usize);
    let mut y = vec![0u8; w * h * 3 / 2];
    for row in 0..h {
        for x in 0..w {
            y[row * w + x] = match x {
                12..=19 => 200,
                8..=11 | 20..=23 => 40,
                _ => 0,
            };
        }
    }
    let win = person_window(&y, 32, 16).expect("someone in a cut-out picture");
    assert_eq!((win.left, win.right, win.top, win.bottom), (12, 12, 0, 0));
}

/// The bitstream info's count of reference pictures (the PACSI's SEI)
/// moves on a picture others refer to only; an empty NAL unit gets no
/// SVC prefix.
#[test]
fn only_a_reference_picture_counts_in_the_pacsi_and_an_empty_unit_gets_no_prefix() {
    // ref_count 5 from the seed's low byte.
    let mut pacsi = NativePacsi::new(0x0003_0205);
    // The PACSI: 5 header bytes, TL0PICIDX, IDRPICID (2), DONC (2), the
    // SEI's size (2), the SEI's 3 header bytes and UUID (16), then the
    // reference count.
    const REF_COUNT_AT: usize = 5 + 1 + 2 + 2 + 2 + 3 + 16;
    let not_referred = pacsi.build(&[vec![0x01, 0xe0]], None, None);
    assert_eq!(not_referred[REF_COUNT_AT], 5);
    let referred = pacsi.build(&[vec![0x41, 0xe0]], None, None);
    assert_eq!(referred[REF_COUNT_AT], 6);

    let with = NativePacsi::with_prefixes(&[Vec::new(), vec![0x41, 0xe0]]);
    assert_eq!(with.len(), 3);
    assert!(with[0].is_empty());
    assert_eq!(with[1][0] & 0x1f, 14);
    assert_eq!(with[2], [0x41, 0xe0]);
}

/// Nothing to send (no NAL units, or only empty ones) makes no packets.
#[test]
fn nothing_to_send_makes_no_packets() {
    assert!(packetize(&[], MTU).is_empty());
    assert!(packetize(&[Vec::new(), Vec::new()], MTU).is_empty());
}

/// Without a level's macroblock rate the limits' own frame rate holds at
/// any size; with one, "any size" (0) is the largest size we send.
#[test]
fn the_frame_rate_without_a_level_rate_and_at_any_size() {
    let plain = SendLimits {
        max_fs: 3600,
        max_kbps: 2500,
        max_fps: 24,
        max_mbps: 0,
        fps_cap: 0,
    };
    assert_eq!(plain.fps_at(100), 24);
    assert_eq!(plain.fps_at(0), 24);
    // 36000 macroblocks a second: 10 frames of 1280x720 (3600 each).
    let level = SendLimits {
        max_mbps: 36_000,
        ..plain
    };
    assert_eq!(level.fps_at(0), 10);
    assert_eq!(level.fps_at(3600), 10);
    assert_eq!(level.fps_at(1200), 30);
}

/// Before the camera's first frame (no size, or a side of 0) its demand
/// is what it wants.
#[test]
fn a_camera_without_a_size_demands_what_it_wants() {
    assert_eq!(demand_kbps(1500, (0, 0), 920, true), 1500);
    assert_eq!(demand_kbps(1500, (640, 0), 920, true), 1500);
    assert_eq!(demand_kbps(1500, (0, 360), 920, true), 1500);
    assert!(demand_kbps(1500, (640, 360), 920, true) < 1500);
}

fn macroblocks((w, h): (u32, u32)) -> u32 {
    w.div_ceil(16) * h.div_ceil(16)
}

/// A size whose first estimate still takes a macroblock too many is made
/// smaller until it fits, keeping its shape; a picture too thin to fit
/// keeps at least 2 x 2 and never grows.
#[test]
fn a_size_is_made_smaller_until_it_fits() {
    let (w, h) = fit_to_fs(1280, 720, 3599);
    assert!(macroblocks((w, h)) <= 3599, "{w}x{h}");
    assert!(w < 1280 && h < 720 && w % 2 == 0 && h % 2 == 0, "{w}x{h}");
    let shape = (w as f64 / h as f64) / (1280.0 / 720.0);
    assert!((shape - 1.0).abs() < 0.01, "{w}x{h}");
    // One macroblock column more wouldn't fit.
    assert!(macroblocks((w + 16, h)) > 3599, "{w}x{h}");

    for (pw, ph) in [(4u32, 4000u32), (4000, 4)] {
        let (w, h) = fit_to_fs(pw, ph, 1);
        assert!(
            w >= 2 && h >= 2 && w <= pw && h <= ph,
            "{pw}x{ph} -> {w}x{h}"
        );
        assert!(w % 2 == 0 && h % 2 == 0, "{pw}x{ph} -> {w}x{h}");
    }
}

/// A plane scaled to nothing adds nothing; one shrunk across only is
/// resampled, not halved: its two rows stay two different rows.
#[test]
fn a_plane_scaled_to_nothing_or_across_only() {
    let src: Vec<u8> = (0..16u8).map(|i| i * 10).collect();
    let mut out = vec![9u8];
    scale_plane(&src, 4, 4, 0, 2, &mut out);
    scale_plane(&src, 4, 4, 2, 0, &mut out);
    assert_eq!(out, [9]);

    // 8 x 2: a ramp, then a flat row; to 4 x 2.
    let mut src = vec![50u8; 16];
    for (x, p) in src[..8].iter_mut().enumerate() {
        *p = x as u8 * 30;
    }
    let mut out = Vec::new();
    scale_plane(&src, 8, 2, 4, 2, &mut out);
    assert_eq!(out.len(), 8);
    let (top, bottom) = out.split_at(4);
    assert!(top.windows(2).all(|p| p[0] < p[1]), "{top:?}");
    assert!(bottom.iter().all(|&p| p == 50), "{bottom:?}");
}

/// A forced send size needs both sides at least 2.
#[test]
fn a_forced_send_size_needs_two_rows_too() {
    assert_eq!(parse_forced_send("960x1@15"), None);
    assert_eq!(parse_forced_send("960x2@15"), Some((960, 2, 15)));
}

/// A shared screen that moves is sent at motion's rate and frame rate; a
/// still one at the screen's own.
#[test]
fn a_moving_screen_takes_motions_rates() {
    let moving = rates(&SCREEN, true, None, None, u32::MAX, &[]);
    assert_eq!((moving.fps, moving.kbps), (MOTION_FPS, MOTION_KBPS));
    let still = rates(&SCREEN, false, None, None, u32::MAX, &[]);
    assert_eq!((still.fps, still.kbps), (SCREEN.fps, SCREEN.kbps));
}

/// A sender that stops withdraws its want from its call's send side; one
/// without a send side has nothing to withdraw.
#[test]
fn a_stopped_sender_withdraws_its_want() {
    let side: super::super::send_bwe::Shared = Arc::new(std::sync::Mutex::new(
        super::super::send_bwe::SendSide::default(),
    ));
    side.lock().unwrap().want_video(1, 800);
    side.lock().unwrap().want_video(2, 500);
    assert_eq!(side.lock().unwrap().other_video(1), [500]);
    drop(VideoWant {
        bwe: Some(side.clone()),
        ssrc: 2,
    });
    assert!(side.lock().unwrap().other_video(1).is_empty());
    assert_eq!(side.lock().unwrap().other_video(2), [800]);
    drop(VideoWant { bwe: None, ssrc: 1 });
    assert_eq!(side.lock().unwrap().other_video(2), [800]);
}
