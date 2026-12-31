// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What counts as a call still to be ended (TASK-1153). (The placements,
//! answers and leaves themselves are counted in their own tests.)

use super::*;

fn open() -> usize {
    *count().borrow()
}

#[tokio::test]
async fn a_call_counts_until_it_goes_wherever_that_is() {
    let _here = count_here();
    assert_eq!(open(), 0);
    let first = OpenCall::begin();
    let second = OpenCall::begin();
    assert_eq!(open(), 2);
    drop(first);
    assert_eq!(open(), 1);
    // Let go on another thread: off the count it was added to, and
    // whoever waits for that is told.
    let mut waits = count();
    waits.borrow_and_update();
    std::thread::spawn(move || drop(second)).join().unwrap();
    waits.changed().await.unwrap();
    assert_eq!(*waits.borrow_and_update(), 0);
}

#[test]
fn a_tests_own_count_leaves_the_processs_alone() {
    let before = {
        let _here = count_here();
        let _call = OpenCall::begin();
        assert_eq!(open(), 1);
        count()
    };
    assert_eq!(*before.borrow(), 0, "its call went");
    // Counted with the others again, whatever those have.
    let all = count();
    assert!(!all.same_channel(&before));
    let _call = OpenCall::begin();
    assert!(*all.borrow() >= 1);
}
