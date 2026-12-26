// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Parameter sets as a peer may send them, without a GPU: scaling lists
//! and their fall-back rules, the VUI and its HRD parameters, the values
//! an SPS or PPS may not take, and when a slice starts a new picture.

use super::*;

/// How one scaling list is sent.
#[derive(Clone, Copy)]
enum L {
    /// Not sent: the fall-back rule gives it.
    Absent,
    /// Sent as "use the default list".
    UseDefault,
    /// Sent: every entry this value.
    Flat(u8),
}

/// Write `lists` as scaling_list()s go (a presence flag each).
fn lists(w: &mut TestBits, lists: &[L]) {
    for l in lists {
        match *l {
            L::Absent => w.bits(0, 1),
            L::UseDefault => {
                w.bits(1, 1);
                // The first entry 8 - 8 = 0: the default.
                w.se(-8);
            }
            L::Flat(v) => {
                w.bits(1, 1);
                // The first entry `v`, then 0: the rest repeat it.
                w.se(i32::from(v) - 8);
                w.se(-i32::from(v));
            }
        }
    }
}

/// An SPS, field by field (`Default`: baseline, 320x192, order count
/// type 2, one reference, nothing optional).
struct SpsW {
    profile: u8,
    id: u32,
    /// High profile: chroma_format_idc, bit depths - 8, lossless.
    high: (u32, u32, u32, bool),
    scaling: Option<Vec<L>>,
    log2_frame_num_minus4: u32,
    /// pic_order_cnt_type and what follows it.
    poc: fn(&mut TestBits),
    num_ref: u32,
    mbs: (u32, u32),
    crop: Option<[u32; 4]>,
    vui: Option<fn(&mut TestBits)>,
}

impl Default for SpsW {
    fn default() -> Self {
        SpsW {
            profile: 66,
            id: 0,
            high: (1, 0, 0, false),
            scaling: None,
            log2_frame_num_minus4: 0,
            poc: |w| w.ue(2),
            num_ref: 1,
            mbs: (20, 12),
            crop: None,
            vui: None,
        }
    }
}

impl SpsW {
    fn rbsp(&self) -> Vec<u8> {
        let mut w = TestBits::default();
        w.bits(0x67, 8);
        w.bits(u32::from(self.profile), 8);
        w.bits(0, 8);
        w.bits(40, 8);
        w.ue(self.id);
        if self.profile == 100 {
            let (chroma, luma, chroma_depth, lossless) = self.high;
            w.ue(chroma);
            w.ue(luma);
            w.ue(chroma_depth);
            w.bits(u32::from(lossless), 1);
            match &self.scaling {
                Some(l) => {
                    w.bits(1, 1);
                    lists(&mut w, l);
                }
                None => w.bits(0, 1),
            }
        }
        w.ue(self.log2_frame_num_minus4);
        (self.poc)(&mut w);
        w.ue(self.num_ref);
        w.bits(0, 1); // no gaps
        w.ue(self.mbs.0 - 1);
        w.ue(self.mbs.1 - 1);
        w.bits(1, 1); // frames only
        w.bits(1, 1); // direct_8x8_inference
        match self.crop {
            Some(c) => {
                w.bits(1, 1);
                for v in c {
                    w.ue(v);
                }
            }
            None => w.bits(0, 1),
        }
        match self.vui {
            Some(vui) => {
                w.bits(1, 1);
                vui(&mut w);
            }
            None => w.bits(0, 1),
        }
        w.finish()
    }

    fn parse(&self) -> P<Sps> {
        parse_sps(&self.rbsp())
    }
}

/// A PPS, field by field (`Default`: id 0 of SPS 0, CAVLC, one reference
/// in each list, nothing optional).
struct PpsW {
    id: u32,
    sps_id: u32,
    slice_groups: u32,
    l0: u32,
    qs: i32,
    chroma_offset: i32,
    /// transform_8x8_mode_flag, the scaling lists, the second chroma QP
    /// offset: the PPS's optional end.
    more: Option<(bool, Option<Vec<L>>, i32)>,
}

impl Default for PpsW {
    fn default() -> Self {
        PpsW {
            id: 0,
            sps_id: 0,
            slice_groups: 0,
            l0: 1,
            qs: 0,
            chroma_offset: 0,
            more: None,
        }
    }
}

impl PpsW {
    fn rbsp(&self) -> Vec<u8> {
        let mut w = TestBits::default();
        w.bits(0x68, 8);
        w.ue(self.id);
        w.ue(self.sps_id);
        w.bits(0, 2); // CAVLC, no bottom field order
        w.ue(self.slice_groups);
        w.ue(self.l0 - 1);
        w.ue(0); // l1: one
        w.bits(0, 3); // no weighted prediction
        w.se(0); // QP
        w.se(self.qs);
        w.se(self.chroma_offset);
        w.bits(0, 3);
        if let Some((t8, scaling, second)) = &self.more {
            w.bits(u32::from(*t8), 1);
            match scaling {
                Some(l) => {
                    w.bits(1, 1);
                    lists(&mut w, l);
                }
                None => w.bits(0, 1),
            }
            w.se(*second);
        }
        w.finish()
    }

    fn parse(&self, sps: &Sps) -> P<Pps> {
        parse_pps(&self.rbsp(), &|id| (id == sps.id).then(|| sps.clone()))
    }
}

/// A scaling list's entries: each a delta from the last (mod 256), and a
/// next of 0 repeating the last one to the end; 0 as the first one means
/// "use the default list".
#[test]
fn a_scaling_list_reads_its_deltas_to_the_end() {
    let read = |deltas: &[i32]| {
        let mut w = TestBits::default();
        for &d in deltas {
            w.se(d);
        }
        let d = w.finish();
        let mut out = [0u8; 16];
        let default = scaling_list(&mut Bits::new(&d, 0), &mut out).unwrap();
        (default, out)
    };
    let (default, out) = read(&[2, 3, -13]);
    assert!(!default);
    assert_eq!(out[..4], [10, 13, 13, 13]);
    assert!(out[3..].iter().all(|&v| v == 13));
    // Below 0 and past 255 the entries wrap round.
    let (_, out) = read(&[-10, 4, -2]);
    assert_eq!(out[..3], [254, 2, 2]);
    assert!(read(&[-8]).0, "use the default");
    // A list cut short is refused.
    let mut out = [0u8; 16];
    assert_eq!(
        scaling_list(&mut Bits::new(&[0x40], 0), &mut out),
        Err(ParseError::Invalid)
    );
}

const fn l4(v: u8) -> [u8; 16] {
    [v; 16]
}

const fn l8(v: u8) -> [u8; 64] {
    [v; 64]
}

/// The default lists throughout (Table 7-2).
fn defaults() -> Scaling {
    Scaling {
        l4: [
            DEFAULT_4X4_INTRA,
            DEFAULT_4X4_INTRA,
            DEFAULT_4X4_INTRA,
            DEFAULT_4X4_INTER,
            DEFAULT_4X4_INTER,
            DEFAULT_4X4_INTER,
        ],
        l8: [DEFAULT_8X8_INTRA, DEFAULT_8X8_INTER],
    }
}

/// A high-profile SPS's scaling matrix: a list sent, sent as "the
/// default", or not sent (fall-back rule A: the first of each kind takes
/// the default, the others the one before).
#[test]
fn an_sps_scaling_matrix_falls_back_by_rule_a() {
    let sps = |l: Vec<L>| {
        SpsW {
            profile: 100,
            scaling: Some(l),
            ..SpsW::default()
        }
        .parse()
        .unwrap()
        .scaling
        .unwrap()
    };
    use L::{Absent, Flat, UseDefault};
    let got = sps(vec![
        Flat(20),
        Absent,
        UseDefault,
        Flat(11),
        Absent,
        UseDefault,
        Flat(24),
        UseDefault,
    ]);
    assert_eq!(
        got.l4,
        [
            l4(20),
            l4(20),
            DEFAULT_4X4_INTRA,
            l4(11),
            l4(11),
            DEFAULT_4X4_INTER
        ]
    );
    assert_eq!(got.l8, [l8(24), DEFAULT_8X8_INTER]);
    // None sent: the defaults throughout.
    assert_eq!(sps(vec![Absent; 8]), defaults());
    // A high-profile SPS without a matrix: none (flat).
    let s = SpsW {
        profile: 100,
        ..SpsW::default()
    };
    assert_eq!(s.parse().unwrap().scaling, None);
}

/// A PPS's scaling matrix: lists not sent fall back on the SPS's (rule B)
/// when it has one, else on the defaults (rule A); without the 8x8
/// transform only six lists are sent and the 8x8 ones are the SPS's (or
/// the defaults); a PPS sending none keeps the SPS's.
#[test]
fn a_pps_scaling_matrix_falls_back_on_the_spss() {
    use L::{Absent, Flat, UseDefault};
    let with = SpsW {
        profile: 100,
        scaling: Some(vec![
            Flat(20),
            Absent,
            UseDefault,
            Flat(11),
            Absent,
            UseDefault,
            Flat(24),
            UseDefault,
        ]),
        ..SpsW::default()
    }
    .parse()
    .unwrap();
    let without = SpsW {
        profile: 100,
        ..SpsW::default()
    }
    .parse()
    .unwrap();
    let pps = |sps: &Sps, t8: bool, l: Option<Vec<L>>| {
        PpsW {
            more: Some((t8, l, -3)),
            ..PpsW::default()
        }
        .parse(sps)
        .unwrap()
    };
    // Rule B, with the 8x8 transform: eight lists.
    let p = pps(
        &with,
        true,
        Some(vec![
            Absent,
            Absent,
            Flat(30),
            Absent,
            Absent,
            Absent,
            Absent,
            Flat(40),
        ]),
    );
    assert!(p.transform_8x8);
    assert_eq!(p.second_chroma_qp_index_offset, -3);
    assert_eq!(
        p.scaling.l4,
        [l4(20), l4(20), l4(30), l4(11), l4(11), l4(11)]
    );
    assert_eq!(p.scaling.l8, [l8(24), l8(40)]);
    // Without it: six lists, the 8x8 ones the SPS's.
    let p = pps(&with, false, Some(vec![Absent; 6]));
    assert!(!p.transform_8x8);
    assert_eq!(
        p.scaling.l4,
        [l4(20), l4(20), l4(20), l4(11), l4(11), l4(11)]
    );
    assert_eq!(p.scaling.l8, [l8(24), DEFAULT_8X8_INTER]);
    // An SPS without a matrix: rule A, the defaults.
    assert_eq!(
        pps(&without, false, Some(vec![Absent; 6])).scaling,
        defaults()
    );
    let mut l = vec![Absent; 8];
    l[0] = Flat(50);
    let p = pps(&without, true, Some(l));
    assert_eq!(
        p.scaling.l4[..4],
        [l4(50), l4(50), l4(50), DEFAULT_4X4_INTER]
    );
    assert_eq!(p.scaling.l8, [DEFAULT_8X8_INTRA, DEFAULT_8X8_INTER]);
    // None sent: the SPS's matrix, or flat.
    assert_eq!(
        pps(&with, true, None).scaling,
        with.scaling.clone().unwrap()
    );
    assert_eq!(pps(&without, true, None).scaling, Scaling::FLAT);
}

/// A VUI with every part, in the order 7.3.2.1.1 sends them: an extended
/// sample aspect ratio, overscan, video signal type with colour
/// description, chroma location, timing, NAL and VCL HRD parameters (two
/// CPBs each), and bitstream restrictions with 2 frames reordered of 4.
fn every_part_of_a_vui(w: &mut TestBits) {
    w.bits(1, 1);
    w.bits(255, 8); // Extended_SAR
    w.bits(0x0001_0001, 32);
    w.bits(1, 1);
    w.bits(1, 1); // overscan_appropriate
    w.bits(1, 1);
    w.bits(0b0101, 4); // video_format, full range
    w.bits(1, 1);
    w.bits(0x01_0101, 24); // BT.709
    w.bits(1, 1);
    w.ue(1);
    w.ue(1);
    w.bits(1, 1);
    w.bits(1, 32);
    w.bits(60, 32);
    w.bits(1, 1); // fixed frame rate
    for _ in 0..2 {
        hrd_parameters(w, 2);
    }
    w.bits(0, 1); // low_delay_hrd
    w.bits(0, 1); // pic_struct_present
    restrictions(w, 2, 4);
}

fn hrd_parameters(w: &mut TestBits, cpbs: u32) {
    w.bits(1, 1); // present
    w.ue(cpbs - 1);
    w.bits(0x44, 8);
    for i in 0..cpbs {
        w.ue(1000 + i);
        w.ue(2000 + i);
        w.bits(0, 1);
    }
    w.bits(0x0f_ffff, 20);
}

fn restrictions(w: &mut TestBits, reorder: u32, buffering: u32) {
    w.bits(1, 1);
    w.bits(1, 1); // motion vectors over picture boundaries
    for v in [2, 1, 16, 16] {
        w.ue(v);
    }
    w.ue(reorder);
    w.ue(buffering);
}

/// The VUI is read for its bitstream restrictions (how many pictures wait
/// for output), past whatever parts come before them; a VUI cut short or
/// with too many CPBs leaves them unknown and the SPS taken.
#[test]
fn the_vui_is_read_past_each_part_to_its_restrictions() {
    let vui = |vui: fn(&mut TestBits)| {
        let s = SpsW {
            vui: Some(vui),
            ..SpsW::default()
        }
        .parse()
        .unwrap();
        assert!(s.vui);
        (s.num_reorder_frames, s.max_dec_frame_buffering)
    };
    assert_eq!(vui(every_part_of_a_vui), (Some(2), Some(4)));
    // An aspect ratio by its index, a video signal without a colour
    // description, VCL HRD parameters alone (still followed by
    // low_delay_hrd_flag).
    assert_eq!(
        vui(|w| {
            w.bits(1, 1);
            w.bits(1, 8); // 1:1
            w.bits(0, 1);
            w.bits(1, 1);
            w.bits(0b0101, 4);
            w.bits(0, 1);
            w.bits(0, 3); // no chroma location, timing, NAL HRD
            hrd_parameters(w, 1);
            w.bits(1, 1); // low_delay_hrd
            w.bits(0, 1);
            restrictions(w, 1, 3);
        }),
        (Some(1), Some(3))
    );
    // Neither HRD: no low_delay_hrd_flag.
    assert_eq!(
        vui(|w| {
            w.bits(0, 7);
            w.bits(0, 1); // pic_struct_present
            restrictions(w, 0, 1);
        }),
        (Some(0), Some(1))
    );
    // No restrictions.
    assert_eq!(
        vui(|w| {
            w.bits(0, 8);
            w.bits(0, 1);
        }),
        (None, None)
    );
    // 33 CPBs: past what HRD parameters may have.
    assert_eq!(
        vui(|w| {
            w.bits(0, 5);
            hrd_parameters(w, 33);
            w.bits(0, 3);
            restrictions(w, 2, 4);
        }),
        (None, None)
    );
    // Cut short after the aspect ratio's flag.
    assert_eq!(vui(|w| w.bits(1, 1)), (None, None));
}

/// What an SPS may not be: an id past 31, lossless coding, an order count
/// type past 2 or a cycle of more than 255 frames, frame_num or the order
/// count's LSBs in more than 16 bits, more than 16 references, more than
/// 160 macroblocks a side or 16000 in all, a crop of the whole picture.
/// Order count type 1 is read with its offsets, and a crop in chroma
/// samples (two pixels each).
#[test]
fn an_sps_out_of_range_is_refused_and_type_1_and_crops_read() {
    let invalid = |s: SpsW| assert_eq!(s.parse(), Err(ParseError::Invalid));
    invalid(SpsW {
        id: 32,
        ..SpsW::default()
    });
    assert_eq!(
        SpsW {
            profile: 100,
            high: (1, 0, 0, true),
            ..SpsW::default()
        }
        .parse(),
        Err(ParseError::Unsupported("lossless"))
    );
    let s = SpsW {
        id: 31,
        poc: |w| {
            w.ue(1);
            w.bits(0, 1);
            w.se(-5);
            w.se(7);
            w.ue(3);
            for v in [2, -4, 6] {
                w.se(v);
            }
        },
        ..SpsW::default()
    }
    .parse()
    .unwrap();
    assert_eq!(s.id, 31);
    assert_eq!(s.poc_type, 1);
    assert!(!s.delta_pic_order_always_zero);
    assert_eq!(
        (s.offset_for_non_ref_pic, s.offset_for_top_to_bottom),
        (-5, 7)
    );
    assert_eq!(s.offset_for_ref_frame, [2, -4, 6]);
    invalid(SpsW {
        poc: |w| {
            w.ue(1);
            w.bits(1, 1);
            w.se(0);
            w.se(0);
            w.ue(256);
        },
        ..SpsW::default()
    });
    invalid(SpsW {
        poc: |w| w.ue(3),
        ..SpsW::default()
    });
    invalid(SpsW {
        poc: |w| {
            w.ue(0);
            w.ue(13); // 17 bits
        },
        ..SpsW::default()
    });
    let s = SpsW {
        log2_frame_num_minus4: 12,
        poc: |w| {
            w.ue(0);
            w.ue(12);
        },
        num_ref: 16,
        ..SpsW::default()
    }
    .parse()
    .unwrap();
    assert_eq!((s.log2_max_frame_num, s.log2_max_poc_lsb), (16, 16));
    assert_eq!(s.num_ref_frames, 16);
    invalid(SpsW {
        log2_frame_num_minus4: 13,
        ..SpsW::default()
    });
    invalid(SpsW {
        num_ref: 17,
        ..SpsW::default()
    });
    for mbs in [(161, 10), (10, 161), (160, 101)] {
        assert_eq!(
            SpsW {
                mbs,
                ..SpsW::default()
            }
            .parse(),
            Err(ParseError::Unsupported("picture size")),
            "{mbs:?}"
        );
    }
    assert!(
        SpsW {
            mbs: (160, 100),
            ..SpsW::default()
        }
        .parse()
        .is_ok()
    );
    let s = SpsW {
        crop: Some([1, 2, 3, 4]),
        ..SpsW::default()
    }
    .parse()
    .unwrap();
    assert_eq!(s.crop, [2, 4, 6, 8]);
    assert_eq!((s.width(), s.height()), (314, 178));
    invalid(SpsW {
        crop: Some([80, 80, 0, 0]),
        ..SpsW::default()
    });
    invalid(SpsW {
        crop: Some([0, 0, 0, 96]),
        ..SpsW::default()
    });
}

/// What a PPS may not be: an id past 255 or an SPS id past 31, an SPS not
/// had, slice groups, more than 32 references in a list, QS or a chroma
/// QP offset out of range, the second chroma offset too; cut short in its
/// optional end.
#[test]
fn a_pps_out_of_range_is_refused() {
    let sps = SpsW::default().parse().unwrap();
    let parse = |w: PpsW| w.parse(&sps);
    let invalid = |w: PpsW| assert_eq!(parse(w), Err(ParseError::Invalid));
    assert!(
        parse(PpsW {
            id: 255,
            l0: 32,
            qs: 25,
            chroma_offset: -12,
            more: Some((false, None, 12)),
            ..PpsW::default()
        })
        .is_ok()
    );
    invalid(PpsW {
        id: 256,
        ..PpsW::default()
    });
    invalid(PpsW {
        sps_id: 32,
        ..PpsW::default()
    });
    invalid(PpsW {
        sps_id: 1,
        ..PpsW::default()
    });
    assert_eq!(
        parse(PpsW {
            slice_groups: 1,
            ..PpsW::default()
        }),
        Err(ParseError::Unsupported("slice groups (FMO)"))
    );
    invalid(PpsW {
        l0: 33,
        ..PpsW::default()
    });
    invalid(PpsW {
        qs: 26,
        ..PpsW::default()
    });
    invalid(PpsW {
        chroma_offset: 13,
        ..PpsW::default()
    });
    invalid(PpsW {
        more: Some((false, None, -13)),
        ..PpsW::default()
    });
    // A scaling list cut short.
    let mut rbsp = PpsW {
        more: Some((true, Some(vec![L::Flat(30); 8]), 0)),
        ..PpsW::default()
    }
    .rbsp();
    rbsp.truncate(rbsp.len() - 6);
    rbsp.push(0x80);
    assert_eq!(
        parse_pps(&rbsp, &|_| Some(sps.clone())),
        Err(ParseError::Invalid)
    );
}

/// A slice starts a new picture when any of 7.4.1.2.4's fields differ
/// from the slice before: frame_num, the PPS, being a reference or not
/// (not its nal_ref_idc as such), the order count's LSBs and deltas,
/// being IDR, and between IDR slices their idr_pic_id.
#[test]
fn a_new_picture_starts_where_its_first_slice_differs() {
    fn differs(a: &SliceHeader, f: impl Fn(&mut SliceHeader)) -> bool {
        let mut b = a.clone();
        f(&mut b);
        new_picture(a, &b)
    }
    let (_, pics) = headers(&fixture("baseline_cavlc.h264"));
    let mut a = pics[1].clone();
    assert!(!a.idr());
    a.nal_ref_idc = 2;
    assert!(!differs(&a, |_| {}));
    assert!(differs(&a, |b| b.frame_num += 1));
    assert!(differs(&a, |b| b.pps_id += 1));
    assert!(differs(&a, |b| b.nal_ref_idc = 0));
    assert!(!differs(&a, |b| b.nal_ref_idc = 1));
    assert!(differs(&a, |b| b.poc_lsb += 1));
    assert!(differs(&a, |b| b.delta_poc_bottom += 1));
    assert!(differs(&a, |b| b.delta_poc[0] += 1));
    assert!(differs(&a, |b| b.delta_poc[1] += 1));
    assert!(differs(&a, |b| b.nal_type = 5));
    // idr_pic_id counts between IDR slices only.
    assert!(!differs(&a, |b| b.idr_pic_id += 1));
    a.nal_type = 5;
    assert!(!differs(&a, |_| {}));
    assert!(differs(&a, |b| b.idr_pic_id += 1));
}

/// Order count type 1 with the bottom field's delta not sent (no bottom
/// field order in the PPS): only the top's is read.
#[test]
fn order_count_type_1_reads_only_the_deltas_sent() {
    let (mut sps, _) = headers(&fixture("baseline_cavlc.h264"));
    let pps = PpsW::default().parse(&sps).unwrap();
    sps.poc_type = 1;
    sps.delta_pic_order_always_zero = false;
    sps.log2_max_frame_num = 4;
    let mut w = TestBits::default();
    w.bits(0x65, 8);
    w.ue(0);
    w.ue(7); // I
    w.ue(0);
    w.bits(0, 4);
    w.ue(0); // idr_pic_id
    w.se(-9);
    w.bits(0, 2);
    w.se(0);
    let h = parse_slice_header(&w.finish(), &sps, &pps).unwrap();
    assert_eq!(h.delta_poc, [-9, 0]);
}

/// Odds and ends: an RBSP of zeros has no data (no stop bit), and a
/// picture's planes are I420's.
#[test]
fn an_rbsp_without_a_stop_bit_has_no_data_and_planes_are_i420s() {
    assert!(!Bits::new(&[0, 0, 0], 0).more_data());
    assert!(!Bits::new(&[], 0).more_data());
    assert!(Bits::new(&[0x40], 0).more_data());
    let p = Picture {
        width: 320,
        height: 180,
        y: Vec::new(),
        u: Vec::new(),
        v: Vec::new(),
    };
    assert_eq!(p.strides(), (320, 160, 160));
}
