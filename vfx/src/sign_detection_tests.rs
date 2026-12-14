// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More sign detection tests (TASK-0536): the detector frame by frame. The
//! MoveNet model isn't in the repository (OST downloads it); a stand-in pose
//! model reads the keypoints off the picture's first row (51 points: each
//! keypoint's y, x and score as the red level / 255), so a test draws the
//! pose it wants into the frame and the rest runs as it would.

use super::*;
use crate::more_tests::onnx;

/// The stand-in pose model; `values` of the first row are read (51 makes
/// the 17 x 3 keypoints MoveNet gives; anything else is a broken model).
fn pose_model(values: i64) -> Vec<u8> {
    let mut nodes = vec![
        onnx::node(
            "Slice",
            &["x"],
            &["row"],
            &[
                onnx::attr_ints("axes", &[0, 1, 2, 3]),
                onnx::attr_ints("starts", &[0, 0, 0, 0]),
                onnx::attr_ints("ends", &[1, 1, values, 1]),
            ],
        ),
        onnx::node(
            "Cast",
            &["row"],
            &["f"],
            &[onnx::attr_int("to", onnx::FLOAT)],
        ),
        onnx::node("Div", &["f", "k"], &["d"], &[]),
    ];
    let shape: &[i64] = if values == 51 {
        &[1, 1, 17, 3]
    } else {
        &[1, values]
    };
    nodes.push(onnx::node("Reshape", &["d", "shape"], &["y"], &[]));
    onnx::model(
        &nodes,
        &[
            onnx::tensor("k", onnx::FLOAT, &[1], &255f32.to_le_bytes()),
            onnx::tensor(
                "shape",
                onnx::INT64,
                &[shape.len() as i64],
                &onnx::i64s(shape),
            ),
        ],
        onnx::INT32,
        onnx::FLOAT,
        0,
    )
}

fn detector() -> SignDetector {
    SignDetector::new(&pose_model(51)).expect("the stand-in loads")
}

const SIDE: usize = INPUT;

/// The luma whose red (neutral colour) is closest to `v` x 255.
fn luma_for(v: f32) -> u8 {
    (0u8..=255)
        .min_by(|&a, &b| {
            let d = |l: u8| (crate::yuv_to_rgb(l as f32, 128.0, 128.0)[0] as f32 - v * 255.0).abs();
            d(a).total_cmp(&d(b))
        })
        .unwrap()
}

/// How the hand looks: half bright, the left or the top half.
#[derive(Clone, Copy)]
enum HandPicture {
    LeftBright,
    TopBright,
}

/// A 192 x 192 frame: the shoulders at `shoulders` (x of the left and
/// right, at half height; none: nobody) and the left wrist at `wrist` (no
/// elbow found), the hand's picture drawn around it.
fn frame(shoulders: Option<[f32; 2]>, wrist: [f32; 2], hand: HandPicture) -> Vec<u8> {
    let mut f = vec![128u8; SIDE * SIDE * 3 / 2];
    f[..SIDE * SIDE].fill(100);
    // The hand: a 40 px square around the wrist, half bright.
    let (cx, cy) = (
        (wrist[0] * SIDE as f32) as usize,
        (wrist[1] * SIDE as f32) as usize,
    );
    for y in cy.saturating_sub(20)..(cy + 20).min(SIDE) {
        for x in cx.saturating_sub(20)..(cx + 20).min(SIDE) {
            let bright = match hand {
                HandPicture::LeftBright => x < cx,
                HandPicture::TopBright => y < cy,
            };
            f[y * SIDE + x] = if bright { 200 } else { 60 };
        }
    }
    // The pose, in the first row.
    let mut k = [[0f32; 3]; KEYPOINTS];
    if let Some([l, r]) = shoulders {
        k[LEFT_SHOULDER] = [l, 0.5, 0.9];
        k[RIGHT_SHOULDER] = [r, 0.5, 0.9];
    }
    k[LEFT_WRIST] = [wrist[0], wrist[1], 0.9];
    for (i, p) in k.iter().enumerate() {
        for (j, v) in [p[1], p[0], p[2]].into_iter().enumerate() {
            f[i * 3 + j] = luma_for(v);
        }
    }
    f
}

const PERSON: Option<[f32; 2]> = Some([0.6, 0.4]);
const UP: [f32; 2] = [0.55, 0.6];
const UP_ELSEWHERE: [f32; 2] = [0.45, 0.68];

fn push(d: &mut SignDetector, f: &[u8], t: u64) -> bool {
    d.push_frame(f, SIDE as u32, SIDE as u32, t)
}

#[test]
fn the_stand_in_reads_the_pose_drawn() {
    let d = detector();
    let f = frame(PERSON, UP, HandPicture::LeftBright);
    let k = d.keypoints(&f, SIDE, SIDE).unwrap();
    assert!(
        (k[LEFT_SHOULDER][0] - 0.6).abs() < 0.005,
        "{:?}",
        k[LEFT_SHOULDER]
    );
    assert!(
        (k[LEFT_WRIST][1] - 0.6).abs() < 0.005,
        "{:?}",
        k[LEFT_WRIST]
    );
    assert!((k[LEFT_WRIST][2] - 0.9).abs() < 0.005);
    assert_eq!(k[LEFT_ELBOW][2], 0.0);
    let hands = raised_hands(&k);
    assert!(hands[0].is_some() && hands[1].is_none());
    // No elbow: the hand is taken to be at the wrist.
    let h = hands[0].unwrap();
    assert_eq!(h.centre, [k[LEFT_WRIST][0], k[LEFT_WRIST][1]]);
}

#[test]
fn a_moving_raised_hand_is_signing() {
    let mut d = detector();
    let a = frame(PERSON, UP, HandPicture::LeftBright);
    let b = frame(PERSON, UP_ELSEWHERE, HandPicture::LeftBright);
    // Judged once it was seen three times.
    assert!(!push(&mut d, &a, 0));
    assert_eq!(d.next_eval_ms(), 100);
    assert!(!push(&mut d, &b, 100));
    assert!(push(&mut d, &a, 200));
    assert_eq!(d.next_eval_ms(), 300);
    // Frames between evaluations keep the decision (not even looked at).
    let empty = frame(None, UP, HandPicture::LeftBright);
    assert!(push(&mut d, &empty, 233));
    assert!(push(&mut d, &empty, 266));
    assert_eq!(d.next_eval_ms(), 300);
    // The person gone: no hands, not signing.
    assert!(!push(&mut d, &empty, 300));
    assert!(!push(&mut d, &empty, 333));
}

#[test]
fn a_still_hand_is_signing_only_while_its_shape_changes() {
    let mut d = detector();
    let left = frame(PERSON, UP, HandPicture::LeftBright);
    let top = frame(PERSON, UP, HandPicture::TopBright);
    // Held up, the same picture: not signing.
    for t in 0..6 {
        assert!(!push(&mut d, &left, t * 100), "{t}");
    }
    // Fingerspelling: its picture changes every evaluation; three changes
    // in the window are judged.
    let mut d = detector();
    let decisions: Vec<bool> = (0u64..6)
        .map(|t| {
            push(
                &mut d,
                if t.is_multiple_of(2) { &left } else { &top },
                t * 100,
            )
        })
        .collect();
    assert_eq!(decisions, [false, false, false, true, true, true]);
    // A pause: the last pictures are stale and the window empties.
    assert!(!push(&mut d, &top, 2000));
    assert!(d.patches[0].is_some());
    assert_eq!(d.history.len(), 1);
    assert_eq!(d.history[0].changes[0], None, "nothing to compare with");
    // ...and the next frame isn't evaluated straight after.
    assert_eq!(d.next_eval_ms(), 2050);
}

#[test]
fn hands_down_too_far_away_or_nobody_are_not_signing() {
    for (shoulders, wrists) in [
        // Hands down (at the hips), however they move.
        (PERSON, [[0.55, 0.9], [0.45, 0.95]]),
        // Out to the side, far past the shoulders.
        (PERSON, [[0.95, 0.6], [0.92, 0.5]]),
        // Shoulders too close together: too far away to see hands.
        (Some([0.51, 0.49]), [UP, UP_ELSEWHERE]),
        // Nobody.
        (None, [UP, UP_ELSEWHERE]),
    ] {
        let mut d = detector();
        for t in 0..8 {
            let f = frame(shoulders, wrists[t % 2], HandPicture::LeftBright);
            assert!(
                !push(&mut d, &f, t as u64 * 100),
                "{shoulders:?} {wrists:?}"
            );
        }
        assert!(d.history.iter().all(|s| s.wrists == [None, None]));
    }
}

#[test]
fn the_clock_going_back_starts_over() {
    let mut d = detector();
    let a = frame(PERSON, UP, HandPicture::LeftBright);
    let b = frame(PERSON, UP_ELSEWHERE, HandPicture::LeftBright);
    for t in 0u64..4 {
        push(&mut d, if t.is_multiple_of(2) { &a } else { &b }, t * 100);
    }
    assert!(d.signing && d.history.len() == 4);
    // Back by more than an evaluation: what was seen is forgotten and this
    // frame evaluated at once.
    assert!(!push(&mut d, &a, 50));
    assert_eq!(d.history.len(), 1);
    assert_eq!(d.next_eval_ms(), 150);
}

#[test]
fn frames_too_short_or_too_small_are_not_signing() {
    let mut d = detector();
    let a = frame(PERSON, UP, HandPicture::LeftBright);
    let b = frame(PERSON, UP_ELSEWHERE, HandPicture::LeftBright);
    for t in 0u64..3 {
        push(&mut d, if t.is_multiple_of(2) { &a } else { &b }, t * 100);
    }
    assert!(d.signing);
    assert!(!push(&mut d, &a[..1000], 233));
    // The decision kept for the frames in between is now "not signing".
    assert!(!push(&mut d, &a, 266));
    assert!(!d.push_frame(&[0; 6], 1, 4, 300));
    assert!(!d.push_frame(&[0; 6], 4, 1, 300));
}

#[test]
fn a_pose_model_that_fails_is_not_signing() {
    // Its output isn't 17 keypoints: noted, and the frame isn't signing.
    let mut d = SignDetector::new(&pose_model(50)).unwrap();
    let a = frame(PERSON, UP, HandPicture::LeftBright);
    let e = d.keypoints(&a, SIDE, SIDE).unwrap_err();
    assert!(
        e.to_string().contains("unexpected pose output shape"),
        "{e}"
    );
    for t in 0u64..4 {
        assert!(!push(&mut d, &a, t * 100));
    }
    assert!(d.history.iter().all(|s| s.wrists == [None, None]));
    // Not a model at all.
    assert!(SignDetector::new(b"not onnx").is_err());
}

#[test]
fn the_models_picture_of_a_tall_frame_is_pillarboxed() {
    // 90 x 160, white: in the middle 108 points, black either side.
    let (w, h) = (90usize, 160usize);
    let mut f = vec![128u8; w * h * 3 / 2];
    f[..w * h].fill(235);
    let rgb = model_input(&f, w, h);
    let at = |x: usize, y: usize| rgb[(y * INPUT + x) * 3];
    assert_eq!((at(0, 96), at(41, 96)), (0, 0));
    assert_eq!((at(42, 0), at(96, 96), at(149, 191)), (254, 254, 254));
    assert_eq!(at(150, 96), 0);
    assert_eq!(box_mean(&f, w, 0..3, 0..2), 235.0);
}
