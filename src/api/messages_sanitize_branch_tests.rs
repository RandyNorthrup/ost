// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the message sanitiser keeps, rewrites and refuses where the other
//! tests don't go (TASK-0657.01): elements whose closing tag is cut off,
//! pictures that only look like Teams' emoticons, custom emoji or shared
//! contacts, Loop links it doesn't unfurl, tables and links closed from
//! outside, and styles that only look like colours.

use super::*;

const EMOJI: &str = "itemtype=\"http://schema.skype.com/Emoji\"";
const LOOP: &str = "itemtype=\"http://schema.skype.com/FluidAutoEmbedLink\"";

/// `html` with its pictures marked, as the timeline and the edit box take
/// it: the HTML and the marked tags.
fn marked(html: &str) -> (String, Vec<String>) {
    sanitize_core(html, &[], true, false)
}

/// A closing tag cut off at the end of the message still ends what is
/// dropped with its content: only the cut-off tag shows, as text.
#[test]
fn a_closing_tag_cut_off_still_drops_the_content() {
    assert_eq!(
        sanitize_html("a<script>steal()</script"),
        "a&lt;/script",
        "a script"
    );
    assert_eq!(
        sanitize_html("a<video src=x>Video-Clip</video"),
        "a&lt;/video",
        "a clip's fallback text"
    );
    let (html, pics) = marked(&format!(
        "see <a href=\"https://loop.cloud.microsoft/p/1\" {LOOP}>Plan</a"
    ));
    assert_eq!(html, "see <img src=\"ost-pic:0\">&lt;/a");
    assert_eq!(pics.len(), 1, "{pics:?}");
}

/// A Loop link's marker takes its text with it, also when it is never
/// closed: the rest of the message is the link's text then.
#[test]
fn a_loop_link_never_closed_takes_the_rest_as_its_text() {
    let (html, pics) = marked(&format!(
        "<p>see <a href=\"https://loop.cloud.microsoft/p/1\" {LOOP}>Plan and the rest"
    ));
    assert_eq!(html, "<p>see <img src=\"ost-pic:0\"></p>");
    assert_eq!(
        attr(&pics[0], "href").as_deref(),
        Some("https://loop.cloud.microsoft/p/1")
    );
}

/// Only an https Loop link is unfurled: another address isn't marked as a
/// Loop component, and is a link only where a message's links may go.
#[test]
fn a_loop_link_is_unfurled_only_over_https() {
    let (html, pics) = marked(&format!(
        "<a href=\"http://loop.example/p\" {LOOP}>Plan</a>"
    ));
    assert_eq!(html, "<a href=\"http://loop.example/p\">Plan</a>");
    assert!(pics.is_empty(), "{pics:?}");
    for bad in [
        format!("<a href=\"javascript:alert(1)\" {LOOP}>Plan</a>"),
        format!("<a href=\"file:///etc/passwd\" {LOOP}>Plan</a>"),
        format!("<a {LOOP}>Plan</a>"),
    ] {
        let (html, pics) = marked(&bad);
        assert_eq!(html, "Plan", "{bad}");
        assert!(pics.is_empty(), "{bad}: {pics:?}");
    }
}

/// A clip is marked for the client only when it is Teams' own kind; any
/// other video goes, marked or not, with its fallback text.
#[test]
fn only_teams_own_clips_are_marked() {
    let (html, pics) = marked(
        "a<video src=\"https://x.asm.skype.com/v1/objects/0-a/views/video\" itemtype=\"http://schema.skype.com/AMSVideo\">Video-Clip</video>b",
    );
    assert_eq!(html, "a<img src=\"ost-pic:0\">b");
    assert!(pics[0].starts_with("video "), "{pics:?}");
    for other in [
        "a<video src=\"https://evil.example/v.mp4\">fallback</video>b",
        "a<video src=\"https://evil.example/v.mp4\" itemtype=\"http://schema.skype.com/Other\">fallback</video>b",
    ] {
        let (html, pics) = marked(other);
        assert_eq!(html, "ab", "{other}");
        assert!(pics.is_empty(), "{other}: {pics:?}");
    }
    // A closing tag with no clip open takes nothing with it.
    assert_eq!(marked("a</video>b"), ("ab".to_string(), Vec::new()));
}

/// An emoticon is drawn from its id only when the id is one (letters,
/// digits, `_` and `-`, at most 80): the client makes an address of it.
/// Any other shows as its character.
#[test]
fn an_emoticons_id_is_used_only_when_it_is_one() {
    let img = |id: &str| format!("<img {EMOJI} itemid=\"{id}\" alt=\"\u{1F600}\" title=\"Smile\">");
    let longest = "a".repeat(80);
    for id in ["1f600_smile-tone2", &longest] {
        assert_eq!(
            sanitize_html(&img(id)),
            format!(
                "<img src=\"ost-emoticon:{id}\" width=\"20\" height=\"20\" alt=\"\u{1F600}\" title=\"Smile\">"
            )
        );
    }
    let too_long = "a".repeat(81);
    for id in ["", "../../etc/passwd", "smile?x=1", "a b", &too_long] {
        assert_eq!(sanitize_html(&img(id)), "\u{1F600}", "{id:?}");
    }
}

/// A custom emoji is rebuilt from its id alone, `{name};{document}`; one
/// that isn't an id shows as its alt text, never with its own address.
#[test]
fn a_custom_emoji_without_a_proper_id_shows_as_its_name() {
    let img = |id: &str| {
        format!(
            "<img itemtype=\"http://schema.skype.com/CustomEmoji\" {id} src=\"https://evil.example/e.png\" alt=\"party &lt;b&gt;\">"
        )
    };
    assert_eq!(
        sanitize_html(&img("itemid=\"party;0-wus-d1-ab\"")),
        "<img src=\"ost-custom-emoji:0-wus-d1-ab\" width=\"20\" height=\"20\" alt=\"party\">"
    );
    for id in [
        "itemid=\"party;../../x\"",
        "itemid=\"party\"",
        "itemid=\"a b;0-wus-d1-ab\"",
        "",
    ] {
        assert_eq!(sanitize_html(&img(id)), "party &lt;b&gt;", "{id}");
    }
}

/// The ID card is a shared contact's icon only inside Teams' shared
/// contact span; sent on its own it is the emoticon it is.
#[test]
fn an_id_card_is_a_contacts_icon_only_in_a_shared_contact() {
    let card = format!("<img {EMOJI} itemid=\"idcard\" alt=\"\u{1FAAA}\" title=\"ID card\">");
    assert_eq!(
        sanitize_html(&format!(
            "<span itemscope=\"Share_Contact_Card\">{card}</span>Ann"
        )),
        "<img src=\"ost-contact-card\" width=\"20\" height=\"20\" alt=\"\u{1FAAA}\">Ann"
    );
    let emoticon = "<img src=\"ost-emoticon:idcard\" width=\"20\" height=\"20\" alt=\"\u{1FAAA}\" title=\"ID card\">";
    for html in [
        format!("<span itemscope=\"\">{card}</span>"),
        // The shared contact before it isn't its own.
        format!("<span itemscope=\"Share_Contact_Card\">x</span><span>{card}</span>"),
        card.clone(),
    ] {
        let out = sanitize_html(&html);
        assert!(out.ends_with(emoticon), "{html}: {out}");
        assert!(!out.contains(CONTACT_CARD_SRC), "{html}: {out}");
    }
}

/// A picture the client can't show leaves its description; without one it
/// leaves nothing in the message, but the edit box still learns that it
/// was there.
#[test]
fn a_picture_without_a_description_is_still_known_to_the_edit() {
    let html = "<p>a<img src=\"https://evil.example/track.gif\">b</p>";
    assert_eq!(sanitize_html(html), "<p>ab</p>");
    let (out, pics) = marked(html);
    assert_eq!(out, "<p>a<!--ost-unknown-pic:0-->b</p>");
    assert_eq!(pics, ["img src=\"https://evil.example/track.gif\""]);
    assert_eq!(unknown_pic_marks_dropped(&out), "<p>ab</p>");
    assert_eq!(
        unknown_pics_kept(&out, &pics).matches(KEPT_PIC_SRC).count(),
        1
    );
}

/// The paragraph Teams' code block editor leaves is dropped with its
/// content, to the end of the message when it is never closed.
#[test]
fn a_code_block_editors_paragraph_never_closed_goes_to_the_end() {
    assert_eq!(
        sanitize_html(
            "<p>keep</p><p itemtype=\"http://schema.skype.com/CodeBlockEditor\">&nbsp;<pre>x</pre>"
        ),
        "<p>keep</p>"
    );
    // Any other paragraph type is just a paragraph.
    assert_eq!(
        sanitize_html("<p itemtype=\"http://schema.skype.com/Other\">x</p>"),
        "<p>x</p>"
    );
}

/// A table closed from outside (its quote ends first) counts as closed:
/// it doesn't use up the tables a message may nest.
#[test]
fn tables_closed_by_what_is_around_them_dont_count_as_open() {
    let max = crate::html_safe::MAX_TABLE_DEPTH;
    let html = "<blockquote><table><tr><td>x</blockquote>".repeat(max + 1);
    let out = sanitize_html(&html);
    for tag in ["<table", "</table>", "</td></tr></table></blockquote>"] {
        assert_eq!(out.matches(tag).count(), max + 1, "{tag} in {out}");
    }
}

/// A link that isn't kept has no closing tag either, whoever closes it;
/// and a closing tag with no link open is dropped.
#[test]
fn a_refused_link_leaves_no_closing_tag() {
    assert_eq!(
        sanitize_html("<ul><li><a href=\"javascript:alert(1)\">y</ul>after"),
        "<ul><li>y</li></ul>after"
    );
    assert_eq!(
        sanitize_html("<a href=\"data:text/html,x\">y</a>z"),
        "yz",
        "closed by itself"
    );
    assert_eq!(sanitize_html("<a>y"), "y", "never closed, no address");
    assert_eq!(sanitize_html("y</a>z"), "yz", "none open");
}

/// A status note's bare address becomes a link, its sentence's full stop
/// left out; one inside a link already isn't linked again.
#[test]
fn a_notes_address_inside_a_link_is_not_linked_twice() {
    assert_eq!(
        sanitize_note_html(
            "<a href=\"https://a.example\">see https://a.example <b>now</b></a> or http://b.example/x."
        ),
        "<a href=\"https://a.example\">see https://a.example <b>now</b></a> or <a href=\"http://b.example/x\">http://b.example/x</a>."
    );
}

/// Only a whole colour is one: a `#` with letters that aren't hex digits,
/// too many of them, or an rgb() cut off or with words in it is left out,
/// and a declaration without a value doesn't take the others with it.
#[test]
fn only_whole_colours_and_sizes_are_kept() {
    for (style, kept) in [
        ("color:#abc", Some("color:#abc")),
        ("color:#aabbccdd", Some("color:#aabbccdd")),
        ("color:#aabbccdde", None),
        ("color:#ggg", None),
        ("color:rgb(1, 2, 3", None),
        ("color:rgb(var(--x))", None),
        ("bold;color:#abc", Some("color:#abc")),
        ("font-size:14em", None),
        ("font-size:px", None),
        ("font-size: 14.6 px", Some("font-size:15px")),
        ("font-size:larger;color:#abc", Some("color:#abc")),
    ] {
        assert_eq!(text_style(style).as_deref(), kept, "{style}");
    }
}

/// Teams' line and header cells are kept (the cells as every cell, with
/// none of the sender's attributes), a language's name may have a `#` or a
/// `-`, and a span OST doesn't keep leaves no closing tag when it is never
/// closed.
#[test]
fn lines_header_cells_and_plain_spans_leave_only_what_teams_draws() {
    assert_eq!(sanitize_html("a<hr onclick=\"x()\">b"), "a<hr>b");
    let cell = "style=\"padding-left:5px;padding-right:5px;vertical-align:middle\"";
    let table = sanitize_html(
        "<table background=\"https://evil.example/t.png\"><tr><th onclick=\"x()\">h</th><td>c</td></tr></table>",
    );
    assert!(
        table.ends_with(&format!(
            "<tr><th {cell}>h</th><td {cell}>c</td></tr></table>"
        )),
        "{table}"
    );
    assert!(
        !table.contains("evil") && !table.contains("onclick"),
        "{table}"
    );
    for lang in ["c#", "objective-c"] {
        let block = format!("<pre class=\"language-{lang}\">x</pre>");
        assert_eq!(sanitize_html(&block), block);
    }
    assert_eq!(sanitize_html("<span class=\"x\">y"), "y");
}

/// A bot's XHTML may close an empty span in its own tag: that opens
/// nothing, so the mention around it ends where its own closing tag stands
/// and the words after it aren't drawn as part of the name.
#[test]
fn a_self_closed_span_leaves_the_mention_around_it_whole() {
    let mention = |inner: &str| {
        sanitize_html(&format!(
            "<span itemtype=\"http://schema.skype.com/Mention\" itemid=\"0\">{inner}</span> hi"
        ))
    };
    let whole = "<span class=\"mention\">Ann Lee</span> hi";
    assert_eq!(mention("Ann Lee"), whole);
    assert_eq!(mention("Ann<span/> Lee"), whole);
    assert_eq!(mention("Ann<span class=\"x\" /> Lee"), whole);
}
