// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat message with no text of its own (a picture, a file, a voice
//! message, …) in Teams 26334's words (TASK-1140).
//!
//! One detector for what kind of message it is, as Teams' toast classifies
//! it (shared worker `precompiled-shared-worker-a4bc541cdf3e6f62.js`
//! offset 10486050): Skype first (not handled here), then
//! `properties.files` → a file, a card whose `contentType` has "audio" → a
//! voice message, the location card (`cardClientId`
//! bfb101ece45946be988be560a74322f2) → a location, an `<img` that isn't
//! GIPHY, an Emoji or a CustomEmoji → a picture, `<video` → a video, else
//! text. The words (react-web-client-on-pre-warm-jobs offset 42386, the
//! improved preview, on in prod; namespace toastNotifications) go before
//! any text the message has: a picture with words is "Sent an image" (read
//! live, 2026-12-28; for the other kinds from the code). Only for plain
//! messages and replies: a mention's and a forward's toast is their text.
//!
//! The in-call chat bubble has its own function (calling-app
//! `onChatServiceEvent`): the text first, then "Sent a file", "🎙 Audio
//! message" or "📍 Location" for a message with none, and no bubble for
//! anything else ([`bubble_words`]).
//!
//! Teams' string ids are computed: `k` + base 36 of the 131-polynomial
//! hash mod 2^40 of "namespace:readable_id" (async-entry module 709638);
//! e.g. toastNotifications:toast_messaging_sent_an_image → kahnxyft0.

/// What a message without text is, to Teams' toast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    File,
    Voice,
    Location,
    Picture,
    Video,
    /// A GIPHY GIF: Teams' text path, where its strip hook writes "📷 GIF".
    Gif,
    /// A bot's card (`RichText/Media_Card` from a `28:` sender): its
    /// card's `summary`, if any.
    BotCard(Option<String>),
    /// Nothing Teams recognises: "Message has no preview".
    Nothing,
}

/// The message types whose new messages Teams' long-poll filter lets
/// through to a toast (shared worker offset 10454330), as far as OST's push
/// parser hands them on; others get no words (they keep what OST does).
const TOAST_TYPES: &[&str] = &[
    "Text",
    "RichText/Html",
    "RichText/Sms",
    "RichText/Media_Card",
];

const LOCATION_CARD: &str = "bfb101ece45946be988be560a74322f2";

/// A `properties` entry Teams sends as a JSON string (or, here, already
/// as JSON): the array in it.
fn json_list(props: Option<&serde_json::Value>, key: &str) -> Vec<serde_json::Value> {
    let v = match props.and_then(|p| p.get(key)) {
        Some(serde_json::Value::String(s)) => serde_json::from_str(s).unwrap_or_default(),
        Some(v) => v.clone(),
        None => serde_json::Value::Null,
    };
    v.as_array().cloned().unwrap_or_default()
}

/// The kind of a message with no text, by Teams' toast rule; `sender` is
/// the sender's MRI.
pub fn kind(
    messagetype: &str,
    content: &str,
    properties: Option<&serde_json::Value>,
    sender: &str,
) -> Kind {
    if !json_list(properties, "files").is_empty() {
        return Kind::File;
    }
    let cards = json_list(properties, "cards");
    let card_str = |c: &serde_json::Value, k: &str| {
        c.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    if cards
        .iter()
        .any(|c| card_str(c, "contentType").contains("audio"))
    {
        return Kind::Voice;
    }
    if cards
        .iter()
        .any(|c| card_str(c, "cardClientId") == LOCATION_CARD)
    {
        return Kind::Location;
    }
    let lower = content.to_ascii_lowercase();
    let giphy = content.contains("giphy.com");
    let emoji = content.contains("http://schema.skype.com/Emoji")
        || content.contains("http://schema.skype.com/CustomEmoji");
    if lower.contains("<img") && !giphy && !emoji {
        return Kind::Picture;
    }
    if content.contains("<video") {
        return Kind::Video;
    }
    if giphy && lower.contains("<img") {
        return Kind::Gif;
    }
    if messagetype == "RichText/Media_Card" && sender.starts_with("28:") {
        let summary = super::messages::swift_payload(content)
            .and_then(|p| {
                p.get("summary")
                    .and_then(|s| s.as_str())
                    .map(str::to_string)
            })
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        return Kind::BotCard(summary);
    }
    Kind::Nothing
}

/// A toast's words for a message with no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub text: String,
    /// A label Teams keeps with message previews off (a file, a picture, a
    /// voice message, a location, a video); else content, hidden like text.
    pub label: bool,
}

/// Teams' toast words for `kind`.
pub fn toast_words(kind: &Kind) -> Words {
    use crate::i18n::tr_id;
    let label = |text: String| Words { text, label: true };
    let content = |text: String| Words { text, label: false };
    match kind {
        Kind::File => label(tr_id("Sent a file", "toastNotifications:keqwt76h")),
        Kind::Voice => label(tr_id("🎙 Audio message", "toastNotifications:k7g9bobb5")),
        Kind::Location => label(tr_id("📍 Location", "toastNotifications:k81fpiypm")),
        Kind::Picture => label(tr_id("Sent an image", "toastNotifications:kahnxyft0")),
        Kind::Video => label(tr_id("🎥 Video", "toastNotifications:kajf40thw")),
        // (Teams writes this one in code, untranslated: module 754913.)
        Kind::Gif => content("📷 GIF".to_string()),
        Kind::BotCard(Some(summary)) => content(summary.clone()),
        Kind::BotCard(None) => content(tr_id("Sent a card", "activity:k3rxctdnm")),
        Kind::Nothing => content(tr_id(
            "Message has no preview",
            "toastNotifications:kcqeg7ug",
        )),
    }
}

/// Teams' words in the call's chat bubble for a message with no text: a
/// file, a voice message and a location have some; a picture, a video, a
/// card or an empty message gets no bubble (empty here).
pub fn bubble_words(kind: &Kind) -> String {
    use crate::i18n::tr_id;
    match kind {
        Kind::File => tr_id("Sent a file", "messaging:k8dmr6j2d"),
        Kind::Voice => tr_id("🎙 Audio message", "messaging:k71ajif3e"),
        Kind::Location => tr_id("📍 Location", "messaging:k9murfeyx"),
        Kind::Picture | Kind::Video | Kind::Gif | Kind::BotCard(_) | Kind::Nothing => String::new(),
    }
}

/// The emoticons of a message as text, as Teams' toast text (module
/// 754913 `P` with its picture hook, in every bundle that shows a
/// preview) reads them: an Emoji picture is its alt character, a
/// CustomEmoji `:alt:`, whitespace collapsed. OST's text strip drops
/// pictures, so a message of only emoticons would otherwise read as empty.
/// (Read by html5ever's tokenizer, html_safe: quotes and comments as a
/// browser reads them.) Used where the message's own text is empty.
pub fn emoji_text(content: &str) -> String {
    crate::html_safe::text_with_emoticons(content)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The toast's words for a new message, by what it is: a label
/// ([`Words::label`]) goes before the message's text, the others are for one
/// whose text is empty. None for a type Teams gives no toast to (they stay
/// as OST had them). A message of only emoticons is its emoticons (Teams'
/// text path), not "no preview".
/// `content` is the message's own, without what it quotes
/// ([`super::preview_text::own_content`]).
pub fn toast_words_for(
    messagetype: &str,
    content: &str,
    properties: Option<&serde_json::Value>,
    sender: &str,
) -> Option<Words> {
    if !TOAST_TYPES.contains(&messagetype) {
        return None;
    }
    let kind = kind(messagetype, content, properties, sender);
    let emoji = super::preview_text::preview_text(content);
    Some(if kind == Kind::Nothing && !emoji.is_empty() {
        Words {
            text: emoji,
            label: false,
        }
    } else {
        toast_words(&kind)
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "no_text_tests.rs"]
mod tests;
