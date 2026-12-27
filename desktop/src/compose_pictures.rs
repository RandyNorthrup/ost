// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A compose box's pictures as QML hands them over (a JSON list of its
//! emoticons, GIFs, stickers and pictures, ComposeBox's mediaInUse), read
//! item by item (TASK-1107). Read as a whole, one item that couldn't be
//! read emptied the list, unsaid, while the box still showed them all.
//!
//! An item that can't be read is left out here, so its picture in the
//! box's HTML is named by nothing: `api::messages::lost_pictures` counts
//! it, and Send refuses the message in its own words.

use serde_json::Value;
use teams_cli::api::messages::{ComposeMedia, compose_media_html};

/// The largest whole number a JSON number from QML holds exactly.
const MAX_EXACT: f64 = 9_007_199_254_740_992.0;

/// The pictures of `media_json`, a box's list as JSON ("" for none), each
/// read on its own.
pub(crate) fn read(media_json: &str) -> Vec<ComposeMedia> {
    let items: Vec<Value> = serde_json::from_str(media_json).unwrap_or_default();
    read_items(&items)
}

/// [`read`] of a list already parsed (a kept draft's).
pub(crate) fn read_items(items: &[Value]) -> Vec<ComposeMedia> {
    let read: Vec<ComposeMedia> = items.iter().filter_map(read_item).collect();
    if read.len() < items.len() {
        // (Never the item: it can name a file or an address.)
        tracing::warn!(
            unread = items.len() - read.len(),
            of = items.len(),
            "compose box pictures that can't be read"
        );
    }
    read
}

/// One item: a text it has as null (a sticker's title) is empty, a size
/// that isn't whole is rounded. None when it can't be read: a field of
/// another type, a size below zero, no `src` to find it in the box by, or
/// nothing to send it as (a kind Teams' HTML has no form for, a GIF or
/// sticker without its address, an emoticon without its id), which would
/// go as nothing or as an empty picture.
fn read_item(item: &Value) -> Option<ComposeMedia> {
    let item = item.as_object()?;
    let text = |key: &str| match item.get(key) {
        None | Some(Value::Null) => Some(String::new()),
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => None,
    };
    let size = |key: &str| match item.get(key) {
        None | Some(Value::Null) => Some(0),
        Some(Value::Number(n)) => n.as_u64().or_else(|| {
            let n = n.as_f64()?.round();
            (0.0..=MAX_EXACT).contains(&n).then_some(n as u64)
        }),
        Some(_) => None,
    };
    let m = ComposeMedia {
        src: text("src")?,
        kind: text("kind")?,
        id: text("id")?,
        title: text("title")?,
        unicode: text("unicode")?,
        url: text("url")?,
        width: u32::try_from(size("width")?).ok()?,
        height: u32::try_from(size("height")?).ok()?,
        path: text("path")?,
        file_size: size("file_size")?,
    };
    let sendable = match m.kind.as_str() {
        "gif" | "sticker" => !m.url.is_empty(),
        "emoji" | "custom" => !m.id.is_empty(),
        // (Pictures: uploaded first, from their file.)
        _ => !compose_media_html(&m).is_empty(),
    };
    (sendable && !m.src.is_empty()).then_some(m)
}

#[cfg(test)]
#[path = "compose_pictures_tests.rs"]
mod tests;
