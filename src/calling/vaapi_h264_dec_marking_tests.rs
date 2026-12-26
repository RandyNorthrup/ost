// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The picture buffer as a peer's stream drives it, without a GPU: each
//! memory management operation, the sliding window and its limits, gaps
//! in frame_num, order counts that wrap, reference lists after frame_num
//! wraps and with their modifications, and the buffer's size.

use super::*;

/// The baseline stream's SPS with the order count from frame_num (type
/// 2), frame_num in 4 bits (0 to 15), `refs` references and nothing
/// waiting for output; its IDR picture, and a reference P picture with
/// one reference to copy.
fn stream(refs: u32) -> (Sps, SliceHeader, SliceHeader) {
    let (mut sps, pics) = headers(&fixture("baseline_cavlc.h264"));
    sps.log2_max_frame_num = 4;
    sps.poc_type = 2;
    sps.num_ref_frames = refs;
    sps.gaps_allowed = false;
    sps.num_reorder_frames = None;
    sps.max_dec_frame_buffering = None;
    let mut idr = pics[0].clone();
    idr.frame_num = 0;
    idr.long_term_reference = false;
    let mut p = pics[1].clone();
    p.nal_ref_idc = 1;
    p.mmco = None;
    p.modifications = [Vec::new(), Vec::new()];
    p.num_ref_idx = [1, 0];
    p.delta_poc_bottom = 0;
    (sps, idr, p)
}

/// `p` as frame `frame_num`.
fn at(p: &SliceHeader, frame_num: u32) -> SliceHeader {
    let mut h = p.clone();
    h.frame_num = frame_num;
    h
}

/// `p` as frame `frame_num` with memory management `ops` (op, a, b).
fn marking(p: &SliceHeader, frame_num: u32, ops: &[(u32, u32, u32)]) -> SliceHeader {
    let mut h = at(p, frame_num);
    h.mmco = Some(ops.iter().map(|&(op, a, b)| Mmco { op, a, b }).collect());
    h
}

/// The reference pictures: (frame_num, long-term index), by frame_num.
fn refs(d: &Dpb) -> Vec<(u32, Option<u32>)> {
    let mut v: Vec<_> = d
        .pics
        .iter()
        .filter(|p| p.is_ref())
        .map(|p| (p.frame_num, p.long_idx))
        .collect();
    v.sort_unstable();
    v
}

/// The (top, bottom) order counts of the picture `frame_num` held.
fn counts(d: &Dpb, frame_num: u32) -> (i32, i32) {
    let p = d.pics.iter().find(|p| p.frame_num == frame_num).unwrap();
    (p.top, p.bottom)
}

/// The frame_nums of a reference list.
fn list(d: &Dpb, l: &[Option<usize>]) -> Vec<u32> {
    l.iter().map(|i| d.pics[i.unwrap()].frame_num).collect()
}

const S: Option<u32> = None;

/// A stream's picture buffer, each picture decoded checked for its
/// surfaces.
struct Run {
    sps: Sps,
    dpb: Dpb,
    count: usize,
}

impl Run {
    fn new(sps: &Sps) -> Run {
        let (dpb, count) = Dpb::for_stream(sps);
        Run {
            sps: sps.clone(),
            dpb,
            count,
        }
    }

    /// Decode `h`; the references then.
    fn run(&mut self, h: &SliceHeader) -> Vec<(u32, Option<u32>)> {
        self.dpb
            .simulate(h, &self.sps)
            .unwrap_or_else(|e| panic!("frame {}: {e:?}", h.frame_num));
        assert!(self.dpb.surfaces_accounted(self.count));
        refs(&self.dpb)
    }
}

/// Each memory management operation (8.2.5.4) marks as the standard says:
/// 1 a short-term picture unused, 2 a long-term one, 3 a short-term one
/// long-term (taking the index from whoever had it), 4 a new highest
/// long-term index, 5 everything unused (the picture then frame 0 with
/// its counts from 0), 6 the picture itself long-term; and a stream
/// keeping more references than its SPS says loses its oldest
/// short-term one.
#[test]
fn each_memory_management_operation_marks_as_the_standard_says() {
    let (sps, idr, p) = stream(4);
    let mut b = Run::new(&sps);
    b.run(&idr);
    for n in 1..3 {
        b.run(&at(&p, n));
    }
    assert_eq!(b.run(&at(&p, 3)), [(0, S), (1, S), (2, S), (3, S)]);
    // 1: frame 4 - (2 + 1).
    assert_eq!(
        b.run(&marking(&p, 4, &[(1, 2, 0)])),
        [(0, S), (2, S), (3, S), (4, S)]
    );
    // 3: frame 5 - (4 + 1) long-term 0; five references then, the
    // oldest short-term one goes.
    assert_eq!(
        b.run(&marking(&p, 5, &[(3, 4, 0)])),
        [(0, Some(0)), (3, S), (4, S), (5, S)]
    );
    // 6: this one long-term 1.
    assert_eq!(
        b.run(&marking(&p, 6, &[(6, 1, 0)])),
        [(0, Some(0)), (4, S), (5, S), (6, Some(1))]
    );
    // 2: long-term 0 unused.
    assert_eq!(
        b.run(&marking(&p, 7, &[(2, 0, 0)])),
        [(4, S), (5, S), (6, Some(1)), (7, S)]
    );
    // 4: long-term indices from 1 on unused.
    assert_eq!(
        b.run(&marking(&p, 8, &[(4, 1, 0)])),
        [(4, S), (5, S), (7, S), (8, S)]
    );
    assert_eq!(b.dpb.max_long_idx, Some(0));
    b.run(&marking(&p, 9, &[(6, 2, 0)]));
    // 3 onto an index in use: its holder loses it.
    assert_eq!(
        b.run(&marking(&p, 10, &[(3, 1, 2)])),
        [(5, S), (7, S), (8, Some(2)), (10, S)]
    );
    // 6 onto an index in use, likewise.
    assert_eq!(
        b.run(&marking(&p, 11, &[(6, 2, 0)])),
        [(5, S), (7, S), (10, S), (11, Some(2))]
    );
    // 4 with 0: no long-term index left.
    assert_eq!(
        b.run(&marking(&p, 12, &[(4, 0, 0)])),
        [(5, S), (7, S), (10, S), (12, S)]
    );
    assert_eq!(b.dpb.max_long_idx, None);
    // 5: frame 13 becomes frame 0, the only reference, counted from 0.
    assert_eq!(b.run(&marking(&p, 13, &[(5, 0, 0)])), [(0, S)]);
    assert_eq!(counts(&b.dpb, 0), (0, 0));
    assert_eq!(
        (b.dpb.poc.prev_frame_num, b.dpb.poc.prev_frame_num_offset),
        (0, 0)
    );
    // Frame 1 follows it, no gap.
    assert_eq!(b.run(&at(&p, 1)), [(0, S), (1, S)]);
    assert_eq!(counts(&b.dpb, 1), (2, 2));
}

/// Once frame_num has wrapped, the frames before the wrap count as older:
/// list 0 of a P picture puts them after frame 0, a list modification
/// reaches them (and wraps itself, naming a frame twice), and memory
/// management names them by their distance back.
#[test]
fn after_frame_num_wraps_the_frames_before_it_are_older() {
    let (sps, idr, p) = stream(4);
    let (mut dpb, _) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    for n in (1..16).chain([0]) {
        dpb.simulate(&at(&p, n), &sps).unwrap();
    }
    assert_eq!(refs(&dpb), [(0, S), (13, S), (14, S), (15, S)]);
    let mut h = at(&p, 1);
    h.num_ref_idx = [4, 0];
    let [l0, _] = dpb.ref_lists(&h, &sps, 2).unwrap();
    assert_eq!(list(&dpb, &l0), [0, 15, 14, 13]);
    // Forward 15 from 1 is 0 (16 wraps), and forward 16 from 0 is 0 again.
    h.modifications[0] = vec![(1, 14), (1, 15)];
    let [l0, _] = dpb.ref_lists(&h, &sps, 2).unwrap();
    assert_eq!(list(&dpb, &l0), [0, 0, 15, 14]);
    // Back 2 from 1: frame 15.
    dpb.simulate(&marking(&p, 1, &[(1, 1, 0)]), &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, S), (1, S), (13, S), (14, S)]);
}

/// A list modification may name a long-term picture by its index; one
/// naming a picture not held, or more modifications than the list has
/// entries, fail the slice.
#[test]
fn a_list_modification_names_long_term_pictures_and_no_more_than_it_has() {
    let (sps, idr, p) = stream(2);
    let (mut dpb, _) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    dpb.simulate(&marking(&p, 1, &[(6, 0, 0)]), &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, S), (1, Some(0))]);
    let mut h = at(&p, 2);
    h.num_ref_idx = [2, 0];
    let [l0, _] = dpb.ref_lists(&h, &sps, 4).unwrap();
    assert_eq!(list(&dpb, &l0), [0, 1]);
    h.modifications[0] = vec![(2, 0)];
    let [l0, _] = dpb.ref_lists(&h, &sps, 4).unwrap();
    assert_eq!(list(&dpb, &l0), [1, 0]);
    h.modifications[0] = vec![(2, 1)];
    assert!(matches!(
        dpb.ref_lists(&h, &sps, 4),
        Err(Error::Broken("reference picture missing"))
    ));
    h.num_ref_idx = [1, 0];
    h.modifications[0] = vec![(2, 0), (2, 0)];
    assert!(matches!(
        dpb.ref_lists(&h, &sps, 4),
        Err(Error::Broken("too many list modifications"))
    ));
}

/// A B picture after all its references: list 1 would be list 0, so its
/// first two entries are swapped (8.2.4.2.3).
#[test]
fn a_b_pictures_lists_differ_when_all_references_come_before_it() {
    let (sps, idr, p) = stream(2);
    let (mut dpb, _) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    dpb.simulate(&at(&p, 1), &sps).unwrap();
    let mut b = at(&p, 2);
    b.kind = SliceKind::B;
    b.nal_ref_idc = 0;
    b.num_ref_idx = [2, 2];
    let (top, _, _) = dpb.compute_poc(&b, &sps);
    assert_eq!(top, 3);
    let [l0, l1] = dpb.ref_lists(&b, &sps, top).unwrap();
    assert_eq!(list(&dpb, &l0), [1, 0]);
    assert_eq!(list(&dpb, &l1), [0, 1]);
}

/// An IDR picture may be long-term at once; with only long-term
/// references a reference picture without memory management has no
/// sliding window to go through and fails (its surface back), and one
/// made long-term itself is kept beyond num_ref_frames rather than
/// dropping a long-term one.
#[test]
fn the_sliding_window_needs_a_short_term_reference() {
    let (sps, mut idr, p) = stream(1);
    idr.long_term_reference = true;
    let (mut dpb, count) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, Some(0))]);
    assert_eq!(dpb.max_long_idx, Some(0));
    assert!(matches!(
        dpb.simulate(&at(&p, 1), &sps),
        Err(Error::Broken("sliding window without short-term"))
    ));
    assert!(dpb.surfaces_accounted(count));
    dpb.simulate(&marking(&p, 1, &[(6, 1, 0)]), &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, Some(0)), (1, Some(1))]);
    assert!(dpb.surfaces_accounted(count));
}

/// Gaps in frame_num: refused when the SPS doesn't allow them; else
/// filled with frames that don't exist, none when only long-term
/// references are left, a picture whose only references are such frames
/// failing; filled across frame_num's wrap, the counts go on from there.
#[test]
fn gaps_in_frame_num_are_refused_or_filled() {
    let (mut sps, mut idr, p) = stream(2);
    let (mut dpb, count) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    assert!(matches!(
        dpb.simulate(&at(&p, 2), &sps),
        Err(Error::Broken("gap in frame_num"))
    ));
    assert!(dpb.surfaces_accounted(count));

    sps.gaps_allowed = true;
    sps.num_ref_frames = 1;
    let (mut dpb, count) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    assert!(matches!(
        dpb.simulate(&at(&p, 3), &sps),
        Err(Error::Broken("no reference pictures"))
    ));
    assert_eq!(refs(&dpb), [(2, S)]);
    assert!(dpb.pics.iter().all(|p| !p.exists()));
    assert!(dpb.surfaces_accounted(count));

    idr.long_term_reference = true;
    let (mut dpb, _) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    let mut b = at(&p, 3);
    b.nal_ref_idc = 0;
    dpb.simulate(&b, &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, Some(0))]);
    assert!(dpb.pics.iter().all(Pic::exists));

    idr.long_term_reference = false;
    sps.num_ref_frames = 4;
    let (mut dpb, count) = Dpb::for_stream(&sps);
    dpb.simulate(&idr, &sps).unwrap();
    for n in 1..15 {
        dpb.simulate(&at(&p, n), &sps).unwrap();
    }
    let mut h = at(&p, 2);
    h.num_ref_idx = [4, 0];
    dpb.simulate(&h, &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, S), (1, S), (2, S), (15, S)]);
    assert_eq!(dpb.poc.prev_frame_num_offset, 16);
    assert_eq!(counts(&dpb, 2), (36, 36));
    assert!(dpb.surfaces_accounted(count));
}

/// Order count type 0: the LSBs wrapping forward add their range to the
/// MSBs, back take it away; after memory management operation 5 the
/// picture's counts start from 0 (the lower of the two) and the next
/// picture's MSBs from there.
#[test]
fn order_count_lsbs_wrap_both_ways_and_start_again_after_mmco_5() {
    let (mut sps, idr, mut p) = stream(4);
    sps.poc_type = 0;
    sps.log2_max_poc_lsb = 4;
    let (mut dpb, _) = Dpb::for_stream(&sps);
    let mut tops = Vec::new();
    for (n, lsb) in [0, 6, 12, 2, 14].into_iter().enumerate() {
        let mut h = if n == 0 {
            idr.clone()
        } else {
            at(&p, n as u32)
        };
        h.poc_lsb = lsb;
        h.delta_poc_bottom = 0;
        dpb.simulate(&h, &sps).unwrap();
        tops.push(counts(&dpb, n as u32).0);
    }
    assert_eq!(tops, [0, 6, 12, 18, 14]);
    p.poc_lsb = 4;
    p.delta_poc_bottom = 3;
    dpb.simulate(&marking(&p, 5, &[(5, 0, 0)]), &sps).unwrap();
    assert_eq!(refs(&dpb), [(0, S)]);
    assert_eq!(counts(&dpb, 0), (0, 3));
    p.poc_lsb = 2;
    p.delta_poc_bottom = 0;
    dpb.simulate(&at(&p, 1), &sps).unwrap();
    assert_eq!(counts(&dpb, 1), (2, 2));
}

/// Order count type 1 without a cycle of reference offsets: a frame's
/// expected count is 0, the non-reference offset on it for one that
/// isn't a reference, and the deltas on top.
#[test]
fn order_count_type_1_without_a_cycle_counts_from_0() {
    let (mut sps, _, mut p) = stream(1);
    sps.poc_type = 1;
    sps.offset_for_ref_frame = Vec::new();
    sps.offset_for_non_ref_pic = -5;
    sps.offset_for_top_to_bottom = 1;
    p.frame_num = 3;
    p.delta_poc = [3, 2];
    let mut dpb = Dpb::default();
    assert_eq!(dpb.compute_poc(&p, &sps), (3, 6, 0));
    p.nal_ref_idc = 0;
    assert_eq!(dpb.compute_poc(&p, &sps), (-2, 1, 0));
}

/// How many pictures may wait for output (none without the VUI's
/// restrictions, what they ask but no more than the buffer and 16), and
/// the surfaces that takes: references and waiting pictures (at most 32)
/// and 3 more.
#[test]
fn the_buffer_holds_the_references_and_what_waits() {
    let (mut sps, _, _) = stream(4);
    assert_eq!(buffer_size(&sps), (0, 7));
    sps.num_reorder_frames = Some(20);
    assert_eq!(buffer_size(&sps), (16, 23));
    sps.max_dec_frame_buffering = Some(2);
    assert_eq!(buffer_size(&sps), (2, 9));
    sps.num_ref_frames = 16;
    sps.num_reorder_frames = Some(16);
    sps.max_dec_frame_buffering = Some(16);
    assert_eq!(buffer_size(&sps), (16, 35));
    sps.num_ref_frames = 0;
    sps.num_reorder_frames = Some(3);
    sps.max_dec_frame_buffering = None;
    assert_eq!(buffer_size(&sps), (3, 6));
}
