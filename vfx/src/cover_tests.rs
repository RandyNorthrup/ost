// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! With a background or blur chosen, no camera frame showing the room
//! leaves (TASK-1084). Each test sends a drawn frame through a processor:
//! a mid-grey room with a red marker (a 16 x 16 patch where the room is,
//! so in what the mask calls background) and, where a stand-in model sees
//! a person, a dark one. The marker's colour may not appear in any frame
//! the processor gives while a background is chosen. The stand-in models
//! (no ONNX model is needed) give a mask at once, never, never load, or
//! stop after a while.

use super::*;
use crate::more_tests::globals;
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

const W: usize = 64;
const H: usize = 48;
/// The marker's colour (I420): a strong red.
const MARKER: [u8; 3] = [81, 90, 240];
/// The marker: 16 x 16 at (40, 8), in the right half, which the stand-in
/// model calls background.
const AT: (usize, usize, usize) = (40, 8, 16);

/// The drawn room: grey, the marker, and a dark person on the left.
fn room(w: usize, h: usize, person: bool) -> Vec<u8> {
    let mut f = vec![128u8; w * h * 3 / 2];
    let (cw, ch) = (w / 2, h / 2);
    for y in 0..h {
        for x in 0..w {
            let marker = x >= AT.0 && x < AT.0 + AT.2 && y >= AT.1 && y < AT.1 + AT.2;
            let dark = person && x < w / 3;
            if marker {
                f[y * w + x] = MARKER[0];
            } else if dark {
                f[y * w + x] = 20;
            }
            if y % 2 == 0 && x % 2 == 0 && marker {
                f[w * h + (y / 2) * cw + x / 2] = MARKER[1];
                f[w * h + cw * ch + (y / 2) * cw + x / 2] = MARKER[2];
            }
        }
    }
    f
}

/// Whether any point of `f` has the marker's colour (within a margin a
/// blur can't keep).
fn shows_marker(f: &[u8], w: usize, h: usize) -> bool {
    let (cw, ch) = (w / 2, h / 2);
    (0..h).any(|y| {
        (0..w).any(|x| {
            let c = (y / 2) * cw + x / 2;
            let px = [f[y * w + x], f[w * h + c], f[w * h + cw * ch + c]];
            px.iter()
                .zip(MARKER)
                .all(|(&a, b)| (a as i32 - b as i32).abs() <= 24)
        })
    })
}

/// A mask from the model's input (MODEL_W x MODEL_H): a person where it
/// is dark, as the real model's answer is made into a MASK x MASK mask.
fn dark_is_a_person(rgb: &[u8]) -> Vec<f32> {
    let p: Vec<f32> = rgb
        .chunks(3)
        .map(|p| {
            if p.iter().map(|&c| c as u32).sum::<u32>() < 120 {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    to_mask(&p)
}

struct Answers;
impl Segment for Answers {
    fn segment(&self, rgb: &[u8]) -> anyhow::Result<Vec<f32>> {
        Ok(dark_is_a_person(rgb))
    }
}
fn answers() -> anyhow::Result<Box<dyn Segment>> {
    Ok(Box::new(Answers))
}

/// Loaded, but never answers (as a model still working on its first).
struct Silent;
impl Segment for Silent {
    fn segment(&self, _: &[u8]) -> anyhow::Result<Vec<f32>> {
        anyhow::bail!("no answer")
    }
}
fn silent() -> anyhow::Result<Box<dyn Segment>> {
    Ok(Box::new(Silent))
}

fn never_loads() -> anyhow::Result<Box<dyn Segment>> {
    anyhow::bail!("the model didn't load")
}

/// Answers its first three, then its worker stops.
struct Dies(std::sync::atomic::AtomicU32);
impl Segment for Dies {
    fn segment(&self, rgb: &[u8]) -> anyhow::Result<Vec<f32>> {
        if self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 3 {
            panic!("the segmentation worker stopped (a test's stand-in)");
        }
        Ok(dark_is_a_person(rgb))
    }
}
fn dies() -> anyhow::Result<Box<dyn Segment>> {
    Ok(Box::new(Dies(Default::default())))
}

/// The tests' lock, with every setting a test here changes back as it
/// starts: a test that failed half-way leaves nothing behind for the next.
fn fresh() -> MutexGuard<'static, ()> {
    let g = globals();
    set(Settings::default());
    set_picking(false);
    set_presenter_mask(false);
    avatar::set_active(false);
    filter::set_active(false);
    g
}

/// Settings with this background and nothing else.
fn choose(background: Background) {
    set(Settings {
        background,
        ..Default::default()
    });
    set_presenter_mask(false);
}

/// A plain blue picture (no marker colour in it).
fn blue() -> Arc<Picture> {
    let rgba: Vec<u8> = (0..32 * 24).flat_map(|_| [20u8, 40, 200, 255]).collect();
    Arc::new(Picture::from_rgba(32, 24, &rgba))
}

/// Process `frame` (w x h) through `p` for `d` (every 10 ms), sealed as
/// the call's sender does: how many frames showed the marker, of how many.
fn run(p: &mut Processor, frame: &[u8], w: usize, h: usize, d: Duration) -> (usize, usize) {
    let (mut shown, mut n) = (0, 0);
    let until = Instant::now() + d;
    while Instant::now() < until {
        let mut f = frame.to_vec();
        p.process(w as u32, h as u32, &mut f);
        p.seal(w as u32, h as u32, &mut f);
        n += 1;
        if shows_marker(&f, w, h) {
            shown += 1;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    (shown, n)
}

#[test]
fn the_drawn_room_shows_its_marker_as_it_is() {
    // The check itself: the frame as the camera gives it shows the marker.
    assert!(shows_marker(&room(W, H, true), W, H));
    let mut out = Vec::new();
    blur_i420(&room(W, H, true), W, H, 8, &mut out);
    assert!(!shows_marker(&out, W, H), "a Standard blur hides it");
}

#[test]
fn before_the_first_mask_the_whole_frame_is_covered() {
    let _g = fresh();
    for bg in [
        Background::Blur(Blur::Standard),
        Background::Blur(Blur::Portrait),
        Background::Picture(blue()),
        Background::Loading,
    ] {
        choose(bg);
        let mut p = Processor::with_segmenter(silent);
        let (shown, n) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(150));
        assert!(n > 5);
        assert_eq!(shown, 0, "no mask yet: covered");
        // The effects cover it themselves, not only the seal before it
        // leaves (the self-view and a video app get the frame first).
        let mut f = room(W, H, true);
        p.process(W as u32, H as u32, &mut f);
        assert!(p.room_hidden());
        assert!(!shows_marker(&f, W, H));
    }
    // Soft focus alone still waits for its mask with the frame as it is.
    set(Settings {
        soft_focus: true,
        ..Default::default()
    });
    let mut p = Processor::with_segmenter(silent);
    let (shown, n) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(50));
    assert_eq!(shown, n);
    choose(Background::None);
}

#[test]
fn with_a_mask_the_room_is_behind_you_and_you_show() {
    let _g = fresh();
    choose(Background::Blur(Blur::Standard));
    let mut p = Processor::with_segmenter(answers);
    let (shown, _) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(300));
    assert_eq!(shown, 0);
    assert!(p.have_mask, "the stand-in's masks came");
    // The person (dark, on the left) is kept as the camera shows them.
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(f[10 * W + 5] < 40, "you stay: {}", f[10 * W + 5]);
    choose(Background::None);
}

#[test]
fn a_model_that_never_loads_keeps_the_frame_covered_and_says_so() {
    let _g = fresh();
    choose(Background::Blur(Blur::Standard));
    let mut p = Processor::with_segmenter(never_loads);
    let (shown, n) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(300));
    assert!(n > 10);
    assert_eq!(shown, 0);
    assert!(model_failed());
    assert!(p.told_dead);
    // The effects cover it themselves, not only the seal before it leaves.
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(p.room_hidden());
    assert!(!shows_marker(&f, W, H));
    choose(Background::None);
}

#[test]
fn a_worker_that_stops_leaves_the_frame_covered() {
    let _g = fresh();
    choose(Background::Picture(blue()));
    let mut p = Processor::with_segmenter(dies);
    // Its masks came, then it stopped: from then on covered.
    let (shown, _) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(400));
    assert_eq!(shown, 0);
    assert!(p.model_dead.load(std::sync::atomic::Ordering::Relaxed));
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(!shows_marker(&f, W, H));
    assert!(
        f[10 * W + 5] > 40,
        "the whole frame is the picture: you too"
    );
    choose(Background::None);
}

#[test]
fn a_background_still_loading_is_covered_with_a_mask_too() {
    let _g = fresh();
    choose(Background::Loading);
    let mut p = Processor::with_segmenter(answers);
    let (shown, _) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(300));
    assert!(p.have_mask, "the stand-in's masks came");
    assert_eq!(shown, 0);
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(p.room_hidden());
    assert!(!shows_marker(&f, W, H));
    choose(Background::None);
}

#[test]
fn an_animation_without_a_frame_is_covered() {
    let _g = fresh();
    choose(Background::Animated(Animated::new()));
    let mut p = Processor::with_segmenter(answers);
    let (shown, _) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(300));
    assert!(p.have_mask);
    assert_eq!(shown, 0);
    // The effects cover it themselves (the self-view and a video app get
    // the frame before the sender seals it).
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(p.room_hidden());
    assert!(!shows_marker(&f, W, H));
    choose(Background::None);
}

#[test]
fn picking_green_screens_colour_is_covered_before_it_leaves() {
    let _g = fresh();
    choose(Background::Blur(Blur::Standard));
    let mut p = Processor::with_segmenter(answers);
    set_picking(true);
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    assert!(shows_marker(&f, W, H), "your self-view shows your backdrop");
    assert!(!p.room_hidden());
    p.seal(W as u32, H as u32, &mut f);
    assert!(!shows_marker(&f, W, H), "what is sent doesn't");
    set_picking(false);
    choose(Background::None);
}

#[test]
fn green_screen_with_its_colour_set_needs_no_mask() {
    let _g = fresh();
    set(Settings {
        background: Background::Picture(blue()),
        green_screen: Some(GreenScreen {
            color: Some([128, 128, 128]),
        }),
        ..Default::default()
    });
    let mut p = Processor::with_segmenter(silent);
    let mut f = room(W, H, true);
    p.process(W as u32, H as u32, &mut f);
    // Keyed at once: the grey backdrop is the picture, the rest as it is.
    let mut keyed = room(W, H, true);
    let yuv = rgb_to_yuv([128, 128, 128]);
    let fitted = fit_cover(&blue(), W, H);
    composite_keyed(&mut keyed, &fitted, W, H, [yuv[1], yuv[2]]);
    assert_eq!(f, keyed);
    choose(Background::None);
}

#[test]
fn a_camera_still_sending_while_the_avatar_takes_over_shows_no_room() {
    let _g = fresh();
    choose(Background::Blur(Blur::Standard));
    // The avatar is on, but these frames are still the camera's.
    avatar::set_active(true);
    let mut p = Processor::with_segmenter(silent);
    let (shown, n) = run(&mut p, &room(W, H, true), W, H, Duration::from_millis(100));
    avatar::set_active(false);
    assert!(n > 3);
    assert_eq!(shown, 0);
    // The avatar's own frames keep their picture.
    let mut a = Processor::with_segmenter(silent).avatar_frames(true);
    let mut f = room(W, H, true);
    a.process(W as u32, H as u32, &mut f);
    a.seal(W as u32, H as u32, &mut f);
    assert_eq!(f, room(W, H, true));
    choose(Background::None);
}

#[test]
fn standout_and_reporter_without_a_mask_send_only_background() {
    let _g = fresh();
    choose(Background::None);
    set_presenter_mask(true);
    type Load = fn() -> anyhow::Result<Box<dyn Segment>>;
    let stand_ins: [Load; 2] = [silent, never_loads];
    for seg in stand_ins {
        let mut p = Processor::with_segmenter(seg);
        for _ in 0..5 {
            let mut f = room(W, H, true);
            p.process(W as u32, H as u32, &mut f);
            p.seal(W as u32, H as u32, &mut f);
            p.presenter_effect(W as u32, H as u32, &mut f);
            assert!(!shows_marker(&f, W, H));
            assert!(f[..W * H].iter().all(|&y| y == 0), "all background");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    // The avatar's frames are its own.
    let mut a = Processor::with_segmenter(silent).avatar_frames(true);
    let mut f = room(W, H, true);
    a.presenter_effect(W as u32, H as u32, &mut f);
    assert_eq!(f, room(W, H, true));
    set_presenter_mask(false);
}
