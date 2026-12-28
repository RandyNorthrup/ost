// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the VA-API tests that need a GPU share: they skip where there is
//! no VA-API device (CI's runners), unless the run asked for the GPU. How
//! to run them on a machine with one: docs/testing/gpu-tests.md.

/// Set to 1, a VA-API test that finds no device (or no codec it needs on
/// it) fails instead of skipping. Unset, empty or 0: it skips.
const ASKED: &str = "OST_GPU_TESTS";

/// `found`, what a test needs of the GPU. `None` skips the test, and says
/// so; in a run that asked for the GPU it fails the test.
#[track_caller]
pub fn or_skip<T>(found: Option<T>, what: &str) -> Option<T> {
    check(found, what, asked(std::env::var(ASKED).ok().as_deref()))
}

fn asked(value: Option<&str>) -> bool {
    !matches!(value.map(str::trim), None | Some("" | "0"))
}

#[track_caller]
fn check<T>(found: Option<T>, what: &str, asked: bool) -> Option<T> {
    if found.is_none() {
        assert!(!asked, "no {what} here, and {ASKED} asks for the GPU");
        eprintln!("no {what} here: skipped");
    }
    found
}

#[test]
fn a_run_asks_for_the_gpu_by_the_variable() {
    for no in [None, Some(""), Some("0"), Some(" 0 ")] {
        assert!(!asked(no), "{no:?}");
    }
    for yes in ["1", "true", "yes"] {
        assert!(asked(Some(yes)), "{yes}");
    }
}

#[test]
fn without_being_asked_a_missing_device_skips() {
    assert_eq!(check(None::<u8>, "VA-API device", false), None);
    assert_eq!(check(Some(1), "VA-API device", false), Some(1));
}

#[test]
fn a_device_found_is_used_when_asked() {
    assert_eq!(check(Some(1), "VA-API device", true), Some(1));
}

#[test]
#[should_panic(expected = "no VA-API device here, and OST_GPU_TESTS asks for the GPU")]
fn asked_for_the_gpu_a_missing_device_fails() {
    check(None::<u8>, "VA-API device", true);
}
