// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A picture not uploaded yet counts with room for the longest link it
//! can get (`PICTURE_LINK_ROOM`, TASK-0984). The refusal tests' picture
//! had a short id once uploaded, and the count without any room was still
//! the larger; here it is the same picture but for its id and link.

use super::sent_len;
use teams_cli::api::messages::{ComposeMedia, Quote};

/// The longest a media store id and link run.
const LONGEST: usize = 160;

/// A picture of `kind` as the box has it, and as it is once uploaded with
/// the longest id and link (and the largest size, so that nothing but
/// them can differ).
fn before_and_after(kind: &str) -> (ComposeMedia, ComposeMedia) {
    let before = ComposeMedia {
        src: "file:///p.png".into(),
        path: "file:///p.png".into(),
        kind: kind.into(),
        title: "image".into(),
        width: 640,
        height: 480,
        ..Default::default()
    };
    let after = ComposeMedia {
        id: "i".repeat(LONGEST),
        url: "u".repeat(LONGEST),
        file_size: u64::MAX,
        ..before.clone()
    };
    (before, after)
}

#[test]
fn a_picture_not_up_yet_has_room_for_the_longest_link() {
    let clip = serde_json::json!({
        "id": "0-wus-d10-0123456789abcdef0123456789abcdef",
        "url": "https://us-api.asm.skype.com/v1/objects/0-wus-d10-0123456789abcdef0123456789abcdef/views/video",
        "duration": 12345, "width": 1280, "height": 720
    });
    // (A rich or window message with a quote is measured as the quote and
    // the message, without the clip's card: that way too.)
    let quote = Quote {
        message_id: "1797900000984".into(),
        sender_mri: "8:orgid:a".into(),
        sender_name: "Ay".into(),
        preview: "the question".into(),
    };
    let body = "<p>see <img src=\"file:///p.png\"></p>";
    // (Both kinds that upload first: a pasted picture, a captioned sticker.)
    for picture in ["pasted", "image"] {
        let (before, after) = before_and_after(picture);
        for kind in ["rich", "reply", "post", "window", "html"] {
            for clip in [None, Some(&clip)] {
                for quote in [None, Some(&quote)] {
                    let len = |m: &ComposeMedia| {
                        sent_len(kind, body, std::slice::from_ref(m), quote, clip)
                    };
                    let (counted, sent) = (len(&before), len(&after));
                    let case = format!(
                        "{picture}, {kind}, clip {}, quote {}",
                        clip.is_some(),
                        quote.is_some()
                    );
                    // (The picture is in what's measured, its link with it.)
                    assert!(sent > 2 * LONGEST, "{case}: {sent}");
                    assert!(counted >= sent, "{case}: counted {counted}, sent {sent}");
                }
            }
        }
    }
}
