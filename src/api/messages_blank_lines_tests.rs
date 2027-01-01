// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A blank line between paragraphs (`<p>&nbsp;</p>`, as Teams and OST's
//! box send one) shows as Teams draws it and survives an edit (TASK-1239),
//! while the empty lines Teams sends around a GIF, sticker or picture still
//! show as nothing.

use super::*;

fn view(content: &str, from: &str) -> MessageView {
    let m = serde_json::json!({"id": "1797900000080", "messagetype": "RichText/Html", "content": content, "from": format!("https://x/contacts/{from}"), "imdisplayname": "X"});
    message_view(&m, "8:orgid:me", "Me").expect("a message")
}

/// Everything a message shows as text, part by part, with `¶` for each
/// empty line and `|` between the parts (a code block as its text).
fn shown(v: &MessageView) -> String {
    std::iter::once(v.html.clone())
        .chain(v.flow.iter().map(|p| {
            format!(
                "{}{}{}",
                p.html,
                p.quote.as_deref().unwrap_or_default(),
                p.code.as_ref().map(|c| c.text.as_str()).unwrap_or_default()
            )
        }))
        .collect::<Vec<_>>()
        .join("|")
        .replace(EMPTY_LINE, "¶")
        .replace("<p>&nbsp;</p>", "¶")
}

const PASTED: &str = r#"<img src="https://us-api.asm.skype.com/v1/objects/0-wus-d8-d40/views/imgo" itemtype="http://schema.skype.com/AMSImage" itemscope="png" data-inline-image="true" width="800" height="450" alt="image" itemid="0-wus-d8-d40">"#;
const TABLE: &str = "<table><tbody><tr><td><p>cell</p></td></tr></tbody></table>";

#[test]
fn a_received_blank_line_stays_where_it_was() {
    let pasted = format!("<p>{PASTED}</p>");
    // (content, empty lines in it)
    let cases: Vec<(String, usize)> = vec![
        ("<p>alpha</p><p>&nbsp;</p><p>beta</p>".into(), 1),
        ("<p>alpha</p><p>&nbsp;</p><p>&nbsp;</p><p>beta</p>".into(), 2),
        ("<p>&nbsp;</p><p>alpha</p><p>&nbsp;</p>".into(), 2),
        ("<ul><li>alpha</li></ul><p>&nbsp;</p><p>beta</p>".into(), 1),
        ("<p>alpha</p><p>&nbsp;</p><ol><li>beta</li></ol>".into(), 1),
        (
            "<p>alpha</p><p>&nbsp;</p><blockquote><p>quoted</p></blockquote><p>&nbsp;</p><p>beta</p>"
                .into(),
            2,
        ),
        (
            "<blockquote><p>alpha</p><p>&nbsp;</p><p>beta</p></blockquote>".into(),
            1,
        ),
        (
            "<blockquote><p>alpha</p></blockquote><p>&nbsp;</p><blockquote><p>beta</p></blockquote>"
                .into(),
            1,
        ),
        (
            "<p>alpha</p><p>&nbsp;</p><pre class=\"language-plaintext\"><code>codeword</code></pre><p>&nbsp;</p><p>beta</p>"
                .into(),
            2,
        ),
        (
            "<blockquote><p>alpha</p></blockquote><p>&nbsp;</p><pre class=\"language-plaintext\"><code>beta</code></pre>"
                .into(),
            1,
        ),
        (
            format!("<p>alpha</p><p>&nbsp;</p>{TABLE}<p>&nbsp;</p><p>beta</p>"),
            2,
        ),
        (format!("<p>alpha</p><p>&nbsp;</p>{pasted}"), 1),
        (
            format!("<p>alpha</p><p>&nbsp;</p>{pasted}<p>&nbsp;</p><p>beta</p>"),
            2,
        ),
    ];
    let mut wrong = Vec::new();
    for (content, n) in &cases {
        let without = content.replace("<p>&nbsp;</p>", "");
        for from in ["8:orgid:them", "8:orgid:me"] {
            let got = shown(&view(content, from));
            let plain = shown(&view(&without, from));
            let lines = got.matches('¶').count();
            // As many as it has, where they were, and nothing else changed.
            let alpha = got.find("alpha").unwrap_or(usize::MAX);
            let first = got.find('¶').unwrap_or(0);
            let placed = content.starts_with("<p>&nbsp;</p>") || alpha < first;
            if lines != *n || !placed || got.replace(['¶', '|'], "") != plain.replace('|', "") {
                wrong.push(format!(
                    "{content} ({from})\n   -> {got}\n   without: {plain}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// As Teams' fun picker and OST send them: each between two empty lines.
const GIF: &str = "<p>&nbsp;</p>\n<img src=\"https://media3.giphy.com/media/v1.Y2lk/YRPBhd3vscg5Fxx1DQ/giphy.gif\" width=\"444\" height=\"250\" alt=\"Cat (GIF Image)\" style=\"height:auto; margin-top:4px; max-width:100%\">\n<p>&nbsp;</p>";
const STICKER: &str = "<p>&nbsp;</p>\n<img src=\"https://teams.public.onecdn.static.microsoft/evergreen-assets/stickerassets/clippy-250x250/en-us/Clippy_HelloThere.gif?v=5\" height=\"180\" alt=\"Clippy\" width=\"180\" itemtype=\"http://schema.skype.com/Sticker\">\n<p>&nbsp;</p>";
const AMS: &str = r#"<p>&nbsp;</p><img src="https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" width="240" height="180" itemscope="image/png" itemtype="http://schema.skype.com/AMSImage" alt="Sticker image, hi" id="x_0-wus-d1-abc" itemid="0-wus-d1-abc"><p>&nbsp;</p>"#;

#[test]
fn teams_empty_lines_around_a_picture_still_show_as_nothing() {
    // (where the picture is, empty lines shown) as before TASK-1239: the
    // one before a picture after the text goes; the one after a picture
    // before more text is Teams' line there.
    let places = [
        ("", "", 0),
        ("<p>alpha</p>", "", 0),
        ("", "<p>beta</p>", 1),
        ("<p>alpha</p>", "<p>beta</p>", 2),
    ];
    let mut wrong = Vec::new();
    for (kind, pic) in [("gif", GIF), ("sticker", STICKER), ("picture", AMS)] {
        for (before, after, n) in places {
            let content = format!("{before}{pic}{after}");
            for from in ["8:orgid:them", "8:orgid:me"] {
                let v = view(&content, from);
                let got = shown(&v);
                // In the edit box: none (sending puts them back).
                let edit = v.edit_html.matches("<p>&nbsp;</p>").count();
                if got.matches('¶').count() != n || edit != 0 {
                    wrong.push(format!(
                        "{kind} {before:?} {after:?} ({from}): shown {got}, edit {}",
                        v.edit_html
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn an_edited_message_sends_its_blank_lines_back_unchanged() {
    for content in [
        "<p>alpha</p><p>&nbsp;</p><p>beta</p>",
        "<p>alpha</p><p>&nbsp;</p><p>&nbsp;</p><p>beta</p>",
        "<p>&nbsp;</p><p>alpha</p><p>&nbsp;</p>",
    ] {
        let mut sent = content.to_string();
        for round in 1..=2 {
            let v = view(&sent, "8:orgid:me");
            assert_eq!(
                v.edit_html.matches("<p>&nbsp;</p>").count(),
                content.matches("<p>&nbsp;</p>").count(),
                "round {round}: {}",
                v.edit_html
            );
            sent = teams_html_with_media(&v.edit_html, &v.edit_media).0;
            assert_eq!(sent, content, "round {round}");
        }
    }
}

#[test]
fn a_blank_line_sent_from_the_box_shows_when_read_back() {
    for (typed, n) in [
        ("<p>alpha</p><p>&nbsp;</p><p>beta</p>", 1),
        (
            "<p>alpha</p><p>&nbsp;</p><p>&nbsp;</p><p>&nbsp;</p><p>beta</p>",
            3,
        ),
    ] {
        let (sent, _) = teams_html_and_mentions(typed);
        for from in ["8:orgid:me", "8:orgid:them"] {
            let got = shown(&view(&sent, from));
            assert_eq!(got.matches('¶').count(), n, "{sent} ({from}): {got}");
        }
    }
}

#[test]
fn a_blank_line_copies_as_an_empty_line_and_previews_stay_text() {
    // Qt copies a no-break space as a space: an empty line is Qt's own
    // empty paragraph, but where Qt draws that as two lines (the first
    // thing shown) or as none (right before a table).
    const QT_EMPTY: &str = "<p style=\"-qt-paragraph-type:empty\"></p>";
    let cases = [
        (
            "<p>alpha</p><p>&nbsp;</p><p>beta</p>".to_string(),
            format!("<p>alpha</p>{QT_EMPTY}<p>beta</p>"),
        ),
        (
            "<p>&nbsp;</p><p>alpha</p><p>&nbsp;</p>".to_string(),
            format!("<p>&nbsp;</p><p>alpha</p>{QT_EMPTY}"),
        ),
    ];
    for (content, want) in &cases {
        let v = view(content, "8:orgid:them");
        assert_eq!(&v.html, want);
        // The chat list's preview, a notification and a quoted reply take
        // the message's text, as before: no "nbsp" in it.
        assert!(
            !v.text.contains("nbsp") && v.text.contains("alpha"),
            "{:?}",
            v.text
        );
        let q = quote_preview(content);
        assert!(!q.contains("nbsp") && q.contains("alpha"), "{q:?}");
    }
    let v = view(
        &format!("<p>alpha</p><p>&nbsp;</p>{TABLE}<p>&nbsp;</p><p>beta</p>"),
        "8:orgid:them",
    );
    assert!(v.html.contains("<p>&nbsp;</p><table"), "{}", v.html);
    assert!(
        v.html.contains(&format!("</table>{QT_EMPTY}<p>beta</p>")),
        "{}",
        v.html
    );
}
