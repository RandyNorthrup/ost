// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More avatar tests (TASK-0536): the frame exchange's edges and lip sync.
//! The app's viseme model comes with the app (it isn't in the repository);
//! a stand-in that outputs its window's first 22 samples shows what was run
//! on which window.

use super::*;
use crate::more_tests::{globals, onnx};

/// The stand-in viseme model: `[1, 1, WINDOW]` in, its first OUTPUTS
/// samples out; padded past the 2000 bytes under which a model counts as
/// none.
fn viseme_model() -> Vec<u8> {
    onnx::model(
        &[onnx::node(
            "Slice",
            &["x"],
            &["y"],
            &[
                onnx::attr_ints("axes", &[2]),
                onnx::attr_ints("starts", &[0]),
                onnx::attr_ints("ends", &[OUTPUTS as i64]),
            ],
        )],
        &[],
        onnx::FLOAT,
        onnx::FLOAT,
        2100,
    )
}

/// The avatar off and lip sync reset when a test ends.
struct Off;

impl Drop for Off {
    fn drop(&mut self) {
        set_active(false);
        set_muted(false);
        clear_visemes();
        let _ = set_viseme_model(&[]);
        lipsync().lock().unwrap().phase = 0.0;
    }
}

/// The stand-in loaded, lip sync starting from nothing.
fn fresh_lipsync() {
    set_viseme_model(&viseme_model()).unwrap();
    assert!(has_viseme_model());
    lipsync().lock().unwrap().phase = 0.0;
}

/// The visemes the next camera tick hands the app.
fn visemes_now() -> Vec<u8> {
    tick(4, 2);
    state().0.lock().unwrap().request.clone().unwrap().visemes
}

/// What the stand-in gives for 16 kHz samples `from..from + OUTPUTS` of
/// the signal `f`.
fn expected(from: usize, f: impl Fn(usize) -> f64) -> Vec<u8> {
    let v: Vec<f32> = (from..from + OUTPUTS)
        .map(|i| (f(i) / 32768.0) as f32)
        .collect();
    viseme_bytes(&v)
}

#[test]
fn the_viseme_model_takes_one_window() {
    assert!(viseme_model().len() > 2000);
    let m = VisemeModel::new(&viseme_model()).unwrap();
    let window: Vec<f32> = (0..WINDOW).map(|i| i as f32 / 4096.0).collect();
    assert_eq!(m.infer(&window).unwrap(), window[..OUTPUTS].to_vec());
    let e = m.infer(&window[1..]).unwrap_err();
    assert!(e.to_string().contains("1992 samples"), "{e}");
    assert!(VisemeModel::new(&[7u8; 3000]).is_err());
    assert_eq!(HOP, 533);
}

#[test]
fn lip_sync_runs_the_model_over_each_window() {
    let _g = globals();
    let _off = Off;
    fresh_lipsync();
    set_active(true);
    // 16 kHz: 2000 samples hold one window (at 0); the next starts a hop on.
    let ramp: Vec<i16> = (0..4000).map(|i| i as i16).collect();
    run_lipsync(&ramp[..2000], 16_000);
    assert_eq!(visemes_now(), expected(0, |i| i as f64));
    {
        let l = lipsync().lock().unwrap();
        assert_eq!((l.samples.len(), l.pending), (2000 - HOP, 0));
    }
    // 1100 more: the windows at one and two hops; the newest wins.
    run_lipsync(&ramp[2000..3100], 16_000);
    assert_eq!(visemes_now(), expected(2 * HOP, |i| i as f64));
    // 48 kHz: every third sample.
    fresh_lipsync();
    let ramp48: Vec<i16> = (0..6000).map(|i| i as i16).collect();
    run_lipsync(&ramp48, 48_000);
    assert_eq!(visemes_now(), expected(0, |i| 3.0 * i as f64));
    // 44.1 kHz: in between samples, linear (on a ramp, the position).
    fresh_lipsync();
    let ramp44: Vec<i16> = (0..5600).map(|i| i as i16).collect();
    run_lipsync(&ramp44, 44_100);
    // (The position as the resampler steps it: by repeated addition.)
    let step = 44_100.0 / 16_000.0;
    let positions: Vec<f64> = (0..OUTPUTS)
        .scan(0.0, |pos: &mut f64, _| {
            let at = *pos;
            *pos += step;
            Some(at)
        })
        .collect();
    assert_eq!(visemes_now(), expected(0, |i| positions[i]));
}

#[test]
fn lip_sync_rests_when_muted_off_or_without_a_model() {
    let _g = globals();
    let _off = Off;
    fresh_lipsync();
    let chunk: Vec<i16> = vec![1000; 2500];
    // The avatar isn't the camera: nothing runs.
    run_lipsync(&chunk, 16_000);
    assert!(lipsync().lock().unwrap().samples.is_empty());
    set_active(true);
    // Nothing to run on.
    run_lipsync(&[], 16_000);
    run_lipsync(&chunk, 0);
    assert!(lipsync().lock().unwrap().samples.is_empty());
    // Muted: the mouth rests (the visemes dropped) and the model waits.
    run_lipsync(&chunk, 16_000);
    assert!(!visemes_now().is_empty());
    set_muted(true);
    assert!(visemes_now().is_empty());
    let before = lipsync().lock().unwrap().samples.len();
    run_lipsync(&chunk, 16_000);
    assert_eq!(lipsync().lock().unwrap().samples.len(), before);
    assert!(visemes_now().is_empty());
    set_muted(false);
    // No model (an empty one turns lip sync off).
    set_viseme_model(&[]).unwrap();
    assert!(!has_viseme_model());
    run_lipsync(&chunk, 16_000);
    assert!(visemes_now().is_empty());
}

#[test]
fn old_visemes_are_dropped() {
    let _g = globals();
    let _off = Off;
    set_active(true);
    set_visemes(vec![1, 2, 3, 4]);
    assert_eq!(visemes_now(), vec![1, 2, 3, 4]);
    // The microphone stopped 400 ms ago: the mouth rests.
    let old = Instant::now()
        .checked_sub(Duration::from_millis(400))
        .unwrap();
    state().0.lock().unwrap().visemes = Some((vec![1, 2, 3, 4], old));
    assert!(visemes_now().is_empty());
    set_visemes(vec![5]);
    clear_visemes();
    assert!(visemes_now().is_empty());
}

#[test]
fn the_microphone_feeds_lip_sync_on_its_own_thread() {
    let _g = globals();
    let _off = Off;
    fresh_lipsync();
    // Not the camera, nothing to feed, or no rate: nothing queued.
    let chunk: Vec<i16> = (0..2500).map(|i| (i % 300) as i16).collect();
    feed(&chunk, 16_000);
    set_active(true);
    feed(&[], 16_000);
    feed(&chunk, 0);
    std::thread::sleep(Duration::from_millis(50));
    assert!(lipsync().lock().unwrap().samples.is_empty());
    assert!(visemes_now().is_empty());
    // Fed: the thread runs the model and the next tick carries its output.
    feed(&chunk, 16_000);
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut got = visemes_now();
    while got.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
        got = visemes_now();
    }
    assert_eq!(got, expected(0, |i| (i % 300) as f64));
}

#[test]
fn the_apps_frames_are_kept_only_when_fresh_valid_and_while_on() {
    let _g = globals();
    let _off = Off;
    let frame = |w: u32, h: u32, n: usize| crate::filter::Frame {
        width: w,
        height: h,
        seq: 1,
        data: vec![5; n],
    };
    // Off: no requests, frames dropped, a waiting app let go at once.
    assert!(tick(4, 2).is_none());
    put_output(frame(4, 2, 12));
    assert!(!drawing());
    let started = Instant::now();
    assert!(next_request(0, Duration::from_secs(5)).is_none());
    assert!(started.elapsed() < Duration::from_secs(1));
    set_active(true);
    assert!(active());
    // Too short for its size, or of no size: dropped.
    put_output(frame(4, 2, 11));
    put_output(frame(0, 2, 12));
    assert!(!drawing());
    put_output(frame(4, 2, 12));
    assert!(drawing());
    assert_eq!(tick(4, 2).unwrap().data, vec![5; 12]);
    // The app's last frame, two seconds old: it stalled.
    let old = Instant::now()
        .checked_sub(Duration::from_millis(2100))
        .unwrap();
    state().0.lock().unwrap().output = Some((frame(4, 2, 12), old));
    assert!(!drawing());
    assert!(tick(4, 2).is_none());
    // The app waits for the next request, woken by the camera's tick.
    let seq = next_request(0, Duration::from_millis(10)).unwrap().seq;
    assert!(next_request(seq, Duration::from_millis(20)).is_none());
    let waiter = std::thread::spawn(move || next_request(seq, Duration::from_secs(10)));
    std::thread::sleep(Duration::from_millis(30));
    tick(8, 6);
    let r = waiter.join().unwrap().expect("woken by the tick");
    assert_eq!((r.width, r.height, r.seq), (8, 6, seq + 1));
    // Off again: everything dropped.
    set_active(false);
    assert!(!active() && !drawing());
    assert!(state().0.lock().unwrap().request.is_none());
}
