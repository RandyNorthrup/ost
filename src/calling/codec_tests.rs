// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! H.264 encode and decode round trips through openh264.

use super::*;

const W: u32 = 64;
const H: u32 = 48;

/// An I420 frame: a horizontal luma ramp, flat chroma.
fn frame(shift: u8) -> Vec<u8> {
    let (w, h) = (W as usize, H as usize);
    let mut data = vec![128u8; w * h * 3 / 2];
    for y in 0..h {
        for x in 0..w {
            data[y * w + x] = ((x * 4) as u8).wrapping_add(shift);
        }
    }
    data
}

fn nal_types(nals: &[Vec<u8>]) -> Vec<u8> {
    nals.iter().map(|n| n[0] & 0x1F).collect()
}

/// Decodes NAL units in turn; the last frame the decoder gave.
fn decode_all(dec: &mut H264Decoder, nals: &[Vec<u8>]) -> Option<DecodedFrame> {
    let mut last = None;
    for nal in nals {
        if let Some(f) = dec.decode(nal).unwrap() {
            last = Some(f);
        }
    }
    last
}

#[test]
fn a_realtime_encoder_starts_with_a_keyframe_that_decodes_to_the_frame() {
    let mut enc = H264Encoder::new_realtime(W, H, 30.0, 300, 60, u32::MAX).unwrap();
    let nals = enc.encode(&frame(0)).unwrap();
    let types = nal_types(&nals);
    // SPS, PPS and an IDR slice, without Annex B start codes.
    assert!(types.contains(&7), "{types:?}");
    assert!(types.contains(&8), "{types:?}");
    assert!(types.contains(&5), "{types:?}");
    assert!(nals.iter().all(|n| !n.starts_with(&[0, 0, 1])));

    let mut dec = H264Decoder::new().unwrap();
    let got = decode_all(&mut dec, &nals).expect("a decoded frame");
    assert_eq!((got.width, got.height), (W, H));
    assert_eq!(got.data.len(), (W * H * 3 / 2) as usize);
    // The picture survives the lossy round trip roughly: the ramp rises
    // from left to right and the chroma stays grey.
    let row = &got.data[(H as usize / 2) * W as usize..][..W as usize];
    assert!(row[W as usize - 4] > row[4] + 100, "{row:?}");
    let u = got.data[(W * H) as usize + 10];
    assert!((u as i32 - 128).abs() < 10, "u = {u}");

    // The next frame is a P frame (no new IDR) until a keyframe is forced.
    let p = nal_types(&enc.encode(&frame(8)).unwrap());
    assert!(!p.contains(&5), "{p:?}");
    enc.force_keyframe();
    enc.set_bitrate(200);
    let k = nal_types(&enc.encode(&frame(16)).unwrap());
    assert!(k.contains(&5), "{k:?}");
}

#[test]
fn a_plain_encoder_encodes_and_short_frames_are_refused() {
    let mut enc = H264Encoder::new(W, H, 15.0, 200).unwrap();
    let err = enc.encode(&[0u8; 100]).unwrap_err();
    assert_eq!(
        format!("{err}"),
        format!("YUV frame too small: 100 bytes, expected {}", W * H * 3 / 2)
    );
    let nals = enc.encode(&frame(0)).unwrap();
    assert!(!nals.is_empty());
    let mut dec = H264Decoder::new().unwrap();
    assert!(decode_all(&mut dec, &nals).is_some());
}

#[test]
fn the_decoder_waits_for_parameter_sets_and_survives_garbage() {
    let mut dec = H264Decoder::new().unwrap();
    // Nothing to show from a lone PPS-less slice or from junk.
    assert!(dec.decode(&[0x65, 0x88, 0x80, 0x00]).unwrap().is_none());
    assert!(dec.decode(&[0xFF; 16]).unwrap().is_none());
    // A real stream still decodes afterwards.
    let mut enc = H264Encoder::new_realtime(W, H, 30.0, 300, 30, u32::MAX).unwrap();
    let nals = enc.encode(&frame(0)).unwrap();
    assert!(decode_all(&mut dec, &nals).is_some());
}

#[test]
fn start_codes_are_stripped_in_both_lengths() {
    assert_eq!(strip_start_code(&[0, 0, 0, 1, 0x67, 1]), &[0x67, 1]);
    assert_eq!(strip_start_code(&[0, 0, 1, 0x68]), &[0x68]);
    assert_eq!(strip_start_code(&[0x65, 0, 0, 1]), &[0x65, 0, 0, 1]);
    assert_eq!(strip_start_code(&[]), &[] as &[u8]);
}

#[test]
fn raw_frames_expose_their_planes() {
    let data: Vec<u8> = (0..(8 * 4 * 3 / 2)).map(|i| i as u8).collect();
    let raw = RawI420 {
        data: &data,
        width: 8,
        height: 4,
    };
    assert_eq!(raw.dimensions(), (8, 4));
    assert_eq!(raw.strides(), (8, 4, 4));
    assert_eq!(raw.y().len(), 32);
    assert_eq!(raw.u(), &data[32..40]);
    assert_eq!(raw.v(), &data[40..48]);
}

#[test]
fn frame_sizes_are_worked_out_without_wrapping() {
    assert_eq!(i420_len(64, 48), Some(64 * 48 * 3 / 2));
    // 65536 x 65536 wraps to 0 in u32; in usize it is the real size.
    assert_eq!(i420_len(65536, 65536), Some(65536 * 65536 * 3 / 2));
    assert_eq!(i420_len(0, 48), Some(0));
}

// A busy picture (TASK-1176): what a snowy camera gives an encoder.
const SW: u32 = 640;
const SH: u32 = 360;
const SNOW_FRAMES: usize = 90;
const SNOW_KBPS: u32 = 1125;
const SNOW_EVERY: u32 = 60;

/// A snowy frame, as GStreamer's "snow" test pattern: every pixel's luma
/// random in every frame (xorshift from `seed`), chroma grey.
pub(in crate::calling) fn snow_of(w: u32, h: u32, seed: &mut u64) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut data = vec![128u8; w * h * 3 / 2];
    for p in &mut data[..w * h] {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *p = (*seed >> 24) as u8;
    }
    data
}

fn snow(seed: &mut u64) -> Vec<u8> {
    snow_of(SW, SH, seed)
}

/// The frames of the snowy clip an encoder made keyframes (an IDR slice),
/// each frame's bytes, and the frames `force` asked one for first.
fn snow_keyframes(enc: &mut H264Encoder, force: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let mut seed = 0x1176_u64;
    let (mut keys, mut sizes) = (Vec::new(), Vec::new());
    for i in 0..SNOW_FRAMES {
        if force.contains(&i) {
            enc.force_keyframe();
        }
        let nals = enc.encode(&snow(&mut seed)).unwrap();
        if nal_types(&nals).contains(&5) {
            keys.push(i);
        }
        sizes.push(nals.iter().map(Vec::len).sum());
    }
    (keys, sizes)
}

fn soft(scene_change_detect: bool) -> H264Encoder {
    H264Encoder {
        backend: Backend::Soft(Box::new(
            soft_encoder(30.0, SNOW_KBPS, SNOW_EVERY, scene_change_detect).unwrap(),
        )),
        width: SW,
        height: SH,
        realtime: Some((30.0, SNOW_KBPS, SNOW_EVERY)),
        qp_parser: SliceQpParser::default(),
        last_qp: None,
    }
}

/// kbit/s of frames `from..` of a 30 fps clip.
fn kbps_from(sizes: &[usize], from: usize) -> f64 {
    let bits = sizes[from..].iter().sum::<usize>() * 8;
    bits as f64 / 1000.0 / ((sizes.len() - from) as f64 / 30.0)
}

#[test]
fn scene_change_detection_makes_keyframes_of_a_snowy_picture() {
    let (on, on_sizes) = snow_keyframes(&mut soft(true), &[]);
    let (off, off_sizes) = snow_keyframes(&mut soft(false), &[]);
    let largest = |sizes: &[usize]| sizes.iter().max().copied().unwrap_or(0) / 1000;
    eprintln!(
        "snow {SW}x{SH}, {SNOW_FRAMES} frames, period {SNOW_EVERY}, {SNOW_KBPS} kbit/s: \
         detection on: {} IDRs at {on:?}, largest frame {} kB, {:.0} kbit/s from frame 30; \
         off: {} IDRs at {off:?}, largest frame {} kB, {:.0} kbit/s from frame 30",
        on.len(),
        largest(&on_sizes),
        kbps_from(&on_sizes, 30),
        off.len(),
        largest(&off_sizes),
        kbps_from(&off_sizes, 30),
    );
    // On, the encoder makes keyframes of its own between the period's.
    assert!(on.len() > 2, "detection on: {on:?}");
    assert_eq!(off, [0, 60], "detection off");
}

/// The camera clip's cut: off the period (60), so no keyframe of the
/// period's lands on it.
const CUT: usize = 45;

/// A calm camera picture (drawn: soft gradients, a few shapes, one moving
/// slowly, a sensor's +-3 noise in luma), cut to another one at `CUT`.
fn webcam(i: usize, seed: &mut u64) -> Vec<u8> {
    let (w, h) = (SW as usize, SH as usize);
    let mut d = vec![128u8; w * h * 3 / 2];
    let other = i >= CUT;
    let (cx, cy) = (200 + i * 2, 180);
    for y in 0..h {
        for x in 0..w {
            let mut v = if other {
                60 + (x * 120 / w) as i32
            } else {
                90 + (y * 100 / h) as i32
            };
            let (dx, dy) = (x as i32 - cx as i32, y as i32 - cy);
            if dx * dx + dy * dy < 60 * 60 {
                v = if other { 210 } else { 180 };
            }
            if !other && x > 420 && x < 560 && y > 60 && y < 300 {
                v = 50 + ((y / 20) % 2) as i32 * 40;
            }
            if other && x > 40 && x < 200 && y > 200 && y < 340 {
                v = 30;
            }
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            v += ((*seed >> 24) % 7) as i32 - 3;
            d[y * w + x] = v.clamp(0, 255) as u8;
        }
    }
    let (cw, ch) = (w / 2, h / 2);
    for y in 0..ch {
        for x in 0..cw {
            d[w * h + y * cw + x] = if other {
                110
            } else {
                120 + (x * 20 / cw) as u8
            };
            d[w * h + cw * ch + y * cw + x] = if other { 150 } else { 135 };
        }
    }
    d
}

/// PSNR of the luma of `got` against `want`, in dB.
fn luma_psnr(got: &[u8], want: &[u8]) -> f64 {
    let n = (SW * SH) as usize;
    let mse = got[..n]
        .iter()
        .zip(&want[..n])
        .map(|(&a, &b)| (f64::from(a) - f64::from(b)).powi(2))
        .sum::<f64>()
        / n as f64;
    if mse == 0.0 {
        99.0
    } else {
        10.0 * (255.0f64 * 255.0 / mse).log10()
    }
}

#[test]
fn a_call_encoder_holds_its_rate_on_a_camera_picture_and_a_cut_reads_without_a_keyframe() {
    let mut enc = H264Encoder::new_realtime(SW, SH, 30.0, SNOW_KBPS, SNOW_EVERY, u32::MAX).unwrap();
    let mut dec = H264Decoder::new().unwrap();
    let mut seed = 0x1176_u64;
    let (mut keys, mut sizes, mut psnr) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..SNOW_FRAMES {
        let want = webcam(i, &mut seed);
        let nals = enc.encode(&want).unwrap();
        if nal_types(&nals).contains(&5) {
            keys.push(i);
        }
        sizes.push(nals.iter().map(Vec::len).sum::<usize>());
        let got = decode_all(&mut dec, &nals).expect("a decoded frame");
        psnr.push(luma_psnr(&got.data, &want));
    }
    let kbps = kbps_from(&sizes, 30);
    eprintln!(
        "a camera picture at {SNOW_KBPS} kbit/s: {kbps:.0} kbit/s from frame 30, keyframes at {keys:?}; \
         luma PSNR at the cut (frame {CUT}) {:.1} dB, five frames on {:.1}",
        psnr[CUT],
        psnr[CUT + 5]
    );
    // No keyframe of the encoder's own at the cut: the period's only.
    assert_eq!(keys, [0, 60]);
    // Measured on linuxlt 2026-12-26: 0.99x the target, the cut 42.8 dB
    // and 41.8 five frames on (the clip's +-3 noise holds any PSNR near 42).
    assert!(
        kbps <= f64::from(SNOW_KBPS) * 1.2,
        "{kbps:.0} kbit/s against {SNOW_KBPS}"
    );
    assert!(psnr[CUT] >= 34.0, "the cut: {:.1} dB", psnr[CUT]);
    assert!(
        psnr[CUT + 5] >= 38.0,
        "five frames on: {:.1} dB",
        psnr[CUT + 5]
    );
}

#[test]
fn a_call_encoder_makes_keyframes_of_a_snowy_picture_only_at_its_period_or_when_asked() {
    let mut enc = H264Encoder::new_realtime(SW, SH, 30.0, SNOW_KBPS, SNOW_EVERY, u32::MAX).unwrap();
    assert!(!enc.is_hardware());
    let (keys, _) = snow_keyframes(&mut enc, &[75]);
    assert_eq!(keys, [0, 60, 75], "the period's and the one asked for");
}

/// The seven bars of 75 % SMPTE colour bars in BT.601 (Y, U, V).
const BARS: [(u8, u8, u8); 7] = [
    (180, 128, 128),
    (162, 44, 142),
    (131, 156, 44),
    (112, 72, 58),
    (84, 184, 198),
    (65, 100, 212),
    (35, 212, 114),
];

/// BT.601 75% SMPTE colour bars: top 2/3 seven bars, middle castellations,
/// bottom row with a moving snow box in the bottom-right corner (as GStreamer's
/// `smpte` test pattern).
pub(in crate::calling) fn smpte_colour_bars(w: u32, h: u32, seed: &mut u64) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let mut d = vec![128u8; wu * hu * 3 / 2];
    let mid: [(u8, u8, u8); 7] = [
        (35, 212, 114),
        (16, 128, 128),
        (84, 184, 198),
        (16, 128, 128),
        (131, 156, 44),
        (16, 128, 128),
        (180, 128, 128),
    ];
    let y_top = hu * 2 / 3;
    let y_mid = hu * 3 / 4;
    for y in 0..hu {
        for x in 0..wu {
            d[y * wu + x] = if y < y_top {
                BARS[(x * 7 / wu).min(6)].0
            } else if y < y_mid {
                mid[(x * 7 / wu).min(6)].0
            } else if x >= wu * 3 / 4 {
                *seed ^= *seed << 13;
                *seed ^= *seed >> 7;
                *seed ^= *seed << 17;
                ((*seed >> 24) & 0xff) as u8
            } else {
                16
            };
        }
    }
    let (cw, ch) = (wu / 2, hu / 2);
    for y in 0..ch {
        let fy = y * 2;
        for x in 0..cw {
            let fx = x * 2;
            let (_, u, v) = if fy < y_top {
                BARS[(fx * 7 / wu).min(6)]
            } else if fy < y_mid {
                mid[(fx * 7 / wu).min(6)]
            } else {
                (16, 128, 128)
            };
            d[wu * hu + y * cw + x] = u;
            d[wu * hu + cw * ch + y * cw + x] = v;
        }
    }
    d
}

/// Colour bars blended with 10 % snow in luma (the control picture that keeps
/// to its target rate at all sizes from 960x540 down to 320x180).
pub(in crate::calling) fn bars_with_ten_percent_snow(w: u32, h: u32, seed: &mut u64) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let mut d = vec![128u8; wu * hu * 3 / 2];
    for y in 0..hu {
        for x in 0..wu {
            let b = i32::from(BARS[(x * 7 / wu).min(6)].0);
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            let r = ((*seed >> 24) & 0xff) as i32;
            d[y * wu + x] = ((b * 90 + r * 10) / 100).clamp(0, 255) as u8;
        }
    }
    let (cw, ch) = (wu / 2, hu / 2);
    for y in 0..ch {
        for x in 0..cw {
            let (_, u, v) = BARS[(x * 2 * 7 / wu).min(6)];
            d[wu * hu + y * cw + x] = u;
            d[wu * hu + cw * ch + y * cw + x] = v;
        }
    }
    d
}

#[test]
fn smpte_colour_bars_hold_their_target_rate() {
    let mut seed = 0x1194_u64;
    for (w, h, kbps) in [(960, 540, 1125), (640, 360, 575)] {
        let mut enc = H264Encoder::new_realtime(w, h, 30.0, kbps, 60, u32::MAX).unwrap();
        let mut sizes = Vec::new();
        for _ in 0..90 {
            let nals = enc.encode(&smpte_colour_bars(w, h, &mut seed)).unwrap();
            sizes.push(nals.iter().map(Vec::len).sum::<usize>());
        }
        let sent = kbps_from(&sizes, 30);
        assert!(
            sent <= f64::from(kbps) * 1.2,
            "SMPTE bars {w}x{h}@{kbps}k overshot target: {sent:.0} kbit/s"
        );
    }
}

#[test]
fn raised_max_qp_cuts_snow_overshoot_while_control_holds_rate() {
    let mut enc = H264Encoder::new_realtime(SW, SH, 30.0, 575, 60, u32::MAX).unwrap();
    let mut seed = 0x1194_u64;
    let mut sizes = Vec::new();
    for _ in 0..90 {
        let nals = enc.encode(&snow(&mut seed)).unwrap();
        sizes.push(nals.iter().map(Vec::len).sum::<usize>());
    }
    let snow_kbps = kbps_from(&sizes, 30);
    // With QP capped at 42, 640x360@575k snow sends ~16000 kbit/s; raising
    // max QP to 51 drops it under 4500 kbit/s (~3500 kbit/s).
    assert!(
        snow_kbps < 4500.0,
        "snow at 640x360@575k should drop with max QP 51, got {snow_kbps:.0} kbit/s"
    );

    // Control (colour bars with 10% snow) stays on target.
    for (w, h, kbps) in [(960, 540, 1125), (640, 360, 575), (320, 180, 93)] {
        let mut enc = H264Encoder::new_realtime(w, h, 30.0, kbps, 60, u32::MAX).unwrap();
        let mut sizes = Vec::new();
        for _ in 0..90 {
            let nals = enc
                .encode(&bars_with_ten_percent_snow(w, h, &mut seed))
                .unwrap();
            sizes.push(nals.iter().map(Vec::len).sum::<usize>());
        }
        let sent = kbps_from(&sizes, 30);
        assert!(
            sent <= f64::from(kbps) * 1.3,
            "control bars+10%snow {w}x{h}@{kbps}k overshot: {sent:.0} kbit/s"
        );
    }
}

#[test]
fn set_bitrate_takes_effect_when_raised_above_initial_rate() {
    let mut enc = H264Encoder::new_realtime(SW, SH, 30.0, 160, 60, u32::MAX).unwrap();
    let mut seed = 0x1194_u64;
    let mut before = Vec::new();
    for _ in 0..60 {
        let nals = enc
            .encode(&bars_with_ten_percent_snow(SW, SH, &mut seed))
            .unwrap();
        before.push(nals.iter().map(Vec::len).sum::<usize>());
    }
    let before_kbps = kbps_from(&before, 30);
    assert!(
        before_kbps <= 220.0,
        "initial 160 kbit/s encoder sent {before_kbps:.0} kbit/s"
    );

    enc.set_bitrate(575);
    let mut after = Vec::new();
    for _ in 0..120 {
        let nals = enc
            .encode(&bars_with_ten_percent_snow(SW, SH, &mut seed))
            .unwrap();
        after.push(nals.iter().map(Vec::len).sum::<usize>());
    }
    let after_kbps = kbps_from(&after, 60);
    assert!(
        (480.0..=680.0).contains(&after_kbps),
        "raised bitrate 160->575 kbit/s must take effect, got {after_kbps:.0} kbit/s"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn encoded_frames_report_their_slice_qp() {
    let mut ctrl = H264Encoder::new_realtime(SW, SH, 30.0, 575, 60, u32::MAX).unwrap();
    assert_eq!(ctrl.last_qp(), None);
    let mut seed = 0x1194_u64;
    let mut ctrl_qps = Vec::new();
    for _ in 0..30 {
        let _ = ctrl
            .encode(&bars_with_ten_percent_snow(SW, SH, &mut seed))
            .unwrap();
        let qp = ctrl.last_qp().expect("control frame slice QP");
        assert!((12..=51).contains(&qp), "OpenH264 QP range: {qp}");
        ctrl_qps.push(qp);
    }
    assert!(
        ctrl_qps.iter().all(|&q| q <= 40),
        "bars+10%snow control should stay well below the QP 51 stop: {ctrl_qps:?}"
    );

    let mut busy = H264Encoder::new_realtime(SW, SH, 30.0, 575, 60, u32::MAX).unwrap();
    let mut busy_qps = Vec::new();
    for _ in 0..30 {
        let _ = busy.encode(&snow(&mut seed)).unwrap();
        let qp = busy.last_qp().expect("snow frame slice QP");
        assert!((12..=51).contains(&qp), "OpenH264 QP range: {qp}");
        busy_qps.push(qp);
    }
    assert!(
        busy_qps[10..].iter().all(|&q| q >= 49),
        "full snow must reach OpenH264's raised QP 51 stop: {busy_qps:?}"
    );
}
