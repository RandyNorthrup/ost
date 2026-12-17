// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More Content from camera tests (TASK-0536): the geometry helpers, frame
//! rotation, detection's refusals and the presenter overlay with the real
//! segmentation model (in the repository).

use super::*;
use std::time::{Duration, Instant};

/// A `w` x `h` frame: luma `back`, with a `board`-bright rectangle
/// `x0..x1`, `y0..y1` (neutral colour everywhere).
fn board(
    w: usize,
    h: usize,
    back: u8,
    board: u8,
    xs: (usize, usize),
    ys: (usize, usize),
) -> Vec<u8> {
    let mut f = vec![128u8; w * h * 3 / 2];
    for y in 0..h {
        for x in 0..w {
            let on = (xs.0..xs.1).contains(&x) && (ys.0..ys.1).contains(&y);
            f[y * w + x] = if on { board } else { back };
        }
    }
    f
}

#[test]
fn content_kinds_and_options() {
    assert_eq!(Kind::parse("whiteboard"), Kind::Whiteboard);
    assert_eq!(Kind::parse("document"), Kind::Document);
    assert_eq!(Kind::parse("video"), Kind::Video);
    assert_eq!(Kind::parse("Whiteboard"), Kind::Video, "Teams' exact names");
    assert_eq!(Options::default(), Options::off());
    let off = Options::off();
    assert!(!off.quad_enabled && !off.cleanup_enabled && !off.zoom_enabled);
    assert_eq!(off.normalized_quad, NO_QUAD);
    assert_eq!(Options::defaults(Kind::Video).normalized_quad, FULL_FRAME);
    let p = Processor::default();
    assert_eq!(
        p.state(),
        State {
            quad_enabled: false,
            cleanup_enabled: false,
            zoom_enabled: false,
            normalized_quad: NO_QUAD,
            quad_stable: false,
            frame_size: (0, 0),
            rotation: 0,
        }
    );
}

#[test]
fn frames_too_small_or_short_pass_through() {
    let mut p = Processor::new();
    p.apply(Options::defaults(Kind::Document));
    let small: Vec<u8> = (0..14 * 14 * 3 / 2).map(|i| i as u8).collect();
    assert_eq!(p.process(14, 14, &small), &small[..]);
    let short = vec![9u8; 100];
    assert_eq!(p.process(32, 32, &short), &short[..]);
    assert_eq!(p.state().frame_size, (0, 0), "not looked at");
    // An odd size is taken as the even one inside it.
    let f = vec![120u8; 33 * 17 * 3 / 2];
    let out = p.process(33, 17, &f).to_vec();
    assert_eq!(p.state().frame_size, (32, 16));
    assert_eq!(out.len(), 32 * 16 * 3 / 2);
}

#[test]
fn frames_turn_by_quarter_turns() {
    // 4 x 2, its luma counting along; two chroma blocks.
    let mut f: Vec<u8> = (0..8).collect();
    f.extend_from_slice(&[100, 101, 200, 201]);
    let mut out = Vec::new();
    assert_eq!(rotate_i420(&f, 4, 2, 90, &mut out), (2, 4));
    assert_eq!(out, [4, 0, 5, 1, 6, 2, 7, 3, 100, 101, 200, 201]);
    assert_eq!(rotate_i420(&f, 4, 2, 180, &mut out), (4, 2));
    assert_eq!(out, [7, 6, 5, 4, 3, 2, 1, 0, 101, 100, 201, 200]);
    assert_eq!(rotate_i420(&f, 4, 2, 270, &mut out), (2, 4));
    assert_eq!(out, [3, 7, 2, 6, 1, 5, 0, 4, 101, 100, 201, 200]);
    // Four quarter turns are none.
    let (w, h) = (6usize, 4usize);
    let g: Vec<u8> = (0..w * h * 3 / 2).map(|i| (i * 11) as u8).collect();
    let (mut a, mut b) = (g.clone(), Vec::new());
    let (mut cw, mut ch) = (w, h);
    for _ in 0..4 {
        (cw, ch) = rotate_i420(&a, cw, ch, 90, &mut b);
        std::mem::swap(&mut a, &mut b);
    }
    assert_eq!((cw, ch), (w, h));
    assert_eq!(a, g);
}

#[test]
fn rotation_settings_turn_the_picture_and_stop_a_stable_detection() {
    let (w, h) = (32usize, 16usize);
    let f: Vec<u8> = (0..w * h * 3 / 2)
        .map(|i| (i * 7 % 200 + 20) as u8)
        .collect();
    let mut p = Processor::new();
    p.apply(Options {
        quad_enabled: false,
        cleanup_enabled: false,
        zoom_enabled: true,
        normalized_quad: FULL_FRAME,
    });
    p.set_rotation(540);
    assert_eq!(p.state().rotation, 180);
    let out = p.process(w as u32, h as u32, &f).to_vec();
    let mut want = Vec::new();
    rotate_i420(&f, w, h, 180, &mut want);
    assert_eq!(out, want, "the full frame, turned");
    p.set_rotation(270);
    assert_eq!(p.state().rotation, 270);
    p.set_rotation(0);
    assert_eq!(p.state().rotation, 0);
    // A stable quad turns with the picture and detection stops; an
    // unstable one keeps detecting.
    let q = [0.1, 0.2, 0.9, 0.2, 0.9, 0.8, 0.1, 0.8];
    let mut p = Processor::new();
    p.apply(Options::defaults(Kind::Document));
    for _ in 0..12 {
        p.track(Some(q), 640, 360);
    }
    assert!(p.state().quad_stable);
    p.frame_size = (640, 360);
    assert_eq!(p.rotate(), 90);
    let s = p.state();
    assert!(!s.quad_enabled);
    assert_eq!(s.normalized_quad, rotate_quad(&q));
    assert_eq!(s.frame_size, (360, 640));
    let mut p = Processor::new();
    p.apply(Options::defaults(Kind::Document));
    p.rotate();
    assert!(p.state().quad_enabled);
}

#[test]
fn applying_options_restarts_or_freezes_as_teams_does() {
    let q = [0.1, 0.2, 0.9, 0.2, 0.9, 0.8, 0.1, 0.8];
    let mut p = Processor::new();
    // Detection off with a quad given: that quad, not stable.
    p.apply(Options {
        quad_enabled: false,
        cleanup_enabled: false,
        zoom_enabled: true,
        normalized_quad: q,
    });
    assert_eq!(p.state().normalized_quad, q);
    // Detection on (from off): from nothing.
    p.apply(Options {
        quad_enabled: true,
        normalized_quad: q,
        ..Options::off()
    });
    assert_eq!(p.state().normalized_quad, NO_QUAD);
    // Still on, with a quad: what was found is kept.
    p.quad = q;
    p.apply(Options {
        quad_enabled: true,
        normalized_quad: FULL_FRAME,
        ..Options::off()
    });
    assert_eq!(p.state().normalized_quad, q);
    // Turning clean-up on starts its memory afresh.
    p.clean.grid = (3, 3);
    p.apply(Options {
        cleanup_enabled: true,
        ..Options::off()
    });
    assert_eq!(p.clean.grid, (0, 0));
    p.clean.grid = (3, 3);
    p.apply(Options {
        cleanup_enabled: true,
        ..Options::off()
    });
    assert_eq!(p.clean.grid, (3, 3), "already on: kept");
}

#[test]
fn a_missed_detection_counts_and_resets_stillness() {
    let mut p = Processor::new();
    let q = [0.1, 0.2, 0.9, 0.2, 0.9, 0.8, 0.1, 0.8];
    p.track(Some(q), 640, 360);
    p.track(Some(q), 640, 360);
    assert_eq!(p.still, 1);
    p.track(None, 640, 360);
    p.track(None, 640, 360);
    assert_eq!((p.misses, p.still), (2, 0));
    p.track(Some(q), 640, 360);
    assert_eq!(p.misses, 0);
    // A stable quad seeing another board once, then itself again: the
    // count towards giving way starts over.
    for _ in 0..12 {
        p.track(Some(q), 640, 360);
    }
    assert!(p.stable);
    let other = [0.3, 0.3, 0.7, 0.3, 0.7, 0.7, 0.3, 0.7];
    p.track(Some(other), 640, 360);
    assert_eq!(p.drift, 1);
    p.track(Some(q), 640, 360);
    assert_eq!(p.drift, 0);
    assert_eq!(p.quad, q);
}

#[test]
fn the_square_maps_onto_the_quad() {
    let at = |m: &[f32; 8], u: f32, v: f32| {
        let d = m[6] * u + m[7] * v + 1.0;
        (
            (m[0] * u + m[1] * v + m[2]) / d,
            (m[3] * u + m[4] * v + m[5]) / d,
        )
    };
    for quad in [
        // A parallelogram (affine) and a trapezoid (projective).
        [(10.0, 20.0), (110.0, 30.0), (120.0, 90.0), (20.0, 80.0)],
        [(10.0, 10.0), (90.0, 20.0), (80.0, 70.0), (20.0, 90.0)],
    ] {
        let m = square_to_quad(&quad);
        for ((u, v), want) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .into_iter()
            .zip(quad)
        {
            let got = at(&m, u, v);
            assert!(
                (got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3,
                "{quad:?} ({u}, {v}): {got:?}"
            );
        }
    }
    // A collapsed quad doesn't divide by zero.
    let m = square_to_quad(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (5.0, 0.0)]);
    assert!(m.iter().all(|v| v.is_finite()), "{m:?}");
}

#[test]
fn fitting_keeps_the_contents_shape_on_even_pixels() {
    // A wide quad: letterboxed (bars above and below).
    let wide = [(0.0, 0.0), (400.0, 0.0), (400.0, 100.0), (0.0, 100.0)];
    assert_eq!(fit_rect(&wide, 640, 360), (0, 100, 640, 160));
    // A collapsed one (no height): the output's own shape.
    let flat = [(5.0, 5.0), (300.0, 5.0), (300.0, 5.5), (5.0, 5.5)];
    assert_eq!(fit_rect(&flat, 640, 360), (0, 0, 640, 360));
    // Odd results come out even.
    let tall = [(0.0, 0.0), (101.0, 0.0), (101.0, 360.0), (0.0, 360.0)];
    let (bx, by, bw, bh) = fit_rect(&tall, 640, 360);
    assert_eq!((bw % 2, bx % 2, by, bh), (0, 0, 0, 360));
    assert_eq!(bw, 100);
}

#[test]
fn bilinear_samples_between_points_and_clamps_at_the_edges() {
    let p = [0u8, 100, 100, 200];
    assert_eq!(bilinear(&p, 2, 2, 0.5, 0.5), 100);
    assert_eq!(bilinear(&p, 2, 2, 0.5, 0.0), 50);
    assert_eq!(bilinear(&p, 2, 2, -5.0, -5.0), 0);
    assert_eq!(bilinear(&p, 2, 2, 5.0, 5.0), 200);
    assert_eq!(bilinear(&p, 2, 2, 1.0, 0.0), 100);
}

#[test]
fn ink_gets_darker_and_white_turns_white() {
    assert_eq!(ink_luma(0.82), 235);
    assert_eq!(ink_luma(1.5), 235);
    assert_eq!(ink_luma(0.15), 16);
    assert_eq!(ink_luma(0.0), 16);
    let mid = ((0.5f32 - 0.15) / (0.82 - 0.15)).powf(1.5);
    assert_eq!(ink_luma(0.5), (16.0 + 219.0 * mid) as u8);
    let mut last = 0;
    for i in 0..100 {
        let v = ink_luma(i as f32 / 100.0);
        assert!(v >= last);
        last = v;
    }
}

#[test]
fn masks_grow_by_a_square() {
    let mut m = vec![0f32; MASK * MASK];
    m[96 * MASK + 96] = 1.0;
    m[0] = 0.5;
    let mut out = Vec::new();
    dilate(&m, &mut out, 2);
    assert_eq!(out.len(), MASK * MASK);
    assert_eq!(out.iter().filter(|&&v| v == 1.0).count(), 25);
    assert_eq!(out[94 * MASK + 98], 1.0);
    assert_eq!(out[93 * MASK + 96], 0.0);
    // At the corner, what fits.
    assert_eq!(out.iter().filter(|&&v| v == 0.5).count(), 9);
}

#[test]
fn thresholds_closing_and_regions() {
    // Two clear levels: the threshold just above the darker.
    let mut hist = [0u32; 256];
    hist[50] = 100;
    hist[200] = 100;
    assert_eq!(otsu(&hist, 200), 51);
    // One level, or nothing: the middle.
    let mut one = [0u32; 256];
    one[100] = 10;
    assert_eq!(otsu(&one, 10), 129);
    assert_eq!(otsu(&[0; 256], 0), 129);
    // A point grows to 3 x 3 and shrinks back.
    let mut m = vec![0u8; 25];
    m[12] = 1;
    let grown = morph(&m, 5, 5, true);
    assert_eq!(grown.iter().filter(|&&v| v == 1).count(), 9);
    assert_eq!(morph(&grown, 5, 5, false), m);
    // The largest of the regions (4-connected: diagonal points apart).
    assert!(largest_component(&[0; 9], 3, 3).is_none());
    let m = [1, 0, 1, 0, 1, 1, 1, 0, 0];
    let (map, n) = largest_component(&m, 3, 3).unwrap();
    assert_eq!(n, 3);
    assert_eq!(
        map,
        [false, false, true, false, true, true, false, false, false]
    );
}

#[test]
fn hulls_and_the_largest_quad_on_them() {
    // Too few points are what they are (sorted, without repeats).
    assert_eq!(
        convex_hull(vec![(1.0, 1.0), (0.0, 0.0), (1.0, 1.0)]),
        [(0.0, 0.0), (1.0, 1.0)]
    );
    // A square with points along its edges and inside: its corners.
    let mut pts = Vec::new();
    for y in 0..=4 {
        for x in 0..=4 {
            pts.push((x as f32 * 10.0, y as f32 * 10.0));
        }
    }
    let mut hull = convex_hull(pts);
    hull.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(hull, [(0.0, 0.0), (0.0, 40.0), (40.0, 0.0), (40.0, 40.0)]);
    // An octagon: the largest quad on it is half its corners.
    let oct: Vec<(f32, f32)> = (0..8)
        .map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            (100.0 * a.cos(), 100.0 * a.sin())
        })
        .collect();
    let q = max_quad(&oct).unwrap();
    assert!((poly_area(&q) - 20_000.0).abs() < 1.0, "{}", poly_area(&q));
    assert!((poly_area(&oct) - 28_284.27).abs() < 1.0);
    assert!(max_quad(&oct[..3]).is_none());
    let line = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)];
    assert!(max_quad(&line).is_none());
    assert_eq!(cross((0.0, 0.0), (1.0, 0.0), (0.0, 1.0)), 1.0);
}

#[test]
fn not_every_bright_region_is_a_board() {
    let (w, h) = (320usize, 180usize);
    // A board: found.
    let ok = board(w, h, 60, 220, (60, 260), (30, 150));
    let q = detect_quad(&ok, w, h).expect("a board");
    assert!(
        (q[0] - 60.0 / 320.0).abs() < 0.02 && (q[5] - 150.0 / 180.0).abs() < 0.03,
        "{q:?}"
    );
    // Too small.
    assert!(detect_quad(&board(w, h, 60, 220, (140, 180), (70, 100)), w, h).is_none());
    // The wall itself (touching three edges).
    assert!(detect_quad(&board(w, h, 60, 220, (0, 320), (0, 120)), w, h).is_none());
    // Not bright enough to be white.
    assert!(detect_quad(&board(w, h, 40, 120, (60, 260), (30, 150)), w, h).is_none());
    // Bright but coloured (a red poster).
    let mut red = ok.clone();
    red[w * h..w * h + (w / 2) * (h / 2)].fill(90);
    red[w * h + (w / 2) * (h / 2)..].fill(240);
    assert!(detect_quad(&red, w, h).is_none());
    // A triangle isn't a quadrilateral.
    let mut tri = board(w, h, 60, 60, (0, 0), (0, 0));
    for y in 20..170 {
        let half = (y - 20) * 140 / 150;
        for x in 160 - half..160 + half {
            tri[y * w + x] = 220;
        }
    }
    assert!(detect_quad(&tri, w, h).is_none());
    // Mostly holes: a frame-shaped outline.
    let mut ring = board(w, h, 60, 220, (40, 280), (20, 160));
    for y in 40..140 {
        for x in 60..260 {
            ring[y * w + x] = 60;
        }
    }
    assert!(detect_quad(&ring, w, h).is_none());
}

#[test]
fn the_preview_is_rgba() {
    let f = vec![128u8; 4 * 4 * 3 / 2];
    assert_eq!(to_rgba(&f, 4, 4), crate::i420_to_rgba(&f, 4, 4));
}

#[test]
fn overlay_presenter_runs_the_segmentation_on_its_own_thread() {
    let (w, h) = (320usize, 180usize);
    let f = board(w, h, 90, 215, (40, 280), (20, 160));
    let mut p = Processor::new();
    p.apply(Options::defaults(Kind::Whiteboard));
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut out = Vec::new();
    while !p.have_mask && Instant::now() < deadline {
        out = p.process(w as u32, h as u32, &f).to_vec();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(p.seg.is_some());
    assert!(p.have_mask, "no mask from the worker in a minute");
    assert_eq!(out.len(), w * h * 3 / 2);
    // A second mask is eased into the first (the worker replaced by one
    // the test feeds).
    let (tx, _rx) = mpsc::sync_channel(1);
    p.seg = Some(SegWorker {
        tx,
        newest: Arc::new(Mutex::new(Some(vec![1.0; MASK * MASK]))),
    });
    let before = p.mask[0];
    p.process(w as u32, h as u32, &f);
    assert!((p.mask[0] - (before * 0.4 + 0.6)).abs() < 1e-5);
    assert_eq!(p.mask_dil.len(), MASK * MASK);
    assert_eq!((p.out_mask.len(), p.out_keep.len()), (w * h, w * h));
    // Someone everywhere, no zoom, clean-up from the start: nothing of the
    // board is known, so they are drawn at half strength over white.
    p.apply(Options {
        quad_enabled: false,
        cleanup_enabled: true,
        zoom_enabled: false,
        normalized_quad: FULL_FRAME,
    });
    p.clean = Cleaner::default();
    p.mask = vec![1.0; MASK * MASK];
    let out = p.process(w as u32, h as u32, &f).to_vec();
    assert!(p.out_mask.iter().all(|&v| v == 255));
    assert!(p.out_keep.iter().all(|&v| v == 255));
    assert_eq!(
        out[90 * w + 160],
        ((255.0 + 215.0) * 0.5) as u8,
        "on the board"
    );
    assert_eq!(out[5 * w + 5], ((255.0 + 90.0) * 0.5) as u8, "beside it");
    // Clean-up off: the mask is let go.
    p.apply(Options::off());
    p.process(w as u32, h as u32, &f);
    assert!(!p.have_mask);
}
