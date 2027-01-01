// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What OST makes of the answers of the process that draws a PDF's pages
//! (TASK-1284), over a socket with no process behind it.

use super::*;

const LONG: Duration = Duration::from_secs(60);

/// What `ask` (a page, 10 wide) makes of `answer`.
fn answered(answer: &[u8]) -> Result<Option<Picture>, Broken> {
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    theirs.write_all(answer).unwrap();
    theirs.shutdown(std::net::Shutdown::Write).unwrap();
    ask(&mut ours, 0, 10, LONG)
}

#[test]
fn answers_that_make_no_sense_are_refused_before_anything_is_allocated() {
    let ok = |w, h, bytes| pack([MAGIC, OK, w, h, bytes]);
    let mut whole = ok(10, 2, 80);
    whole.extend_from_slice(&[7; 80]);
    assert_eq!(answered(&whole).unwrap().unwrap().pixels, [7; 80]);
    // Cut short, in its pixels and in its head.
    assert_eq!(answered(&whole[..99]).err().unwrap().0, "ended");
    assert_eq!(answered(&whole[..19]).err().unwrap().0, "ended");
    // A length that lies, a picture nobody asked for, another first word.
    for lie in [
        ok(10, 2, u32::MAX),
        ok(10, 2, 0),
        ok(65_536, 65_536, 0),
        ok(11, 2, 88),
        pack([MAGIC, 7, 10, 2, 80]),
        pack([1, OK, 10, 2, 80]),
    ] {
        assert_eq!(answered(&lie).err().unwrap().0, "made no sense");
    }
    assert!(
        answered(&pack([MAGIC, UNREADABLE, 0, 0, 0]))
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_page_count_that_makes_no_sense_is_refused() {
    let opened = |status, count| {
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        theirs
            .write_all(&pack([MAGIC, status, count, 0, 0]))
            .unwrap();
        read_opened(&mut ours, LONG).ok()
    };
    assert_eq!(opened(OK, MAX_PAGES), Some(Opened::Pages(MAX_PAGES)));
    assert_eq!(opened(OK, 4_000_000_000), None);
    assert_eq!(opened(OK, 0), None);
    assert_eq!(opened(UNREADABLE, 0), Some(Opened::Pages(0)));
    assert_eq!(opened(NO_PLUGIN, 0), Some(Opened::NoPlugin));
}

#[test]
fn an_answer_after_the_time_limit_isnt_waited_for() {
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    // Its head in time, its pixels never.
    theirs.write_all(&pack([MAGIC, OK, 10, 2, 80])).unwrap();
    let late = ask(&mut ours, 0, 10, Duration::from_millis(20));
    assert_eq!(late.err().unwrap().0, "too slow");
    let nothing = read_opened(&mut ours, Duration::from_millis(1));
    assert_eq!(nothing.err().unwrap().0, "too slow");
}
