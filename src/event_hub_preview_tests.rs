// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-1141: a new message's text as its banner and the in-call chat bubble
//! show it is Teams' preview text. Each test pushes a message and reads the
//! text (and TASK-1140's label) it is announced with.

use super::*;

/// A pushed rich text message's announced text and whether it is a label.
fn announced(content: &str) -> (String, bool) {
    announced_with(content, serde_json::json!({}))
}

fn announced_with(content: &str, properties: serde_json::Value) -> (String, bool) {
    let ev = serde_json::json!({
        "resourceType": "NewMessage",
        "resource": {
            "id": "1795000000001",
            "messagetype": "RichText/Html",
            "content": content,
            "from": "https://chat.example/v1/users/ME/contacts/8:orgid:them",
            "imdisplayname": "OST Test 2",
            "conversationLink": "https://chat.example/v1/users/ME/conversations/19:a@thread.v2",
            "properties": properties,
        }
    });
    let mut got = message_events(&ev.to_string());
    assert_eq!(got.len(), 1);
    let m = got.remove(0);
    (m.text, m.label)
}

fn text(content: &str) -> String {
    announced(content).0
}

/// A quoted message as Teams writes it.
fn quote(preview: &str) -> String {
    format!(
        "<blockquote itemscope itemtype=\"http://schema.skype.com/Reply\" itemid=\"1794000000001\"><strong itemprop=\"mri\" itemid=\"8:orgid:quoted\">OST Test 3</strong><span itemprop=\"time\" itemid=\"1794000000001\"></span><p itemprop=\"preview\">{preview}</p></blockquote>"
    )
}

const PICTURE: &str = r#"<p><img itemtype="http://schema.skype.com/AMSImage" src="https://chat.example/v1/objects/0-a/views/imgo" itemid="0-a"></p>"#;

#[test]
fn a_reply_shows_only_its_own_words() {
    let reply = format!("{}\n<p>I agree</p>", quote("Shall we meet?"));
    assert_eq!(text(&reply), "I agree");
    // A reply that quotes several messages.
    let three = ["First?", "Second?", "Third?"].map(quote).join("\n");
    assert_eq!(text(&format!("{three}\n<p>yes to all</p>")), "yes to all");
}

#[test]
fn a_quote_inside_the_quote_goes_with_it() {
    let nested = format!(
        "{}\n<p>mine</p>",
        quote("outer").replace(
            "</blockquote>",
            &format!(
                "{}<p>the outer quote's end</p></blockquote>",
                quote("inner")
            )
        )
    );
    assert_eq!(text(&nested), "mine");
    // An inner quote that never closes: the first end closes, as before.
    let unclosed = "<blockquote itemtype=\"http://schema.skype.com/Reply\" itemid=\"1\"><blockquote>x</blockquote><p>mine</p>";
    assert_eq!(text(unclosed), "mine");
}

/// Every blockquote goes, as in Teams' preview text (module 754913's hook
/// removes each `BLOCKQUOTE` element): one the sender set as a quotation
/// themselves too, one nested in it, and one that never closes (it runs to
/// the end, as a browser reads it).
#[test]
fn the_senders_own_quotation_goes_too() {
    assert_eq!(
        text("<blockquote>To be or not</blockquote>\n<p>who wrote this?</p>"),
        "who wrote this?"
    );
    assert_eq!(
        text(
            "<p>a</p>\n<BLOCKQUOTE class=\"x\">b<blockquote>c</blockquote>d</blockquote>\n<p>e</p>"
        ),
        "a e"
    );
    assert_eq!(text("<p>first</p><blockquote><p>never closed"), "first");
    // (A tag that only starts with the word is no blockquote.)
    assert_eq!(text("<blockquotes>kept</blockquotes>"), "kept");
}

/// A blockquote is read in any letter case on both sides, and the words
/// after it stay; so is a reply's quote card.
#[test]
fn a_blockquote_in_any_letter_case_goes_and_the_words_after_it_stay() {
    assert_eq!(text("<BLOCKQUOTE>x</BLOCKQUOTE> hello"), "hello");
    assert_eq!(
        text("<p>a</p><BlockQuote>x<bLoCkQuOtE>y</BLOCKquote>z</blockQUOTE >\n<p>hello</p>"),
        "a hello"
    );
    let upper = quote("Send me the plan").replace("blockquote", "BLOCKQUOTE");
    assert_eq!(text(&format!("{upper}<p>here it is</p>")), "here it is");
}

/// Only a real blockquote tag counts, as the HTML tokenizer strip_html
/// reads with sees it (Codex on #1136): `<blockquote>` written in another
/// tag's attribute value, in a comment or in a script is none, and an
/// apostrophe in the words opens nothing. A tag whose quote never closes
/// holds everything after it, so a browser shows none of that. (Blocks
/// side by side with nothing between them run together, as in the DOM's
/// text: the cases keep a space or a line break between them.)
#[test]
fn only_a_real_blockquote_tag_goes() {
    let preview = crate::api::preview_text::preview_text;
    assert_eq!(preview(r#"<p title="<blockquote>">Hello</p>"#), "Hello");
    assert_eq!(
        preview(
            r#"<p>a</p>
<blockquote><p title='</blockquote>'>b</p></blockquote>
<p>c</p>"#
        ),
        "a c"
    );
    assert_eq!(preview("<!-- <blockquote> --><p>Hello</p>"), "Hello");
    // (Text that isn't ASCII before and between the tags: a wrong byte
    // offset would cut inside a character and panic.)
    assert_eq!(
        preview(
            "<p>Zoë 🙂</p> <blockquote>ü 🙃</blockquote>\n<p>Grüße 👋</p> <BLOCKQUOTE>é</BLOCKQUOTE> ß"
        ),
        "Zoë 🙂 Grüße 👋 ß"
    );
    assert_eq!(
        preview("<!-- <blockquote --><blockquote>q</blockquote><p>Hello</p>"),
        "Hello"
    );
    assert_eq!(
        preview("<script><blockquote></script><p>Hello</p>"),
        "Hello"
    );
    assert_eq!(
        preview("<p>it's</p>\n<blockquote title='x'>q</blockquote>\n<p>fine</p>"),
        "it's fine"
    );
    assert_eq!(
        preview(r#"<p>keep</p><p title="x>gone <blockquote>q</blockquote> too"#),
        "keep"
    );
    // `<blockquote` in the attribute of a real blockquote, or of its end
    // tag, isn't where that tag starts (Codex on #1136); nor is one in
    // another tag's, or in an attribute the text ends in.
    for (html, words) in [
        (
            r#"<p>Before</p> <blockquote title="<blockquote">quoted</blockquote><p>After</p>"#,
            "Before After",
        ),
        (
            r#"<p>Before</p> <blockquote>q</blockquote title="</blockquote"><p>After</p>"#,
            "Before After",
        ),
        (
            r#"<p>Before</p> <p title="<blockquote">mine</p> <blockquote>q</blockquote><p>After</p>"#,
            "Before mine After",
        ),
        (
            r#"<p>Before</p> <blockquote>q</blockquote><p>After</p><blockquote title="<blockquote>x"#,
            "Before After",
        ),
    ] {
        assert_eq!(preview(html), words, "{html}");
    }
    // The quote card's end the same way: `</blockquote>` in an attribute
    // inside the quote doesn't end it.
    let tricky = quote(r#"<span title="</blockquote>">Send me the plan</span>"#);
    let (card, rest) = crate::api::messages::split_quote(&format!("{tricky}<p>here it is</p>"));
    assert_eq!(
        card.map(|q| q.preview),
        Some("Send me the plan".to_string())
    );
    assert_eq!(crate::api::strip_html(&rest).trim(), "here it is");
    assert_eq!(text(&format!("{tricky}<p>here it is</p>")), "here it is");
}

/// Thousands of short blockquotes, and nested ones that never close: the
/// one pass over the tags keeps what is outside them (the result only;
/// the time it takes is in the PR, timed by printing it here).
#[test]
fn a_long_message_of_quotes_keeps_only_its_own_words() {
    let pairs = "a <blockquote>b</blockquote> ".repeat(3600);
    assert!(pairs.len() > 100_000);
    let started = std::time::Instant::now();
    let shown = crate::api::preview_text::preview_text(&pairs);
    eprintln!(
        "preview text of {} bytes in 3600 blockquotes: {:?}",
        pairs.len(),
        started.elapsed()
    );
    assert_eq!(shown, vec!["a"; 3600].join(" "));
    let unclosed = format!(
        "<p>keep</p>{}",
        "<blockquote><blockquote>a</blockquote>".repeat(3000)
    );
    assert_eq!(crate::api::preview_text::preview_text(&unclosed), "keep");
    let open = format!("<p>keep</p>{}x", "<blockquote>".repeat(5000));
    assert_eq!(crate::api::preview_text::preview_text(&open), "keep");
    // (An end tag with no start is dropped; the words around it stay.)
    assert_eq!(
        crate::api::preview_text::preview_text("one</blockquote> two"),
        "one two"
    );
}

/// A forward without a note of its own: its words are the original's,
/// which Teams' preview text leaves out with the blockquote, so the banner
/// says what Teams' toast falls back to, never nothing; a note is shown.
#[test]
fn a_forward_shows_its_note_or_the_fallback() {
    let forward = "<blockquote itemtype=\"http://schema.skype.com/Forward\"><p>the original words</p></blockquote>";
    let ctx = serde_json::json!({ "originalMessageContext": serde_json::json!({
        "originalSender": "8:orgid:orig", "messageId": "1793000000001",
        "originalSentTime": 1793000000001_i64 }).to_string() });
    assert_eq!(
        announced_with(forward, ctx.clone()),
        ("Message has no preview".into(), false)
    );
    assert_eq!(
        announced_with(&format!("<p>see this</p>{forward}"), ctx),
        ("see this".into(), false)
    );
}

/// A GIPHY picture is "📷 GIF" beside the words, as Teams writes it, by its
/// host only: a picture elsewhere whose path names giphy.com is no GIF.
#[test]
fn a_giphy_picture_is_a_gif_beside_words() {
    let gif = |src: &str| format!("<p>look <img src=\"{src}\" alt=\"party\"> now</p>");
    let preview = |src: &str| crate::api::preview_text::preview_text(&gif(src));
    let media = "https://media1.giphy.com/media/abc/giphy.gif";
    let capitals = "https://GIPHY.com/x.gif";
    let path = "https://evil.example/giphy.com/x.gif";
    let longer = "https://giphy.com.evil.example/x.gif";
    assert_eq!(preview(media), "look 📷 GIF now");
    assert_eq!(preview(capitals), "look 📷 GIF now");
    assert_eq!(preview(path), "look now");
    assert_eq!(preview(longer), "look now");
    // The banner: Teams names a picture before the words unless "giphy.com",
    // in small letters, is anywhere in the message.
    assert_eq!(announced(&gif(media)), ("look 📷 GIF now".into(), false));
    assert_eq!(announced(&gif(capitals)), ("Sent an image".into(), true));
    assert_eq!(announced(&gif(path)), ("look now".into(), false));
    assert_eq!(announced(&gif(longer)), ("look now".into(), false));
}

/// TASK-1140's words for a reply's own content, not for what it quotes.
#[test]
fn a_reply_without_words_gets_the_words_for_what_it_is() {
    let picture = format!("{}\n{PICTURE}", quote("Send me the plan"));
    assert_eq!(announced(&picture), ("Sent an image".into(), true));
    let bare = quote("Send me the plan");
    assert_eq!(announced(&bare), ("Message has no preview".into(), false));
    let files = serde_json::json!({ "files": "[{\"itemid\":\"1\",\"fileName\":\"plan.docx\"}]" });
    assert_eq!(announced_with(&bare, files), ("Sent a file".into(), true));
}

/// A message of only emoticons keeps TASK-1140's answers: its emoticons, or
/// the label of the file sent with them.
#[test]
fn emoticons_alone_keep_their_words() {
    let smile = r#"<p><img itemtype="http://schema.skype.com/Emoji" itemid="smile" src="https://chat.example/s.png" alt="🙂"></p>"#;
    assert_eq!(announced(smile), ("🙂".into(), false));
    let files = serde_json::json!({ "files": "[{\"itemid\":\"1\",\"fileName\":\"plan.docx\"}]" });
    assert_eq!(announced_with(smile, files), ("Sent a file".into(), true));
    // An edit of one announces nothing, as before.
    let edited = serde_json::json!({ "edittime": "1795000000009" });
    assert_eq!(announced_with(smile, edited), (String::new(), false));
}

#[test]
fn a_line_break_is_a_space() {
    assert_eq!(text("<p>one<br>two<br/>three</p>"), "one two three");
    assert_eq!(text("<p>one</p>\r\n<p>two</p>"), "one two");
}

#[test]
fn an_emoticon_is_its_text_and_a_custom_emoji_its_name() {
    let html = concat!(
        r#"<p>nice <span class="animated-emoticon-20-smile"><img itemscope="" itemtype="http://schema.skype.com/Emoji" itemid="smile" src="https://chat.example/s.png" title="Smile" alt="🙂"></span>"#,
        r#" and <img itemtype="http://schema.skype.com/CustomEmoji" itemid="c1" src="https://chat.example/c.png" alt="party"> now</p>"#,
    );
    assert_eq!(text(html), "nice 🙂 and :party: now");
    // Another picture's description isn't text, nor its name for the banner.
    assert_eq!(
        announced(r#"<p>look <img src="https://chat.example/p.png" alt="a cat"></p>"#),
        ("Sent an image".into(), true)
    );
    assert_eq!(
        crate::api::preview_text::preview_text(
            r#"<p>look <img src="https://chat.example/p.png" alt="a cat"></p>"#
        ),
        "look"
    );
}

#[test]
fn spaces_are_collapsed() {
    assert_eq!(
        text("<p>  a &nbsp;&nbsp; b\n\n\t c&nbsp;</p>\n<p>&nbsp;</p>"),
        "a b c"
    );
}

/// Entities are read once: what someone typed as HTML shows as they typed it.
#[test]
fn text_that_looks_like_html_stays_text() {
    assert_eq!(text("<p>Tom &amp; Ada&#39;s</p>"), "Tom & Ada's");
    assert_eq!(
        text("<p>&lt;blockquote&gt;a&lt;br&gt;b&lt;/blockquote&gt;</p>"),
        "<blockquote>a<br>b</blockquote>"
    );
    assert_eq!(text("<p>write &amp;lt;b&amp;gt;</p>"), "write &lt;b&gt;");
}

#[test]
fn a_code_block_and_a_table_read_on_one_line() {
    assert_eq!(
        text(
            "<p>see</p>\r\n<pre class=\"language-rust\"><code>let x = 1;\n    let y = x &lt; 2;<br>end</code></pre>"
        ),
        "see let x = 1; let y = x < 2; end"
    );
    assert_eq!(
        text(
            "<table><tbody>\r\n<tr>\r\n<td>Day</td>\r\n<td>Who</td>\r\n</tr>\r\n<tr>\r\n<td>Mon</td>\r\n<td>Ada</td>\r\n</tr>\r\n</tbody></table>"
        ),
        "Day Who Mon Ada"
    );
}
