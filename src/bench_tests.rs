// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The benchmarks' bitrate, picture numbers and matching (TASK-1183).

use super::*;

fn kbps(args: &[&str]) -> Result<u32, String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    bitrate_kbps(&args, 1500)
}

// Issue #738: the bitrate is read wherever it stands.
#[test]
fn the_bitrate_is_read_with_or_without_the_mjpeg_stream() {
    assert_eq!(kbps(&["clip.y4m", "600"]), Ok(600));
    assert_eq!(kbps(&["clip.y4m", "clip.mjpeg", "800"]), Ok(800));
    assert_eq!(kbps(&["clip.y4m", "--dump", "out.h264", "700"]), Ok(700));
    assert_eq!(kbps(&["clip.y4m"]), Ok(1500), "none given: the default");
    assert_eq!(
        kbps(&["clip.y4m", "clip.mjpeg", "--dump", "out.h264"]),
        Ok(1500)
    );
}

#[test]
fn the_live_runs_numbers_are_its_options_not_a_bitrate() {
    let live = [
        "clip.y4m",
        "clip.mjpeg",
        "--live",
        "blur",
        "--secs",
        "20",
        "--load",
        "3",
    ];
    assert_eq!(kbps(&live), Ok(1500));
    let mut with = live.to_vec();
    with.extend(["--no-adapt", "--kbps", "900"]);
    assert_eq!(kbps(&with), Ok(900));
}

#[test]
fn a_bitrate_that_cant_be_read_is_an_error_not_the_default() {
    assert!(kbps(&["clip.y4m", "6OO"]).unwrap_err().contains("6OO"));
    assert!(kbps(&["clip.y4m", "0"]).is_err());
    assert!(kbps(&["clip.y4m", "--kbps", "fast"]).is_err());
    assert!(kbps(&["clip.y4m", "--kbps"]).is_err());
    assert!(
        kbps(&["clip.y4m", "600", "--kbps", "700"]).is_err(),
        "two bitrates"
    );
}

const W: usize = 320;
const H: usize = 32;

fn picture() -> Vec<u8> {
    (0..W * H).map(|i| (i * 7 % 200) as u8 + 20).collect()
}

// Issue #739: a picture's number comes through, and only a stamped one
// reads as numbered.
#[test]
fn a_picture_number_is_read_back_through_some_noise() {
    for n in [0u16, 1, 2, 0x8001, 1234, u16::MAX] {
        let mut y = picture();
        stamp_picture_number(&mut y, W, W, H, n);
        assert_eq!(read_picture_number(&y, W, W, H), Some(n));
        // (A lossy encoder's error, up to a quarter of the way across.)
        for (i, v) in y.iter_mut().enumerate() {
            *v = if i % 2 == 0 {
                v.saturating_add(50)
            } else {
                v.saturating_sub(50)
            };
        }
        assert_eq!(read_picture_number(&y, W, W, H), Some(n), "{n} with noise");
    }
}

#[test]
fn a_picture_without_a_number_reads_as_none() {
    assert_eq!(read_picture_number(&vec![128; W * H], W, W, H), None);
    assert_eq!(read_picture_number(&vec![235; W * H], W, W, H), None);
    assert_eq!(read_picture_number(&vec![16; W * H], W, W, H), None);
    // Too small to carry one: nothing written, nothing read.
    let mut small = vec![50u8; 100 * H];
    stamp_picture_number(&mut small, 100, 100, H, 7);
    assert!(small.iter().all(|&v| v == 50));
    assert_eq!(read_picture_number(&small, 100, 100, H), None);
}

#[test]
fn rows_apart_by_the_stride_carry_the_number_too() {
    let stride = W + 64;
    let mut y = vec![90u8; stride * H];
    stamp_picture_number(&mut y, stride, W, H, 4321);
    assert_eq!(read_picture_number(&y, stride, W, H), Some(4321));
}

// Issue #739: a dropped picture's push time isn't the next one's.
#[test]
fn a_published_picture_takes_its_own_push_not_the_oldest() {
    let mut p = Pending::default();
    for n in 0..5u64 {
        p.pushed(n, 1000, n * 100);
    }
    // 1 and 2 were dropped; 3 comes out.
    assert_eq!(p.published(0, 1000), Some(0));
    assert_eq!(p.published(3, 1000), Some(300), "its own, not 1's");
    assert_eq!(p.never_published(), 3, "1 and 2 passed over; 4 still waits");
    assert_eq!(p.published(4, 1000), Some(400));
    assert_eq!(p.never_published(), 2);
}

#[test]
fn a_number_carried_modulo_the_loop_finds_the_one_lap_waiting() {
    let mut p = Pending::default();
    for n in 0..8u64 {
        p.pushed(n, 3, n);
    }
    // A loop of 3 pictures: 5 is read as 2. 0 to 4 were a whole loop old
    // when 3 to 7 were pushed: retired, so 2 can't take 5's picture.
    assert_eq!(p.published(2, 3), Some(5));
    assert_eq!(p.published(2, 3), None);
    assert_eq!(p.never_published(), 7, "0 to 4 retired; 6, 7 wait");
}

#[test]
fn a_number_nothing_waits_for_retires_nothing() {
    let mut p = Pending::default();
    p.pushed(0, 10, 'a');
    p.pushed(1, 10, 'b');
    assert_eq!(p.published(7, 10), None);
    assert_eq!(p.published(9, 0), None, "no loop to take it modulo");
    assert_eq!(p.never_published(), 2);
    assert_eq!(p.published(1, 10), Some('b'));
    assert_eq!(p.never_published(), 1);
    assert_eq!(p.unmatched(), 2, "7 and 9: their latency isn't known");
}

#[test]
fn a_picture_without_a_number_takes_the_oldest() {
    let mut p = Pending::default();
    p.pushed(5, 0, 'a');
    p.pushed(6, 0, 'b');
    assert_eq!(p.published_oldest(), Some('a'));
    assert_eq!(p.published_oldest(), Some('b'));
    assert_eq!(p.published_oldest(), None);
    assert_eq!(p.never_published(), 0);
}

// Codex on #1018: a picture published unread isn't also never published.
#[test]
fn a_picture_published_unread_isnt_counted_as_never_published() {
    let mut p = Pending::default();
    for n in 0..5u64 {
        p.pushed(n, 100, n);
    }
    assert_eq!(p.published(0, 100), Some(0));
    p.published_unread(); // 1's picture, its number unreadable
    // 2 was dropped.
    assert_eq!(p.published(3, 100), Some(3));
    assert_eq!(p.published(4, 100), Some(4));
    assert_eq!(p.never_published(), 1, "2 only");
    assert_eq!(p.unread(), 1);
}

// Codex on #1018: a picture smaller than the blocks carries no number.
#[test]
fn the_smallest_picture_with_a_number_is_288_by_16() {
    assert_eq!(STAMP_MIN, (288, 16));
    assert!(stamp_fits(288, 16));
    assert!(stamp_fits(640, 360));
    assert!(!stamp_fits(287, 360));
    assert!(!stamp_fits(640, 15));
}

// Codex on #1018: nothing measured never reads as 0 ms.
#[test]
fn no_latency_sample_says_so_rather_than_0_ms() {
    assert_eq!(
        latency_text(&[], Duration::from_millis(33)),
        "no latency measured"
    );
    assert_eq!(spread(&mut []), None);
}

#[test]
fn latency_samples_give_their_spread_and_the_late_ones() {
    let us: Vec<u32> = (1..=20).map(|i| i * 2000).collect();
    assert_eq!(
        latency_text(&us, Duration::from_micros(33_333)),
        "latency ms median 22.00 p95 38.00 worst 40.00 | later than 33 ms 4"
    );
    assert_eq!(spread(&mut [3.0, 1.0, 2.0]), Some((2.0, 3.0, 3.0)));
}

// Codex on #1018: a one-picture clip's first picture unread; the second
// is matched to its own push, not to the first's a lap before.
#[test]
fn an_access_unit_a_whole_loop_old_is_retired_not_matched() {
    let mut p = Pending::default();
    p.pushed(0, 1, "first");
    p.published_unread();
    p.pushed(1, 1, "second");
    assert_eq!(p.published(0, 1), Some("second"));
    assert_eq!(p.never_published(), 0, "the first was published, unread");
    assert_eq!(p.unseen_for_a_loop(), 0, "its unread picture explains it");
}

// Codex on #1018: pictures 1 to 4 never come; 5 (read as 1) is 5's.
#[test]
fn a_dropped_picture_over_a_lap_boundary_isnt_matched_to_the_next_lap() {
    let mut p = Pending::default();
    p.pushed(0, 4, 0);
    assert_eq!(p.published(0, 4), Some(0));
    for n in 1..=5u64 {
        p.pushed(n, 4, n);
    }
    assert_eq!(p.published(1, 4), Some(5), "5's, not 1's");
    assert_eq!(p.never_published(), 4, "1 retired, 2 to 4 passed over");
    assert_eq!(p.unseen_for_a_loop(), 1);
}

// Coordinator on #1018: one retired a loop old with no unread picture to
// explain it could be a picture shown a loop late: said so.
#[test]
fn a_loop_old_access_unit_is_unseen_unless_an_unread_picture_explains_it() {
    let mut p = Pending::default();
    p.pushed(0, 4, ());
    p.published_unread();
    for n in 1..=5u64 {
        p.pushed(n, 4, ());
    }
    assert_eq!(p.unseen_for_a_loop(), 1, "0 explained, 1 not");
    assert_eq!(p.never_published(), 5, "6 pushed, 1 unread, none matched");
    // An unread picture matched past explains nothing later.
    let mut q = Pending::default();
    q.pushed(0, 4, ());
    q.published_unread();
    q.pushed(1, 4, ());
    assert_eq!(q.published(1, 4), Some(()));
    for n in 2..=6u64 {
        q.pushed(n, 4, ());
    }
    assert_eq!(q.unseen_for_a_loop(), 1, "2 retired, 0 passed over");
    assert_eq!(
        unseen_line(0, 300),
        None,
        "nothing to say when every one is explained"
    );
    assert_eq!(
        unseen_line(2, 300).as_deref(),
        Some(
            "2 pictures weren't seen within a whole loop (300 pictures): one shown that late is matched to a later push, so the latencies may be too low"
        )
    );
}

// Codex on #1018: a picture's number comes again no sooner than 10 s.
#[test]
fn a_loop_holds_10_s_of_pictures_or_the_run() {
    assert_eq!(loop_copies(1, 600), Ok(300));
    assert_eq!(loop_copies(1, 150), Ok(150), "a 5 s run");
    assert_eq!(loop_copies(7, 600), Ok(43));
    assert_eq!(loop_copies(500, 600), Ok(1));
    assert_eq!(loop_copies(1, 0), Ok(1));
    assert!(loop_copies(0, 600).is_err());
    assert!(loop_copies(65537, 600).is_err());
    assert_eq!(loop_copies(65536, 600), Ok(1));
}
