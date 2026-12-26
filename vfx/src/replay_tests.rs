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
