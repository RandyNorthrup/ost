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

use super::messages::{quote_end, split_quote};

/// Message HTML as its preview text.
pub fn preview_text(html: &str) -> String {
    crate::html_safe::text_on_one_line(&own_content(html))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A message's HTML without the messages it quotes (a reply can quote
/// several), and without any other blockquote: Teams' preview text removes
/// every `BLOCKQUOTE` element (module 754913's `uponSanitizeElement` hook),
/// a quotation the sender formatted themselves and a forwarded message
/// too. Each is ended where the quote-aware reader ends a reply's quote
/// ([`super::messages::quote_end`]); one that never closes runs to the end,
/// as a browser reads it.
pub(crate) fn own_content(html: &str) -> String {
    let mut own = html.to_string();
    while let (Some(_), rest) = split_quote(&own) {
        own = rest;
    }
    while let Some(start) = blockquote_at(&own) {
        let Some(open_end) = own[start..].find('>').map(|i| start + i + 1) else {
            own.truncate(start);
            break;
        };
        match quote_end(&own[open_end..]) {
            Some(close) => {
                let end = open_end + close + "</blockquote>".len();
                own.replace_range(start..end, "");
            }
            None => own.truncate(start),
        }
    }
    own
}

/// Where the first `<blockquote` tag starts (any letter case), if any.
fn blockquote_at(html: &str) -> Option<usize> {
    html.to_ascii_lowercase()
        .match_indices("<blockquote")
        .map(|(i, _)| i)
        .find(|&i| {
            html.as_bytes()
                .get(i + "<blockquote".len())
                .is_none_or(|c| c.is_ascii_whitespace() || *c == b'>' || *c == b'/')
        })
}
