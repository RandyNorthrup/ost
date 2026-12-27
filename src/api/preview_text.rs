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

use super::messages::split_quote;

/// Message HTML as its preview text.
pub fn preview_text(html: &str) -> String {
    crate::html_safe::text_on_one_line(&own_content(html))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A message's HTML without the messages it quotes (a reply can quote
/// several). A quotation the sender formatted themselves stays, and so does
/// a forwarded message: neither is a reply's quote.
pub(crate) fn own_content(html: &str) -> String {
    let mut own = html.to_string();
    while let (Some(_), rest) = split_quote(&own) {
        own = rest;
    }
    own
}
