// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat message as one line of plain text, as Teams' preview text
//! function makes it (module 754913, `P(content, true)`; TASK-1141): the
//! banner's text and the in-call chat bubble's. What the message quotes is
//! left out, a line break is a space, an emoticon its text, a custom emoji
//! `:name:`; spaces are collapsed and entities read, once.
//!
//! The result is plain text: `&lt;b&gt;` comes out as `<b>`. Show it only as
//! plain text, or escape it ([`super::strip_html`]).

use super::messages::{blockquote_ends, blockquote_tags};

/// Message HTML as its preview text.
pub fn preview_text(html: &str) -> String {
    crate::html_safe::text_on_one_line(&own_content(html))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A message's HTML without the messages it quotes (a reply can quote
/// several) and without any other blockquote: Teams' preview text removes
/// every `BLOCKQUOTE` element (module 754913's `uponSanitizeElement` hook),
/// a quotation the sender formatted themselves and a forwarded message
/// too. One pass over the tags as the quote card reader reads them
/// ([`blockquote_tags`], any letter case; each ended as [`blockquote_ends`]
/// ends it, nested ones counted): what lies outside every blockquote is
/// kept; one that no end tag follows runs to the end, as a browser reads
/// it; a stray end tag is dropped. A reply's quote is a blockquote too, so
/// this pass takes the reply quotes as well: split_quote, one quote after
/// another, each a copy of the rest, isn't needed here.
pub(crate) fn own_content(html: &str) -> String {
    let tags = blockquote_tags(&html.to_ascii_lowercase());
    let ends = blockquote_ends(&tags);
    let mut own = String::with_capacity(html.len());
    let (mut at, mut i) = (0, 0);
    while let Some(&(start, opens, end)) = tags.get(i) {
        own.push_str(&html[at..start]);
        if !opens {
            (at, i) = (end, i + 1);
            continue;
        }
        let Some(e) = ends[i] else {
            return own;
        };
        (at, i) = (tags[e].2, e + 1);
    }
    own.push_str(&html[at..]);
    own
}
