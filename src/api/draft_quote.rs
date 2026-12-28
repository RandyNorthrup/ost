// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A quote as Teams keeps it in a draft (Teams desktop 26334, read live on
//! 2026-12-24, TASK-1058): an empty `<card itemscope="QuotedReplyCard">`
//! ahead of the text, the quoted message in its `data-itemprops` JSON
//! (`from`, `messageId`, `preview`, `timestamp`, `userName`,
//! `quotedMessageReplyChainId`, `emojis`). It isn't the sent form: Teams
//! writes the `schema.skype.com/Reply` blockquote only at Send
//! ([`quote_html`](super::messages::quote_html)). A draft roams as this
//! HTML, so the HTML alone says whether it quotes.

use sha2::{Digest, Sha256};

use super::messages::Quote;

/// The most a card's `data-itemprops` may hold, in bytes as written: past
/// a whole message's size several times over, so more isn't Teams'.
const MAX_PROPS: usize = 256 * 1024;

/// `q` as the card of a draft that quotes it. Its `itemid` (a GUID's hex
/// in Teams', the card's own) is made from the quoted message here, so the
/// same draft always roams as the same HTML.
pub fn html(q: &Quote) -> String {
    let props = serde_json::json!({
        "from": q.sender_mri,
        "messageId": q.message_id,
        "preview": q.preview,
        "timestamp": q.message_id.parse::<i64>().unwrap_or(0),
        "userName": q.sender_name,
        "quotedMessageReplyChainId": "",
        "emojis": [],
    })
    .to_string()
    .replace('&', "&amp;")
    .replace('"', "&quot;")
    .replace('<', "&lt;")
    .replace('>', "&gt;");
    let hash = Sha256::digest(format!("{}\n{}", q.message_id, q.sender_mri));
    let id: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "<card class=\"skipProofing\" itemscope=\"QuotedReplyCard\" itemid=\"{id}\" data-itemprops=\"{props}\"> </card>"
    )
}

/// The first quote card split off a draft's HTML: what it quotes, and the
/// HTML without it. None when it has none, or one that can't be read or
/// names no message: the HTML then stays as it is. Only the card's own tags
/// go (its end tag when nothing but space is in it), so no text is lost to
/// a card left open or with something inside.
pub(super) fn split(content: &str) -> Option<(Quote, String)> {
    // (Every message is asked, and almost none has one.)
    if !content.contains(CARD_SCOPE) {
        return None;
    }
    let mut at = 0;
    while let Some(start) = content[at..].find('<').map(|i| at + i) {
        let end = tag_end(content, start)?;
        let tag = &content[start..end];
        if is_card(tag)
            && super::tag_attr(tag, "itemscope") == Some(CARD_SCOPE)
            && let Some(q) = super::tag_attr(tag, "data-itemprops").and_then(quote_of)
        {
            let after = &content[end..];
            let inner = after.trim_start();
            let after = match inner.get(..CARD_END.len()) {
                Some(t) if t.eq_ignore_ascii_case(CARD_END) => {
                    inner[CARD_END.len()..].trim_start_matches('\n')
                }
                _ => after,
            };
            return Some((q, format!("{}{after}", &content[..start])));
        }
        at = end;
    }
    None
}

/// A quote card's `itemscope`, as written.
const CARD_SCOPE: &str = "QuotedReplyCard";
const CARD_END: &str = "</card>";

/// Whether `tag` (`<...>`) opens a card: that name whole, in either case.
fn is_card(tag: &str) -> bool {
    let name = tag[1..]
        .split(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
        .next()
        .unwrap_or_default();
    name.eq_ignore_ascii_case("card")
}

/// Where the tag at `start` (a `<`) ends, past its `>`: as a browser reads
/// it, a `>` in a quoted value doesn't end it (one in a preview may be
/// written plain). A `<` that starts no tag ends right after itself. None
/// when the tag never ends.
fn tag_end(html: &str, start: usize) -> Option<usize> {
    let rest = &html[start + 1..];
    if rest.starts_with("!--") {
        return rest.find("-->").map(|i| start + 1 + i + 3);
    }
    if !rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') {
        return Some(start + 1);
    }
    // (A quote mark opens a value only after a `=`.)
    let mut quote = None;
    let mut value = false;
    for (i, b) in rest.bytes().enumerate() {
        match (quote, b) {
            (Some(q), _) if b == q => quote = None,
            (Some(_), _) => {}
            (None, b'>') => return Some(start + 1 + i + 1),
            (None, b'"' | b'\'') if value => {
                quote = Some(b);
                value = false;
            }
            (None, b'=') => value = true,
            (None, _) if b.is_ascii_whitespace() => {}
            (None, _) => value = false,
        }
    }
    None
}

/// The quote a card's `data-itemprops` (as written) holds; None when it
/// isn't that JSON, or names no message by its id (a number, as every
/// message's).
fn quote_of(raw: &str) -> Option<Quote> {
    if raw.len() > MAX_PROPS {
        return None;
    }
    let props: serde_json::Value = serde_json::from_str(&attr_text(raw)).ok()?;
    let text = |k: &str| match &props[k] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let message_id = text("messageId");
    (!message_id.is_empty() && message_id.bytes().all(|b| b.is_ascii_digit())).then(|| Quote {
        message_id,
        sender_mri: text("from"),
        sender_name: text("userName"),
        preview: text("preview"),
    })
}

/// An attribute's value as a browser reads it: its character references,
/// once, and nothing else (a `<` in it is text).
fn attr_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let (text, n) = crate::html_safe::char_ref_at(rest).unwrap_or_else(|| ("&".to_string(), 1));
        out.push_str(&text);
        rest = &rest[n..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "draft_quote_tests.rs"]
mod tests;
