// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Each item of a box's picture list, read on its own.

use super::{read, read_items};
use serde_json::json;
use teams_cli::api::messages::{compose_media_html, lost_pictures};

fn gif(src: &str) -> serde_json::Value {
    json!({"src": src, "kind": "gif", "url": "https://media3.giphy.com/x/giphy.gif",
        "title": "Party", "width": 200, "height": 100})
}

/// The items of `list` that are read, by their `src`.
fn read_srcs(list: &serde_json::Value) -> Vec<String> {
    read(&list.to_string()).into_iter().map(|m| m.src).collect()
}

/// Whatever is wrong with one item, the others are read, in their order.
#[test]
fn an_item_that_cant_be_read_never_empties_the_others() {
    for bad in [
        json!(null),
        json!("a.gif"),
        json!([]),
        json!({}),
        json!({"src": "bad", "kind": "gif", "url": 5}),
        json!({"src": "bad", "kind": "gif", "url": "https://x/a.gif", "width": "200"}),
        json!({"src": "bad", "kind": "gif", "url": "https://x/a.gif", "width": -1}),
        json!({"src": "bad", "kind": "gif", "url": "https://x/a.gif", "height": 4_294_967_296_u64}),
        json!({"src": "bad", "kind": "pasted", "path": "/p.png", "file_size": 1e300}),
        json!({"src": "bad", "kind": "pasted", "path": {"file": "/p.png"}}),
    ] {
        let list = json!([gif("a"), bad, gif("b")]);
        assert_eq!(read_srcs(&list), ["a", "b"], "{bad}");
        assert_eq!(
            read_items(list.as_array().unwrap()),
            read(&list.to_string()),
            "{bad}"
        );
    }
}

/// A null text is empty and a null size none; a size that isn't whole is
/// rounded.
#[test]
fn a_null_text_is_empty_and_a_fractional_size_is_rounded() {
    let sticker = json!({"src": "s", "kind": "sticker", "url": "https://x/s.gif",
        "title": null, "id": null, "unicode": null, "path": null,
        "width": null, "height": null, "file_size": null});
    let picture = json!({"src": "p", "kind": "pasted", "path": "/p.png",
        "width": 640.5, "height": 479.4, "file_size": 1234.6});
    let read = read(&json!([sticker, picture]).to_string());
    assert_eq!(read.len(), 2, "{read:?}");
    let (s, p) = (&read[0], &read[1]);
    assert_eq!((s.title.as_str(), s.id.as_str()), ("", ""));
    assert_eq!((s.width, s.height, s.file_size), (0, 0, 0));
    assert!(compose_media_html(s).contains("src=\"https://x/s.gif\""));
    assert_eq!((p.width, p.height, p.file_size), (641, 479, 1235));
}

/// An item with nothing to send (its needed text null, or a kind Teams'
/// HTML has no form for) isn't read, so its picture in the box counts as
/// lost, which Send refuses: read, it would go as nothing or as an empty
/// picture, unsaid.
#[test]
fn an_item_that_would_go_as_nothing_isnt_read() {
    for bad in [
        json!({"src": "x", "kind": null, "url": "https://x/a.gif"}),
        json!({"src": "x", "kind": "hologram", "url": "https://x/a.gif"}),
        json!({"src": "x", "kind": "gif", "url": null}),
        json!({"src": "x", "kind": "sticker"}),
        json!({"src": "x", "kind": "emoji", "id": null}),
        json!({"src": "x", "kind": "custom", "url": "https://x/a"}),
        json!({"src": null, "kind": "gif", "url": "https://x/a.gif"}),
    ] {
        let media = read(&json!([bad]).to_string());
        assert!(media.is_empty(), "{bad}");
        assert_eq!(lost_pictures("<p><img src=\"x\"></p>", &media), 1, "{bad}");
    }
}

/// Every kind the box and the edit form make is read as it was before:
/// field for field what serde reads of a well-formed list.
#[test]
fn a_well_formed_list_reads_as_before() {
    let list = json!([
        gif("g"),
        {"src": "s", "kind": "sticker", "url": "https://x/s.gif", "title": "Hi"},
        {"src": "e", "kind": "emoji", "id": "smile", "title": "Smile", "unicode": "\u{1F642}"},
        {"src": "c", "kind": "custom", "id": "ost;0-wus-d1-ab", "title": "ost", "url": "https://x/c"},
        {"src": "i", "kind": "image", "path": "/s.png", "title": "Sticker image, hi", "width": 320, "height": 240},
        {"src": "p", "kind": "pasted", "id": "0-wus-d1-p", "url": "https://x/p", "width": 640, "height": 480, "file_size": 23_456},
    ])
    .to_string();
    let before: Vec<teams_cli::api::messages::ComposeMedia> = serde_json::from_str(&list).unwrap();
    assert_eq!(read(&list), before);
    assert!(read("").is_empty());
    assert!(read("[]").is_empty());
}
