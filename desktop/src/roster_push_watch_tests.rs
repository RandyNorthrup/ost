// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The meeting push watch (roster_push_watch.rs).

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn seen(admitted: bool, pushes: u64, reaches_us: bool) -> Seen {
    Seen {
        current: true,
        admitted,
        pushes,
        reaches_us,
    }
}

const S: Duration = Duration::from_secs(1);

#[test]
fn a_meeting_with_no_push_since_it_let_us_in_shows_it_after_the_wait() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    // In the lobby: never, however long.
    for s in 0..30 {
        assert_eq!(w.look(t0 + S * s, seen(false, 0, true)), None);
    }
    // Let in at 30 s: the wait counts from then.
    let t1 = t0 + S * 30;
    assert_eq!(w.look(t1, seen(true, 0, true)), None);
    assert_eq!(w.look(t1 + FIRST_PUSH_WAIT - S, seen(true, 0, true)), None);
    assert_eq!(
        w.look(t1 + FIRST_PUSH_WAIT, seen(true, 0, true)),
        Some(Missing::NoFirstPush)
    );
    // A push takes it away.
    assert_eq!(w.look(t1 + FIRST_PUSH_WAIT + S, seen(true, 1, true)), None);
}

#[test]
fn a_slow_first_push_inside_the_wait_never_shows_it() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    assert_eq!(w.look(t0, seen(true, 0, true)), None);
    // The slowest measured first push was 264 ms after the join; one at
    // 9 s is still in time.
    assert_eq!(w.look(t0 + S * 9, seen(true, 1, true)), None);
    for s in 10..120 {
        assert_eq!(w.look(t0 + S * s, seen(true, 1, true)), None);
    }
}

#[test]
fn a_push_address_that_isnt_the_live_sessions_shows_it_until_a_push_comes() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    assert_eq!(w.look(t0, seen(true, 3, true)), None);
    // The socket reconnects at 60 s: a moment with no session, then a new
    // one at another address.
    let t1 = t0 + S * 60;
    assert_eq!(w.look(t1, seen(true, 3, false)), None);
    assert_eq!(w.look(t1 + ADDRESS_GRACE - S, seen(true, 3, false)), None);
    assert_eq!(
        w.look(t1 + ADDRESS_GRACE, seen(true, 3, false)),
        Some(Missing::AddressGone)
    );
    assert_eq!(
        w.look(t1 + ADDRESS_GRACE * 5, seen(true, 3, false)),
        Some(Missing::AddressGone)
    );
    // A push came after all: they reach us.
    assert_eq!(w.look(t1 + ADDRESS_GRACE * 6, seen(true, 4, false)), None);
}

#[test]
fn a_reconnect_that_comes_back_at_the_same_address_inside_the_grace_never_shows_it() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    assert_eq!(w.look(t0, seen(true, 1, true)), None);
    assert_eq!(w.look(t0 + S, seen(true, 1, false)), None);
    assert_eq!(w.look(t0 + S * 5, seen(true, 1, true)), None);
    // The grace starts over at the next loss.
    assert_eq!(w.look(t0 + S * 6, seen(true, 1, false)), None);
    assert_eq!(w.look(t0 + S * 15, seen(true, 1, false)), None);
    assert_eq!(
        w.look(t0 + S * 16, seen(true, 1, false)),
        Some(Missing::AddressGone)
    );
}

#[test]
fn held_in_the_lobby_again_hides_it() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    w.look(t0, seen(true, 0, true));
    assert!(w.look(t0 + FIRST_PUSH_WAIT, seen(true, 0, true)).is_some());
    assert_eq!(w.look(t0 + FIRST_PUSH_WAIT + S, seen(false, 0, true)), None);
}

/// The forced no-push run: a meeting whose pushes never come shows the
/// notice once, FIRST_PUSH_WAIT after it let us in; the first push hides
/// it; the call ending ends the watch with the notice off.
#[tokio::test(start_paused = true)]
async fn a_meeting_whose_pushes_never_come_turns_the_notice_on_then_a_push_turns_it_off() {
    let pushes = Rc::new(Cell::new(0u64));
    let current = Rc::new(Cell::new(true));
    let shown: Rc<RefCell<Vec<(u64, Option<Missing>)>>> = Rc::default();
    let start = Instant::now();
    let secs = move || Instant::now().duration_since(start).as_secs();
    let watch = {
        let (pushes, current, shown) = (pushes.clone(), current.clone(), shown.clone());
        async move {
            watch(
                || {
                    let s = Seen {
                        current: current.get(),
                        admitted: true,
                        pushes: pushes.get(),
                        reaches_us: true,
                    };
                    async move { s }
                },
                |m| shown.borrow_mut().push((secs(), m)),
            )
            .await
        }
    };
    let drive = async {
        // (Half-way between looks, so the order is the clock's.)
        tokio::time::sleep(Duration::from_millis(30_500)).await;
        pushes.set(1);
        tokio::time::sleep(Duration::from_secs(30)).await;
        current.set(false);
    };
    tokio::join!(watch, drive);
    // First looked at 1 s in: admitted from then, so shown at 11 s.
    let first = LOOK_EVERY.as_secs() + FIRST_PUSH_WAIT.as_secs();
    assert_eq!(
        *shown.borrow(),
        vec![(first, Some(Missing::NoFirstPush)), (31, None)]
    );
}

#[tokio::test(start_paused = true)]
async fn the_watch_ends_with_the_call_and_turns_the_notice_off() {
    let current = Rc::new(Cell::new(true));
    let shown: Rc<RefCell<Vec<Option<Missing>>>> = Rc::default();
    let watch = {
        let (current, shown) = (current.clone(), shown.clone());
        async move {
            watch(
                || {
                    let s = seen(true, 0, true);
                    let s = Seen {
                        current: current.get(),
                        ..s
                    };
                    async move { s }
                },
                |m| shown.borrow_mut().push(m),
            )
            .await
        }
    };
    let drive = async {
        tokio::time::sleep(Duration::from_millis(20_500)).await;
        current.set(false);
    };
    tokio::join!(watch, drive);
    assert_eq!(*shown.borrow(), vec![Some(Missing::NoFirstPush), None]);
}

#[test]
fn a_push_seen_once_counts_even_if_the_counts_are_trimmed_later() {
    let mut w = PushWatch::default();
    let t0 = Instant::now();
    assert_eq!(w.look(t0, seen(true, 2, true)), None);
    // (note_roster_push trims the counts past 32 calls' worth.)
    assert_eq!(w.look(t0 + FIRST_PUSH_WAIT * 3, seen(true, 0, true)), None);
}
