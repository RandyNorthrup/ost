// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! camera_replay's figures (TASK-1183).

use super::*;

const FRAME: Duration = Duration::from_millis(33);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

// Issue #755: a frame without a mask still has its steps counted.
#[test]
fn a_frame_without_a_mask_counts_its_steps() {
    let mut f = Figures::default();
    let denoised = Stats {
        denoise: ms(3),
        effects: ms(1),
        ..Stats::default()
    };
    f.frame(ms(5), FRAME, &denoised);
    f.frame(ms(40), FRAME, &denoised);
    assert_eq!(f.steps[0], vec![3.0, 3.0], "denoise");
    assert_eq!(f.steps[3], vec![1.0, 1.0], "effects");
    assert_eq!(f.steps[1], vec![0.0, 0.0], "input");
    assert!(f.mask_age.is_empty(), "no mask, no age");
    assert_eq!(f.per_frame, vec![5.0, 40.0]);
    assert_eq!(f.over, 1);
}

#[test]
fn a_frame_with_a_mask_counts_its_age_and_steps() {
    let mut f = Figures::default();
    let masked = Stats {
        mask_age: Some(ms(50)),
        segment: ms(20),
        input: ms(2),
        wait: ms(4),
        ..Stats::default()
    };
    f.frame(ms(10), FRAME, &masked);
    assert_eq!(f.mask_age, vec![50.0]);
    assert_eq!(f.steps[1], vec![2.0]);
    assert_eq!(f.steps[2], vec![4.0]);
    assert!(f.model.is_empty(), "the model's times come from the worker");
}

// Issue #737: every mask's time, two between frames as well.
#[test]
fn every_inference_counts_not_only_the_newest() {
    let mut f = Figures::default();
    f.inferences([ms(50), ms(5)]);
    f.inferences([]);
    f.inferences([ms(7)]);
    assert_eq!(f.model, vec![50.0, 5.0, 7.0]);
}

// Codex on #1018: a model that loads for longer than the quiet time still
// has its first mask's time counted.
#[test]
fn a_slow_loads_first_mask_is_waited_for() {
    let quiet = ms(40);
    // Starting for 3 polls (10 ms each) longer than the quiet time; the
    // first time comes as it stops.
    let asked = std::cell::Cell::new(0u32);
    let starting = || {
        asked.set(asked.get() + 1);
        asked.get() <= 7
    };
    let mut given = false;
    let take = || {
        if asked.get() > 7 && !given {
            given = true;
            vec![ms(120)]
        } else {
            Vec::new()
        }
    };
    let got = last_times(starting, take, quiet, Duration::from_secs(10));
    assert_eq!(got, vec![ms(120)]);
}

#[test]
fn times_that_keep_coming_are_all_taken() {
    let mut left = vec![vec![ms(3)], vec![ms(4), ms(5)]];
    let got = last_times(
        || false,
        || {
            if left.is_empty() {
                Vec::new()
            } else {
                left.remove(0)
            }
        },
        ms(40),
        Duration::from_secs(10),
    );
    assert_eq!(got, vec![ms(3), ms(4), ms(5)]);
}

#[test]
fn with_nothing_to_come_nothing_is_taken() {
    let got = last_times(|| false, Vec::new, ms(5), Duration::from_secs(10));
    assert!(got.is_empty());
}

// Codex on #1018: no mask used is said so, not "0 frames behind".
#[test]
fn with_no_mask_used_no_lag_is_given() {
    assert_eq!(frames_behind(&[], 33.0), None);
    assert_eq!(frames_behind(&[66.0, 33.0, 99.0], 33.0), Some(2.0));
}
