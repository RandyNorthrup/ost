// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Compose HTML that isn't quite OST's own export.

use super::*;

#[test]
fn loose_text_is_a_paragraph_of_its_own() {
    let b = compose_blocks("hello <p>there</p>tail");
    let kinds: Vec<&str> = b.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, ["p", "p", "p"]);
    assert_eq!(
        b[0].html,
        "<span style=\"white-space:pre-wrap\">hello </span>"
    );
    assert_eq!(
        b[2].html,
        "<span style=\"white-space:pre-wrap\">tail</span>"
    );
}

#[test]
fn loose_text_in_a_quote_is_quoted() {
    let b = compose_blocks("<blockquote>quoted</blockquote>after");
    assert!(b[0].quote);
    assert!(!b[1].quote);
}

#[test]
fn list_items_without_a_list_each_start_one() {
    let b = compose_blocks("<li>a</li><li>b</li><ol><li>c</li></ol>");
    assert_eq!(b.len(), 3);
    assert_eq!((b[0].list, b[0].list_id), ("ul", 1));
    assert_eq!((b[1].list, b[1].list_id), ("ul", 2));
    assert_eq!((b[2].list, b[2].list_id), ("ol", 3));
}

#[test]
fn an_unclosed_tag_ends_the_blocks() {
    let b = compose_blocks("<p>one</p><p class=\"x\"");
    assert_eq!(b.len(), 1);
    // An element left open runs to the end.
    let b = compose_blocks("<h3>open heading");
    assert_eq!(b[0].level, 3);
    assert_eq!(
        b[0].html,
        "<span style=\"white-space:pre-wrap\">open heading</span>"
    );
}

#[test]
fn empty_and_broken_table_cells() {
    let b = compose_blocks(
        "<table><tbody><tr><td></td><td><p>x</p></td></tr><tr></tr><tr><td class=\"y\"",
    );
    assert_eq!(b.len(), 1);
    let rows = &b[0].rows;
    // The empty row and the cut-off cell are left out.
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), 2);
    assert_eq!(
        rows[0][0],
        vec![ComposeBlock {
            kind: "p",
            ..Default::default()
        }]
    );
    assert_eq!(
        rows[0][1][0].html,
        "<span style=\"white-space:pre-wrap\">x</span>"
    );
}

#[test]
fn odd_attributes_and_styles_are_ignored() {
    // An indent that isn't a number of pixels, and an attribute with no
    // closing quote.
    let b = compose_blocks("<p style=\"margin-left:wide\">a</p><p style=\"color:red\">b</p>");
    assert_eq!(b[0].indent, 0);
    assert_eq!(b[1].indent, 0);
    assert_eq!(attr("p style=\"open", "style"), None);
    assert_eq!(style_px("margin-left: 41px", "margin-left"), Some(41));
    assert_eq!(style_px("nothing", "margin-left"), None);
}

#[test]
fn unescape_keeps_unknown_and_long_entities() {
    assert_eq!(unescape("a &apos; &#x27; &#39;"), "a ' ' '");
    assert_eq!(
        unescape("&unknown; &verylongentity; &"),
        "&unknown; &verylongentity; &"
    );
    assert_eq!(unescape("&nbsp;"), "\u{a0}");
}
