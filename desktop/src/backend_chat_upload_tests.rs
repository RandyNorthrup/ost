// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A compose box upload's progress: the exact bytes for Remove's stop
//! check, whole percent steps for the card's bar (Codex on #354).

use super::{AttachUpload, note_attach_progress};

const MIB: u64 = 1024 * 1024;

#[test]
fn the_stop_check_sees_every_finished_chunk_while_the_bar_moves_in_percent_steps() {
    // A 510 MiB file in the uploader's 5 MiB chunks: after chunk 101 the
    // bar may still show 100 chunks' worth, but the stop check must know
    // the last request may be in flight.
    let total = 510 * MIB;
    let mut u = AttachUpload::default();
    let mut published = 0;
    for chunk in 1..=101u64 {
        if note_attach_progress(&mut u, chunk * 5 * MIB, total) {
            published += 1;
        }
    }
    assert_eq!(u.done, 505 * MIB);
    assert_eq!(u.total, total);
    assert!(published < 101, "the bar moves in whole percent steps");
    assert!(
        !teams_cli::api::files::upload_can_stop(u.total, u.done),
        "the last chunk may be in flight: the upload finishes and is recycled"
    );
    // The bar's own value lags behind (here 100 chunks' worth).
    assert!(u.progress * (total as f64) < (u.done as f64));
    // Early on, a removed upload can still stop.
    let mut early = AttachUpload::default();
    note_attach_progress(&mut early, 5 * MIB, total);
    assert!(teams_cli::api::files::upload_can_stop(
        early.total,
        early.done
    ));
    // A finished upload's bar is full.
    assert!(note_attach_progress(&mut u, total, total));
    assert_eq!(u.progress, 1.0);
    // An empty file is done at once.
    let mut empty = AttachUpload::default();
    assert!(note_attach_progress(&mut empty, 0, 0));
    assert_eq!(empty.progress, 1.0);
}
