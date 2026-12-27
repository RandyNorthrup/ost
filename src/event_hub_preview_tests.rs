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

/// Only a reply's quote is someone else's message: words the sender set as
/// a quotation themselves are their own.
#[test]
fn the_senders_own_quotation_stays() {
    assert_eq!(
        text("<blockquote>To be or not</blockquote>\n<p>who wrote this?</p>"),
        "To be or not who wrote this?"
    );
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
    // Another picture's description isn't text.
    assert_eq!(
        text(r#"<p>look <img src="https://chat.example/p.png" alt="a cat"></p>"#),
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
