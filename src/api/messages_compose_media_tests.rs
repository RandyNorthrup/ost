// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the fun picker and the compose box send as Teams sends it (pasted
//! pictures, custom emoji, stickers), and the meeting chat settings'
//! sentences the other tests don't reach.

use super::*;

fn media(kind: &str) -> ComposeMedia {
    ComposeMedia {
        kind: kind.into(),
        id: "0-wus-d1-abc".into(),
        title: "Cat & \"dog\"".into(),
        url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo".into(),
        width: 640,
        height: 480,
        file_size: 12_345,
        ..Default::default()
    }
}

#[test]
fn a_pasted_picture_goes_in_its_own_paragraph_at_its_size() {
    let html = compose_media_html(&media("pasted"));
    assert!(html.starts_with("</p><p><img "), "{html}");
    assert!(html.ends_with("></p><p>"), "{html}");
    for part in [
        "src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo\"",
        "data-inline-image=\"true\"",
        "data-file-size=\"12345\"",
        "width=\"640\" height=\"480\"",
        "id=\"0-wus-d1-abc\" itemid=\"0-wus-d1-abc\"",
        "itemtype=\"http://schema.skype.com/AMSImage\"",
    ] {
        assert!(html.contains(part), "{part} in {html}");
    }
}

#[test]
fn a_custom_emoji_sits_in_the_line_by_its_name() {
    let mut m = media("custom");
    m.id = "party;doc-1".into();
    let html = compose_media_html(&m);
    assert!(html.starts_with("<span contenteditable=\"false\"><img "));
    assert!(html.contains("alt=\"Cat & &quot;dog&quot;\""), "{html}");
    assert!(html.contains("itemid=\"party;doc-1\""));
    assert!(html.contains("itemtype=\"http://schema.skype.com/CustomEmoji\""));
    assert!(html.contains("style=\"width:20px;height:20px;\""));
}

#[test]
fn a_sticker_is_its_own_block_at_teams_size() {
    let html = compose_media_html(&media("sticker"));
    assert!(html.starts_with("</p><p>&nbsp;</p>\n<img "), "{html}");
    assert!(html.contains("height=\"180\""));
    assert!(html.contains("width=\"180\""));
    assert!(html.contains("itemtype=\"http://schema.skype.com/Sticker\""));
    assert!(html.contains("alt=\"Cat & &quot;dog&quot;\""));
}

#[test]
fn something_the_picker_doesnt_make_sends_nothing() {
    assert_eq!(compose_media_html(&media("video")), "");
    assert_eq!(compose_media_html(&ComposeMedia::default()), "");
}

#[test]
fn the_organizations_meeting_chat_settings_have_their_sentences() {
    for (value, text) in [
        (
            "InMeetingRestrictOrganizer",
            "Chat has been turned on for the duration of the meeting due to org policy.",
        ),
        (
            "ChatEnabledAnonymousDisabled",
            "Due to org policy, external people might not have access to the meeting chat.",
        ),
        (
            "InMeetingAnonymousDisabledRestrictOrganizer",
            "Due to org policy, external people might not have access to the meeting chat, and chat has been turned on for the duration of the meeting.",
        ),
    ] {
        assert_eq!(meeting_policy_text(value), text, "{value}");
    }
}

/// The box's text in RichText's export (TASK-1020): inline code, a quote
/// and a code block as the formatting bar makes them, a mention and a
/// custom emoji, with `at` put in the middle of the first line.
fn formatted_box(at: &str) -> String {
    format!(
        "<p>run <code>cargo test</code> with <a href=\"mention:8:orgid:ann#p1\">Ann</a>&nbsp;<img src=\"https://e/custom/party.png\" width=\"20\" height=\"20\">{at} now</p>\
         <blockquote><p>quoted line</p></blockquote>\
         <p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"codeBlockEditor-1\">&nbsp;</p><pre class=\"language-rust\" itemid=\"codeBlockEditor-1\"><code>fn main() {{\n    let x = 1;\n}}</code></pre>"
    )
}

fn party() -> ComposeMedia {
    let mut m = media("custom");
    m.id = "party;doc-1".into();
    m.title = "party".into();
    m.src = "https://e/custom/party.png".into();
    m.url = "https://e/custom/party/views/imgt2_anim".into();
    m
}

/// TASK-1020: with a picture, the text goes out formatted exactly as
/// without one (inline code, quote, code block with its lines and
/// language, the mention, the custom emoji), and the picture goes where it
/// was in the text, at its own size. Before, the picture path sent Qt's
/// own HTML: inline code as a white span, the quote and the code block as
/// plain lines.
#[test]
fn formats_go_out_the_same_with_a_picture_as_without() {
    let (without, mentions) = teams_html_with_media(&formatted_box(""), &[party()]);
    for part in [
        "<code>cargo test</code>",
        "<blockquote><p>quoted line</p></blockquote>",
        "<p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"codeBlockEditor-1\">",
        "<pre class=\"language-rust\" itemid=\"codeBlockEditor-1\"><code>fn main() {\n    let x = 1;\n}</code></pre>",
        "itemtype=\"http://schema.skype.com/Mention\"",
        "itemtype=\"http://schema.skype.com/CustomEmoji\"",
    ] {
        assert!(without.contains(part), "{part} in {without}");
    }
    assert!(!without.contains("background-color"), "{without}");
    assert_eq!(mentions.len(), 1);
    for kind in ["pasted", "image", "gif", "sticker"] {
        let mut pic = media(kind);
        pic.src = "file:///tmp/ost1020-pic.png".into();
        let at = "<img src=\"file:///tmp/ost1020-pic.png\" width=\"64\" height=\"48\">";
        let (with, with_mentions) =
            teams_html_with_media(&formatted_box(at), &[party(), pic.clone()]);
        let shown = compose_media_html(&pic);
        assert!(with.contains(&shown), "{kind}: {with}");
        // The same message once the picture is taken out…
        assert_eq!(with.replacen(&shown, "", 1), without, "{kind}");
        assert_eq!(with_mentions, mentions, "{kind}");
        // …the picture after the custom emoji and before " now", ahead of
        // the quote and the code block.
        let p = with.find(&shown).unwrap();
        assert!(with.find("CustomEmoji").unwrap() < p, "{kind}: {with}");
        assert!(p < with.find(" now").unwrap(), "{kind}: {with}");
        assert!(p < with.find("<blockquote>").unwrap(), "{kind}: {with}");
    }
    // A pasted picture keeps its size (the box's record of it).
    let mut pic = media("pasted");
    pic.src = "file:///tmp/ost1020-pic.png".into();
    pic.width = 64;
    pic.height = 48;
    let at = "<img src=\"file:///tmp/ost1020-pic.png\" width=\"64\" height=\"48\">";
    let (with, _) = teams_html_with_media(&formatted_box(at), &[party(), pic]);
    assert!(with.contains("width=\"64\" height=\"48\""), "{with}");
}

/// A pasted picture as the box holds it (not uploaded yet).
fn pasted_at(src: &str) -> ComposeMedia {
    ComposeMedia {
        kind: "pasted".into(),
        src: src.into(),
        path: src.into(),
        title: "image".into(),
        width: 64,
        height: 48,
        ..Default::default()
    }
}

/// A picture the box's HTML shows that wouldn't go: an `<img>` no item
/// names (teams_html_with_media leaves it out), or its place left as text.
#[test]
fn a_picture_that_wouldnt_go_is_counted_lost() {
    let p = "file:///home/u/.cache/ost/accounts/a/pasted/p1.png";
    let html =
        format!("<p><strong>hi</strong> bold<img src=\"{p}\" width=\"64\" height=\"48\"></p>");
    // Named: it goes.
    assert_eq!(lost_pictures(&html, &[pasted_at(p)]), 0);
    let (sent, _) = teams_html_with_media(&html, &[pasted_at(p)]);
    assert!(sent.contains("<img "), "{sent}");
    // Named by no item: it would go without it.
    assert_eq!(lost_pictures(&html, &[]), 1);
    assert_eq!(
        lost_pictures(&html, &[pasted_at("file:///elsewhere.png")]),
        1
    );
    let (sent, _) = teams_html_with_media(&html, &[]);
    assert!(!sent.contains("<img"), "{sent}");
    // Two pictures, one named.
    let two = format!("{html}<p><IMG width=\"1\" src=\"file:///b.png\"></p>");
    assert_eq!(lost_pictures(&two, &[pasted_at(p)]), 1);
    // Its place left as text, however written.
    for gone in [
        "<p>hi \u{fffc}</p>",
        "<p>hi &#65532;</p>",
        "<p>hi &#xFFFC;</p>",
    ] {
        assert_eq!(lost_pictures(gone, &[]), 1, "{gone}");
    }
    // No picture: nothing lost.
    assert_eq!(lost_pictures("<p><b>hi</b> &lt;img src=x&gt;</p>", &[]), 0);
    assert_eq!(lost_pictures("", &[]), 0);
}
