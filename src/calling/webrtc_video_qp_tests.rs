// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! QP-stop and rate-overshoot camera quality scaling tests (TASK-1194).
//!
//! All tests advance synthetic `Instant` timestamps at deterministic frame
//! intervals and never sleep or depend on wall-clock speed.

use super::super::codec::h264_tests::{
    bars_with_ten_percent_snow, smpte_colour_bars, snow_of as full_snow_frame,
};
use super::*;
use std::time::{Duration, Instant};

const FRAME_30FPS: Duration = Duration::from_micros(33_333);

#[derive(Clone, Copy)]
struct Synthetic {
    qp: u8,
    rate_pct: u32,
    target_kbps: u32,
    fps: u32,
    size: (u32, u32),
}

fn bytes_at_pct(target_kbps: u32, fps: u32, pct: u32) -> usize {
    (u64::from(target_kbps) * 1000 * u64::from(pct) / 100 / 8 / u64::from(fps)) as usize
}

/// Feed `n` synthetic frames spaced by `step` starting at `*t`, advancing `*t`
/// after each frame. Returns every step change observed.
fn feed(
    s: &mut BitrateScaler,
    t: &mut Instant,
    n: usize,
    step: Duration,
    f: Synthetic,
) -> Vec<usize> {
    let bytes = bytes_at_pct(f.target_kbps, f.fps, f.rate_pct);
    let mut changes = Vec::new();
    for _ in 0..n {
        if let Some(level) = s.note_frame_at(f.qp, bytes, f.target_kbps, f.fps, f.size, *t) {
            changes.push(level);
        }
        *t += step;
    }
    changes
}

#[test]
fn qp_stop_and_rate_overshoot_step_down_after_initial_then_hold() {
    let mut s = BitrateScaler::new();
    let mut t = Instant::now();
    let busy_720 = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 1000,
        fps: 30,
        size: (1280, 720),
    };

    // 59 frames (~1.97 s): below the 60-frame (1 GOP) window and 2 s hold.
    assert!(feed(&mut s, &mut t, 59, FRAME_30FPS, busy_720).is_empty());
    assert_eq!(s.level(), 0);

    // Crossing 60 frames and 2 s steps down to 960x540 (level 1).
    assert_eq!(feed(&mut s, &mut t, 3, FRAME_30FPS, busy_720), vec![1]);
    assert_eq!((s.level(), s.qp_level(), s.max_fs()), (1, 1, 2040));

    // After the first downscale, fast_rampup is off: 4.5 s (135 frames) at
    // QP 51 and 200% rate is still under QP_HOLD (5 s).
    let busy_540 = Synthetic {
        size: (960, 540),
        ..busy_720
    };
    assert!(feed(&mut s, &mut t, 135, FRAME_30FPS, busy_540).is_empty());
    assert_eq!(s.level(), 1);

    // Crossing 5 s steps down once more to 640x360 (level 2).
    assert_eq!(feed(&mut s, &mut t, 20, FRAME_30FPS, busy_540), vec![2]);
    assert_eq!((s.level(), s.qp_level(), s.max_fs()), (2, 2, 920));
}

#[test]
fn qp_stop_without_overshoot_and_overshoot_without_qp_stop_stay_put() {
    let mut t = Instant::now();

    // QP at 51 stop, but rate fits (105% of target): must NOT step down.
    let mut s = BitrateScaler::new();
    let high_qp_fitting = Synthetic {
        qp: 51,
        rate_pct: 105,
        target_kbps: 575,
        fps: 30,
        size: (640, 360),
    };
    assert!(feed(&mut s, &mut t, 300, FRAME_30FPS, high_qp_fitting).is_empty());
    assert_eq!(s.level(), 0);

    // Rate over target (200%), but QP well below the 51 stop (QP 36): must NOT step down.
    let mut s = BitrateScaler::new();
    let over_low_qp = Synthetic {
        qp: 36,
        rate_pct: 200,
        target_kbps: 575,
        fps: 30,
        size: (640, 360),
    };
    assert!(feed(&mut s, &mut t, 300, FRAME_30FPS, over_low_qp).is_empty());
    assert_eq!(s.level(), 0);
}

#[test]
fn fitting_rate_at_high_qp_does_not_flap_back_up() {
    let mut s = BitrateScaler::new();
    let mut t = Instant::now();

    // Step down from 960x540 to 640x360 on QP 51 + 200% rate.
    let over = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 500,
        fps: 30,
        size: (960, 540),
    };
    assert_eq!(feed(&mut s, &mut t, 65, FRAME_30FPS, over), vec![2]);

    // After stepping down, the busy picture fits its rate (108%) but still
    // rides near the QP stop (QP 49): even with a 2500 kbit/s bitrate
    // estimate for 30 s, it must neither step up (flap) nor step down.
    let bytes = bytes_at_pct(500, 30, 108);
    for i in 0..900 {
        if i % 30 == 0 {
            assert_eq!(s.note_at(2500, 30, t), None);
        }
        assert_eq!(s.note_frame_at(49, bytes, 500, 30, (640, 360), t), None);
        t += FRAME_30FPS;
    }
    assert_eq!((s.level(), s.qp_level()), (2, 2));
}

#[test]
fn fitting_rate_with_low_qp_steps_back_up_only_after_hold_and_blip_resets_wait() {
    let mut s = BitrateScaler::new();
    let mut t = Instant::now();

    // Step down to level 1 (960x540).
    let over = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 1000,
        fps: 30,
        size: (1280, 720),
    };
    assert_eq!(feed(&mut s, &mut t, 65, FRAME_30FPS, over), vec![1]);

    // Rate fits (100%) and QP = 34 (<= QP_UP = 37) for 4.5 s (135 frames): not long enough.
    let fit = Synthetic {
        qp: 34,
        rate_pct: 100,
        target_kbps: 1000,
        fps: 30,
        size: (960, 540),
    };
    assert!(feed(&mut s, &mut t, 135, FRAME_30FPS, fit).is_empty());
    assert_eq!(s.level(), 1);

    // Brief busy burst pushes the 60-frame window over QP_UP and resets the hold.
    let blip = Synthetic {
        qp: 50,
        rate_pct: 150,
        ..fit
    };
    assert!(feed(&mut s, &mut t, 20, FRAME_30FPS, blip).is_empty());
    assert_eq!(s.level(), 1);

    // 49 frames are needed for the 60-frame FIFO window to evict enough of
    // the blip to drop back <= 37; holding another 136 frames (~4.5 s) is
    // still under QP_HOLD (5 s).
    assert!(feed(&mut s, &mut t, 185, FRAME_30FPS, fit).is_empty());
    assert_eq!(s.level(), 1);

    // Crossing the full 5 s hold steps back up to level 0.
    assert_eq!(feed(&mut s, &mut t, 25, FRAME_30FPS, fit), vec![0]);
    assert_eq!((s.level(), s.qp_level(), s.max_fs()), (0, 0, 0));
}

#[test]
fn smaller_capture_size_steps_straight_to_next_smaller_and_stops_at_floor() {
    let mut s = BitrateScaler::new();
    let mut t = Instant::now();

    // 640x360 (920 MBs) while level == 0 skips 2040 and 920 -> level 3 (480x270).
    let over_360 = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 575,
        fps: 30,
        size: (640, 360),
    };
    assert_eq!(feed(&mut s, &mut t, 65, FRAME_30FPS, over_360), vec![3]);
    assert_eq!(s.max_fs(), 510);

    // At 480x270, another sustained overshoot steps to 320x180 (level 4, 240 MBs).
    let over_270 = Synthetic {
        size: (480, 270),
        ..over_360
    };
    assert_eq!(feed(&mut s, &mut t, 160, FRAME_30FPS, over_270), vec![4]);
    assert_eq!(s.max_fs(), 240);

    // Already at 320x180: never steps further.
    let over_180 = Synthetic {
        size: (320, 180),
        ..over_360
    };
    assert!(feed(&mut s, &mut t, 200, FRAME_30FPS, over_180).is_empty());
    assert_eq!(s.level(), 4);
}

#[test]
fn qp_and_bitrate_levels_compose_without_overriding_tighter_cap() {
    // Held to level 2 (640x360) by bitrate (300 kbit/s).
    let mut s = BitrateScaler::starting_at(Some(300), 30);
    let mut t = Instant::now();

    let over_360 = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 300,
        fps: 30,
        size: (640, 360),
    };
    assert_eq!(feed(&mut s, &mut t, 65, FRAME_30FPS, over_360), vec![3]);
    assert_eq!((s.level(), s.bitrate_level(), s.qp_level()), (3, 2, 3));

    // Fitting rate + low QP relaxes qp_level to 0 while bitrate keeps level at 2.
    let fit_270 = Synthetic {
        qp: 30,
        rate_pct: 100,
        target_kbps: 300,
        fps: 30,
        size: (480, 270),
    };
    assert_eq!(feed(&mut s, &mut t, 500, FRAME_30FPS, fit_270), vec![2]);
    assert_eq!((s.level(), s.bitrate_level(), s.qp_level()), (2, 2, 0));

    // Conversely: high bitrate recovers bitrate_level to 0 while qp_level holds 2.
    let mut s = BitrateScaler::starting_at(Some(600), 30);
    let mut t = Instant::now();
    let over_540 = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 600,
        fps: 30,
        size: (960, 540),
    };
    assert_eq!(feed(&mut s, &mut t, 65, FRAME_30FPS, over_540), vec![2]);
    for _ in 0..40 {
        assert_eq!(s.note_at(2500, 30, t), None);
        t += Duration::from_secs(1);
    }
    assert_eq!((s.level(), s.bitrate_level(), s.qp_level()), (2, 0, 2));
}

/// `n` pictures of a camera giving half the call's 30 fps: each with
/// `rate_pct` % of one frame's budget, then (with `fills`) the same picture
/// sent again for nothing. Returns every step change observed.
fn feed_half_rate(
    s: &mut BitrateScaler,
    t: &mut Instant,
    n: usize,
    f: Synthetic,
    fills: bool,
) -> Vec<usize> {
    let bytes = bytes_at_pct(f.target_kbps, f.fps, f.rate_pct);
    let mut changes = Vec::new();
    for _ in 0..n {
        changes.extend(s.note_frame_at(f.qp, bytes, f.target_kbps, f.fps, f.size, *t));
        if fills {
            s.note_fill(0, f.target_kbps, f.fps);
        }
        *t += FRAME_30FPS * 2;
    }
    changes
}

/// A 1:1 call's camera of 15 fps is filled to 30 (TASK-1007): the encoder
/// gives each new picture what the fill after it doesn't need. Twice one
/// frame's budget in every other frame is the target's rate.
#[test]
fn a_filled_cameras_pictures_count_with_their_fills() {
    let busy = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 1000,
        fps: 30,
        size: (1280, 720),
    };
    let mut t = Instant::now();
    let mut s = BitrateScaler::new();
    // At its rate with its fills: no step down, however high the QP.
    assert!(feed_half_rate(&mut s, &mut t, 300, busy, true).is_empty());
    // (The same pictures without them are twice the target.)
    let mut s = BitrateScaler::new();
    assert_eq!(feed_half_rate(&mut s, &mut t, 60, busy, false), vec![1]);

    // A step down is taken back once the QP is low, filled or not.
    let calm = Synthetic {
        qp: 30,
        size: (960, 540),
        ..busy
    };
    assert_eq!(feed_half_rate(&mut s, &mut t, 160, calm, true), vec![0]);

    // A fill without a camera picture before it counts for nothing.
    let mut s = BitrateScaler::new();
    s.note_fill(100_000, 1000, 30);
    assert_eq!((s.qp_sent_bits, s.qp_target_bits), (0, 0));
}

/// The send loop's part: every picture's bits reach the scaler, the camera's
/// own once and the fills' once, and it starts anew where they do.
#[test]
fn the_send_loop_notes_its_pictures_and_its_fills() {
    let src = include_str!("webrtc_video.rs");
    let send_loop = &src[src.find("fn send_loop(").unwrap()..];
    assert_eq!(send_loop.matches("scaler.note_frame_at(").count(), 1);
    assert_eq!(send_loop.matches("scaler.note_fill(").count(), 1);
    // Nothing from before a new encoder or a hold decides after it.
    assert_eq!(send_loop.matches("scaler.clear_qp();").count(), 2);
}

#[test]
fn clear_qp_resets_window_and_timers() {
    let mut s = BitrateScaler::new();
    let bytes = bytes_at_pct(500, 30, 200);
    let mut t = Instant::now();
    assert_eq!(s.note_frame_at(51, bytes, 500, 30, (960, 540), t), None);
    s.clear_qp();
    let over = Synthetic {
        qp: 51,
        rate_pct: 200,
        target_kbps: 500,
        fps: 30,
        size: (960, 540),
    };
    assert!(feed(&mut s, &mut t, 59, FRAME_30FPS, over).is_empty());
    s.clear_qp();
    assert!(feed(&mut s, &mut t, 59, FRAME_30FPS, over).is_empty());
    assert_eq!(s.level(), 0);
}

/// Hard case (real OpenH264, deterministic 30 fps clock):
/// Full snow at 960x540 @ 500 kbit/s stays at the QP 51 stop and overshoots
/// its target -> BitrateScaler steps down (960x540 -> 640x360 -> 480x270)
/// until the sent rate fits near 500 kbit/s, stays at 480x270 for 6 s
/// without flapping (even with a 2500 kbit/s bitrate estimate), and steps
/// back up only after switching to the control picture (bars + 10% snow) and
/// fitting for QP_HOLD (5 s).
#[cfg(target_os = "linux")]
#[test]
fn full_snow_steps_down_to_fit_target_without_flapping_and_recovers_on_control() {
    let (cap_w, cap_h) = (960u32, 540u32);
    let target_kbps = 500u32;
    let fps = 30u32;

    let mut scaler = BitrateScaler::new();
    let mut t = Instant::now();
    let mut seed = 0x1194_u64;
    let mut cur_size = (cap_w, cap_h);
    let mut enc = super::super::codec::H264Encoder::new_realtime(
        cur_size.0,
        cur_size.1,
        fps as f32,
        target_kbps,
        fps * 2,
        u32::MAX,
    )
    .unwrap();

    // Phase 1: full snow at 960x540 @ 500 kbit/s -> steps down 960x540 -> 640x360 -> 480x270.
    let mut down_sizes = Vec::new();
    let mut pre_bytes = Vec::new();
    for _ in 0..300 {
        let raw = full_snow_frame(cap_w, cap_h, &mut seed);
        let frame = if cur_size == (cap_w, cap_h) {
            raw
        } else {
            scale_i420(&raw, cap_w, cap_h, cur_size.0, cur_size.1)
        };
        let nals = enc.encode(&frame).unwrap();
        let bytes: usize = nals.iter().map(Vec::len).sum();
        if down_sizes.is_empty() {
            pre_bytes.push(bytes);
        }
        let qp = enc.last_qp().expect("slice QP");
        let step = scaler.note_frame_at(qp, bytes, target_kbps, fps, cur_size, t);
        t += FRAME_30FPS;
        if let Some(_level) = step {
            cur_size = fit_to_fs(cap_w, cap_h, scaler.max_fs());
            down_sizes.push(cur_size);
            enc = super::super::codec::H264Encoder::new_realtime(
                cur_size.0,
                cur_size.1,
                fps as f32,
                target_kbps,
                fps * 2,
                u32::MAX,
            )
            .unwrap();
            scaler.clear_qp();
            if cur_size == (480, 270) {
                break;
            }
        }
    }
    let pre_kbps = pre_bytes[15..].iter().sum::<usize>() as f64 * 8.0
        / 1000.0
        / ((pre_bytes.len() - 15) as f64 / f64::from(fps));
    assert!(
        pre_kbps > f64::from(target_kbps) * 2.0,
        "full snow at 960x540@500k should overshoot badly even at QP 51, got {pre_kbps:.0} kbit/s"
    );
    assert_eq!(
        down_sizes,
        vec![(640, 360), (480, 270)],
        "full snow at 960x540@500k must step down until rate fits at 480x270"
    );

    // Phase 2: keep feeding full snow for 6 s (180 frames) at 480x270 with a
    // generous 2500 kbit/s uplink estimate -> rate stays near 500 kbit/s and
    // must NOT flap back up or step down further.
    let mut steady_bytes = Vec::new();
    for i in 0..180usize {
        let raw = full_snow_frame(cap_w, cap_h, &mut seed);
        let scaled = scale_i420(&raw, cap_w, cap_h, cur_size.0, cur_size.1);
        let nals = enc.encode(&scaled).unwrap();
        let bytes: usize = nals.iter().map(Vec::len).sum();
        steady_bytes.push(bytes);
        let qp = enc.last_qp().expect("slice QP");
        if i % 30 == 0 {
            assert_eq!(scaler.note_at(2500, fps, t), None);
        }
        assert_eq!(
            scaler.note_frame_at(qp, bytes, target_kbps, fps, cur_size, t),
            None,
            "full snow at 480x270 must stay put without flapping (frame {i}, qp={qp})"
        );
        t += FRAME_30FPS;
    }
    let steady_kbps = steady_bytes[30..].iter().sum::<usize>() as f64 * 8.0 / 1000.0 / 5.0;
    assert!(
        steady_kbps <= f64::from(target_kbps) * 1.25,
        "after stepping down, full snow rate must stay near {target_kbps} kbit/s, got {steady_kbps:.0} kbit/s"
    );

    // Phase 3: switch to control (colour bars + 10% snow) -> stays at 480x270
    // until rate and QP have fitted for QP_HOLD (5 s), then steps back up to 640x360.
    let mut stepped_up = None;
    for i in 0..270usize {
        let raw = bars_with_ten_percent_snow(cap_w, cap_h, &mut seed);
        let scaled = scale_i420(&raw, cap_w, cap_h, cur_size.0, cur_size.1);
        let nals = enc.encode(&scaled).unwrap();
        let bytes: usize = nals.iter().map(Vec::len).sum();
        let qp = enc.last_qp().expect("slice QP");
        let step = scaler.note_frame_at(qp, bytes, target_kbps, fps, cur_size, t);
        t += FRAME_30FPS;
        if let Some(level) = step {
            stepped_up = Some((i + 1, level, fit_to_fs(cap_w, cap_h, scaler.max_fs())));
            break;
        }
    }
    let (up_frames, up_level, up_size) =
        stepped_up.expect("must step back up once control picture fits for QP_HOLD");
    assert!(
        up_frames >= 150,
        "must hold fitting rate for at least 5 s (150 frames) before stepping up, stepped at {up_frames}"
    );
    assert_eq!((up_level, up_size), (2, (640, 360)));
}

/// Control picture (colour bars with 10 % snow over them): keeps to its rate
/// and never steps down for QP across all sizes from 1280x720@1000k down to
/// 320x180@93k (3 s of pictures each).
#[cfg(target_os = "linux")]
#[test]
fn control_bars_with_ten_percent_snow_holds_rate_and_never_steps_down() {
    let cases = [
        (1280u32, 720u32, 1000u32),
        (960, 540, 1125),
        (960, 540, 500),
        (640, 360, 575),
        (640, 360, 250),
        (480, 270, 150),
        (320, 180, 93),
    ];
    let mut seed = 0x1194_u64;
    for (w, h, kbps) in cases {
        let mut enc =
            super::super::codec::H264Encoder::new_realtime(w, h, 30.0, kbps, 60, u32::MAX).unwrap();
        let mut scaler = BitrateScaler::starting_at(Some(kbps), 30);
        let mut t = Instant::now();
        let mut sizes = Vec::new();
        for i in 0..90usize {
            let frame = bars_with_ten_percent_snow(w, h, &mut seed);
            let nals = enc.encode(&frame).unwrap();
            let bytes: usize = nals.iter().map(Vec::len).sum();
            sizes.push(bytes);
            let qp = enc.last_qp().expect("slice QP");
            assert_eq!(
                scaler.note_frame_at(qp, bytes, kbps, 30, (w, h), t),
                None,
                "control {w}x{h}@{kbps}k must never step down (frame {i}, qp={qp})"
            );
            t += FRAME_30FPS;
        }
        let sent_kbps = sizes[30..].iter().sum::<usize>() as f64 * 8.0 / 1000.0 / 2.0;
        assert!(
            sent_kbps <= f64::from(kbps) * 1.3,
            "control {w}x{h}@{kbps}k should keep to its rate, got {sent_kbps:.0} kbit/s"
        );
        assert_eq!(scaler.qp_level(), 0);
    }
}

/// Normal SMPTE colour bars (with snow corner): stays near its target rate
/// and never steps down for QP at 960x540@1125k and 640x360@575k (3 s each).
#[cfg(target_os = "linux")]
#[test]
fn smpte_colour_bars_hold_rate_and_never_step_down() {
    let mut seed = 0x1194_u64;
    for (w, h, kbps) in [(960u32, 540u32, 1125u32), (640, 360, 575)] {
        let mut enc =
            super::super::codec::H264Encoder::new_realtime(w, h, 30.0, kbps, 60, u32::MAX).unwrap();
        let mut scaler = BitrateScaler::starting_at(Some(kbps), 30);
        let mut t = Instant::now();
        let mut sizes = Vec::new();
        for i in 0..90usize {
            let frame = smpte_colour_bars(w, h, &mut seed);
            let nals = enc.encode(&frame).unwrap();
            let bytes: usize = nals.iter().map(Vec::len).sum();
            sizes.push(bytes);
            let qp = enc.last_qp().expect("slice QP");
            assert_eq!(
                scaler.note_frame_at(qp, bytes, kbps, 30, (w, h), t),
                None,
                "SMPTE {w}x{h}@{kbps}k must not step down (frame {i}, qp={qp})"
            );
            t += FRAME_30FPS;
        }
        let sent_kbps = sizes[30..].iter().sum::<usize>() as f64 * 8.0 / 1000.0 / 2.0;
        assert!(
            sent_kbps <= f64::from(kbps) * 1.2,
            "SMPTE {w}x{h}@{kbps}k should stay near target, got {sent_kbps:.0} kbit/s"
        );
        assert_eq!(scaler.qp_level(), 0);
    }
}
