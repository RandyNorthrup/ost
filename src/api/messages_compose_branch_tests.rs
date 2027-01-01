// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the compose box's HTML becomes on its way out, what an edit adds
//! to or takes from its message, and what the edit box is given, where the
//! other tests don't go (TASK-0657.01).

use super::*;
use serde_json::{Value, json};

fn sent(qt: &str) -> String {
    teams_html_with_media(qt, &[]).0
}

/// The body of the box's document goes out; HTML without a whole body
/// element goes out as it is, none of it cut away.
#[test]
fn only_a_whole_body_element_is_cut_out_of_the_document() {
    assert_eq!(
        sent("<html><head><title>t</title></head><body class=\"x\"><p>hi</p></body></html>"),
        "<p>hi</p>"
    );
    assert_eq!(sent("<body><p>no end</p>"), "<p>no end</p>");
    assert_eq!(sent("<p>no start</p></body>"), "<p>no start</p>");
    assert_eq!(sent("</body><p>swapped</p><body>"), "<p>swapped</p>");
}

/// The formatting bar's indent goes out in pixels; none, or one that
/// isn't a number, is a plain paragraph.
#[test]
fn an_indent_goes_out_only_when_there_is_one() {
    assert_eq!(
        sent("<p style=\"margin-left: 40px;\">in</p>"),
        "<p style=\"margin-left:40px\">in</p>"
    );
    for style in ["margin-left:0px", "margin-left:auto", "margin-left:-40px"] {
        assert_eq!(
            sent(&format!("<p style=\"{style}\">in</p>")),
            "<p>in</p>",
            "{style}"
        );
    }
}

/// A numbered list keeps a first number other than 1, 0 too, which Teams'
/// editor writes as well (TASK-1171), and nothing else a `start` may say; a
/// bulleted list has none.
#[test]
fn a_lists_first_number_goes_out_unless_it_is_one() {
    assert_eq!(
        sent("<ol start=\"3\"><li>c</li></ol>"),
        "<ol start=\"3\"><li>c</li></ol>"
    );
    assert_eq!(
        sent("<ol start=\"0\"><li>c</li></ol>"),
        "<ol start=\"0\"><li>c</li></ol>"
    );
    for start in ["1", "-2", "x"] {
        assert_eq!(
            sent(&format!("<ol start=\"{start}\"><li>c</li></ol>")),
            "<ol><li>c</li></ol>",
            "{start}"
        );
    }
    assert_eq!(
        sent("<ul start=\"3\"><li>c</li></ul>"),
        "<ul><li>c</li></ul>"
    );
}

/// A code block goes out with its language and the editor's id; without
/// them, or with a language that isn't a name, as plain text. Its line
/// breaks are the code's, and stay.
#[test]
fn a_code_block_goes_out_with_a_language_that_is_a_name() {
    assert_eq!(
        sent(
            "<pre class=\"language-cpp\" itemid=\"codeBlockEditor-1\"><code>a\n  b</code></pre><p>x\ny</p>"
        ),
        "<pre class=\"language-cpp\" itemid=\"codeBlockEditor-1\"><code>a\n  b</code></pre><p>xy</p>"
    );
    for class in ["", "class=\"code\"", "class=\"language-a b\""] {
        assert_eq!(
            sent(&format!("<pre {class}>a</pre>")),
            "<pre class=\"language-plaintext\">a</pre>",
            "{class}"
        );
    }
}

/// The space after a mention is Teams' no-break space in a line, but code
/// keeps the space it was written with.
#[test]
fn a_space_after_a_mention_in_code_stays_a_plain_space() {
    let ann = "<a href=\"mention:8:orgid:ann\">Ann</a>";
    let line = sent(&format!("<p>{ann} hi</p>"));
    assert!(line.ends_with("Ann</span>&nbsp;hi</p>"), "{line}");
    let code = sent(&format!("<pre>{ann} hi</pre>"));
    assert!(code.ends_with("Ann</span> hi</pre>"), "{code}");
}

/// Bold as a weight of 600 or more or as the word, underline and
/// strikethrough become Teams' tags, closed innermost first; a lighter
/// weight is no bold. A closing span with none open is dropped.
#[test]
fn a_spans_formatting_becomes_teams_tags() {
    for (style, want) in [
        ("font-weight:600", "<b>x</b>"),
        ("font-weight:bold", "<b>x</b>"),
        ("font-weight:500", "x"),
        ("text-decoration: line-through", "<s>x</s>"),
        (
            "font-weight:700; font-style:italic; text-decoration: underline line-through",
            "<b><i><u><s>x</s></u></i></b>",
        ),
    ] {
        assert_eq!(
            sent(&format!("<span style=\"{style}\">x</span>")),
            want,
            "{style}"
        );
    }
    assert_eq!(sent("x</span>y"), "xy");
}

/// Emphasis goes out under one name, however the box wrote it.
#[test]
fn emphasis_goes_out_under_teams_names() {
    for (tag, teams) in [
        ("strong", "b"),
        ("i", "i"),
        ("em", "i"),
        ("u", "u"),
        ("s", "s"),
        ("strike", "s"),
        ("del", "s"),
    ] {
        assert_eq!(
            sent(&format!("<p>a <{tag}>x</{tag}></p>")),
            format!("<p>a <{teams}>x</{teams}></p>"),
            "{tag}"
        );
    }
}

/// A line break inside a paragraph (Shift+Enter) goes out where it was.
#[test]
fn a_line_break_inside_a_paragraph_goes_out() {
    assert_eq!(sent("<p>a<br />b</p><p>c</p>"), "<p>a<br>b</p><p>c</p>");
}

/// A web link goes out as Teams' compose writes it, over http as over
/// https; any other address isn't sent.
#[test]
fn only_web_links_go_out_with_their_address() {
    assert_eq!(
        sent("<a href=\"http://a.example/x\">x</a>"),
        "<a href=\"http://a.example/x\" rel=\"noreferrer noopener\" target=\"_blank\" title=\"http://a.example/x\">x</a>"
    );
    for href in ["file:///etc/passwd", "javascript:x()", "ost:thing", ""] {
        let out = sent(&format!("<p>see <a href=\"{href}\">the plan</a></p>"));
        assert!(!out.contains("href"), "{href}: {out}");
        assert!(out.contains("the plan"), "{href}: {out}");
    }
}

/// A picture goes out only as the item that names it: one no item names,
/// or without an address, sends no `<img>` at all, never the box's own
/// local address.
#[test]
fn a_picture_no_item_names_never_goes_out() {
    let gif = ComposeMedia {
        src: "file:///tmp/a.gif".into(),
        kind: "gif".into(),
        url: "https://media.giphy.com/a.gif".into(),
        title: "cat".into(),
        width: 10,
        height: 10,
        ..Default::default()
    };
    let (html, _) = teams_html_with_media(
        "<p>a<img src=\"file:///tmp/a.gif\">b<img src=\"file:///home/u/secret.png\">c<img alt=\"x\">d</img></p>",
        &[gif],
    );
    assert!(!html.contains("file:"), "{html}");
    assert_eq!(html.matches("<img").count(), 1, "{html}");
    assert!(
        html.contains("src=\"https://media.giphy.com/a.gif\""),
        "{html}"
    );
    assert!(html.ends_with("bcd</p>"), "{html}");
}

/// A bot is mentioned with its app; one without is still a bot's mention,
/// its app left empty. A person's id is never split at a `|`.
#[test]
fn a_bots_mention_carries_its_app_when_it_has_one() {
    let one = |href: &str| {
        let (_, mut m) = teams_html_with_media(&format!("<a href=\"{href}\">N</a>"), &[]);
        assert_eq!(m.len(), 1, "{href}");
        let m = m.remove(0);
        (m.mention_type, m.mri, m.app_id)
    };
    assert_eq!(
        one("mention-bot:28:b|app-1"),
        ("bot", "28:b".into(), "app-1".into())
    );
    assert_eq!(
        one("mention-bot:28:b"),
        ("bot", "28:b".into(), String::new())
    );
    assert_eq!(
        one("mention:8:orgid:a|app-1"),
        ("person", "8:orgid:a|app-1".into(), String::new())
    );
    // A bot's link has no pick to take off: its app isn't lost behind a `#`.
    assert_eq!(
        one("mention-bot:28:b#1|app-1"),
        ("bot", "28:b#1".into(), "app-1".into())
    );
}

/// The pick a mention's link carries in the box (what follows the `#`) is
/// ours: the id goes out without it, a person's as a team's.
#[test]
fn a_mentions_pick_never_goes_out_with_its_id() {
    let mri = |href: &str| {
        teams_html_with_media(&format!("<a href=\"{href}\">N</a>"), &[])
            .1
            .remove(0)
            .mri
    };
    assert_eq!(mri("mention:8:orgid:a#p1"), "8:orgid:a");
    assert_eq!(
        mri("mention-team:19:t@thread.tacv2#p1"),
        "19:t@thread.tacv2"
    );
}

/// The same pick's next word joins its mention only when nothing but
/// spaces came between; another pick of the same person is a mention of
/// its own.
#[test]
fn only_the_same_picks_next_word_joins_its_mention() {
    let names = |qt: &str| -> Vec<String> {
        teams_html_with_media(qt, &[])
            .1
            .into_iter()
            .map(|m| m.display_name)
            .collect()
    };
    let word = |pick: &str, w: &str| format!("<a href=\"mention:8:orgid:a#{pick}\">{w}</a>");
    let (ann, lee) = (word("p1", "Ann"), word("p1", "Lee"));
    assert_eq!(names(&format!("{ann}&nbsp;{lee}")), ["Ann Lee"]);
    assert_eq!(names(&format!("{ann}{lee}")), ["AnnLee"]);
    assert_eq!(names(&format!("{ann} or {lee}")), ["Ann", "Lee"]);
    assert_eq!(
        names(&format!("{ann}&nbsp;{}", word("p2", "Lee"))),
        ["Ann", "Lee"]
    );
}

/// The message and body of an edit of `props`' message, with `x` applied.
fn edited(props: Value, x: &EditExtras) -> Value {
    let original = json!({"id": "1", "content": "<p>old</p>", "properties": props});
    let mut b = edit_body(&original, "<p>new</p>", None, 7);
    apply_edit_extras(&mut b, &original, x);
    b
}

/// `properties.{key}` of an edit's body, a list as JSON text.
fn list_of(body: &Value, key: &str) -> Value {
    serde_json::from_str(body["properties"][key].as_str().expect("JSON text")).expect("a list")
}

/// A message's files are read as a list or as its JSON text; a message
/// that never had any takes the added one alone, and one whose list can't
/// be read doesn't stop the edit.
#[test]
fn an_edits_files_are_the_messages_less_those_removed_and_the_new() {
    let a = json!({"objectUrl": "https://x/a.txt"});
    let b = json!({"objectUrl": "https://x/b.txt"});
    let new = json!({"objectUrl": "https://x/c.txt"});
    let remove_a = EditExtras {
        removed_files: vec!["https://x/a.txt".into()],
        ..Default::default()
    };
    assert_eq!(
        list_of(&edited(json!({"files": [a, b]}), &remove_a), "files"),
        json!([b]),
        "a list"
    );
    // Taking out one it doesn't have takes out nothing.
    assert_eq!(
        list_of(
            &edited(json!({"files": json!([b]).to_string()}), &remove_a),
            "files"
        ),
        json!([b])
    );
    let add = EditExtras {
        added_files: vec![new.clone()],
        ..Default::default()
    };
    for props in [json!({}), json!({"files": 7}), json!({"files": "not json"})] {
        assert_eq!(
            list_of(&edited(props.clone(), &add), "files"),
            json!([new]),
            "{props}"
        );
    }
}

/// Only the Loop component taken out goes, with its card; another Loop
/// component and a card of another kind stay, and only a Loop card gets
/// its span back in the text (one without an id has none to write).
#[test]
fn taking_out_one_loop_component_keeps_the_other_cards() {
    let fluid = |id: Option<&str>, url: Option<&str>| {
        let mut c =
            json!({"contentType": "application/vnd.microsoft.card.fluidEmbedCard", "content": {}});
        if let Some(id) = id {
            c["cardClientId"] = id.into();
        }
        if let Some(u) = url {
            c["content"]["componentUrl"] = u.into();
        }
        c
    };
    let gone = fluid(Some("l1"), Some("https://x/l1"));
    let stays = fluid(Some("l2"), Some("https://x/l2"));
    let no_url = fluid(Some("l3"), None);
    let no_id = fluid(None, Some("https://x/l4"));
    let adaptive = json!({"contentType": "application/vnd.microsoft.card.adaptive", "cardClientId": "l1",
                          "content": {"componentUrl": "https://x/l1"}});
    let cards = json!([gone, stays, no_url, no_id, adaptive]);
    let b = edited(
        json!({"cards": cards.to_string()}),
        &EditExtras {
            removed_loops: vec!["https://x/l1".into()],
            ..Default::default()
        },
    );
    assert_eq!(
        list_of(&b, "cards"),
        json!([stays, no_url, no_id, adaptive])
    );
    let content = b["content"].as_str().unwrap();
    assert_eq!(
        content,
        format!(
            "<p>new</p>{}{}",
            super::super::outbox::loop_embed_span("l2"),
            super::super::outbox::loop_embed_span("l3")
        )
    );
}

/// A Loop component the edited text still holds isn't written twice.
#[test]
fn a_loop_component_still_in_the_text_is_not_written_again() {
    let card = json!([{"contentType": "application/vnd.microsoft.card.fluidEmbedCard", "cardClientId": "l1"}]);
    let original = json!({"id": "1", "content": "", "properties": {"cards": card.to_string()}});
    let content = format!("<p>new</p>{}", super::super::outbox::loop_embed_span("l1"));
    let mut b = edit_body(&original, &content, None, 7);
    apply_edit_extras(&mut b, &original, &EditExtras::default());
    assert_eq!(b["content"], content);
}

/// The media-store objects an edit refers to: the message's own less the
/// clips taken out, and each new one once.
#[test]
fn an_edits_media_references_are_each_there_once() {
    let original =
        json!({"id": "1", "content": "", "amsreferences": ["0-a", "0-b"], "properties": {}});
    let mut b = edit_body(&original, "<p>new</p>", None, 7);
    apply_edit_extras(
        &mut b,
        &original,
        &EditExtras {
            removed_clips: vec!["0-b".into()],
            ams_references: vec!["0-a".into(), "0-c".into(), "0-c".into()],
            ..Default::default()
        },
    );
    assert_eq!(b["amsreferences"], json!(["0-a", "0-c"]));
}

/// A post with an announcement's banner is edited as an announcement;
/// an empty reply permission changes nothing.
#[test]
fn an_edited_announcement_stays_one() {
    let banner = json!([{"contentType": ANNOUNCEMENT_BANNER, "content": {}}]);
    let x = EditExtras {
        post: true,
        reply_permission: Some(String::new()),
        ..Default::default()
    };
    let b = edited(
        json!({"cards": banner.to_string(), "replyPermission": "AuthorAndOwners"}),
        &x,
    );
    assert_eq!(b["postType"], "Announcement");
    assert_eq!(b["properties"]["replyPermission"], "AuthorAndOwners");
    let b = edited(json!({"cards": "[]"}), &x);
    assert_eq!(b["postType"], "Standard");
    assert!(b["properties"].get("replyPermission").is_none(), "{b}");
}

/// The edit box shows each thing where it was, but keeps one item for the
/// same emoticon however often it stands in the text.
#[test]
fn an_emoticon_used_twice_is_one_item_of_the_edit_box() {
    let img = format!(
        "<img src=\"{EMOTICON_SRC}smile\" width=\"20\" height=\"20\" alt=\"\u{1F600}\" title=\"Smile\">"
    );
    let (html, media) = edit_form(&format!("<p>{img} and {img}</p>"), &[], &[]);
    assert_eq!(html, format!("<p>{img} and {img}</p>"));
    assert_eq!(media.len(), 1, "{media:?}");
    let m = &media[0];
    assert_eq!(
        (
            m.kind.as_str(),
            m.id.as_str(),
            m.title.as_str(),
            m.unicode.as_str()
        ),
        ("emoji", "smile", "Smile", "\u{1F600}")
    );
}

/// A stand-in of no kind the edit box knows is left out of it, with
/// nothing listed for it.
#[test]
fn a_stand_in_of_no_known_kind_is_left_out_of_the_edit_box() {
    let (html, media) = edit_form("<p>a<img src=\"ost-other:1\" alt=\"x\">b</p>", &[], &[]);
    assert_eq!(html, "<p>ab</p>");
    assert!(media.is_empty(), "{media:?}");
}

/// A Loop link without an address leaves nothing in the box; a picture of
/// Teams' media store goes in by its id, not by its address (which needs
/// our token), at most 240 x 180.
#[test]
fn the_edit_box_is_given_ids_never_media_store_addresses() {
    let pics = [
        "a class=\"loop\"".to_string(),
        "img src=\"https://us-api.asm.skype.com/v1/objects/0-w_1/views/imgo\" itemtype=\"http://schema.skype.com/AMSImage\" itemid=\"0-w_1\" width=\"480\" height=\"360\" alt=\"Plan\"".to_string(),
    ];
    let (html, media) = edit_form(
        &format!("<p>a<img src=\"{PIC_SRC}0\">b<img src=\"{PIC_SRC}1\">c</p>"),
        &pics,
        &[],
    );
    assert_eq!(
        html,
        format!("<p>ab<img src=\"{IMAGE_SRC}0-w_1\" width=\"240\" height=\"180\">c</p>")
    );
    assert_eq!(media.len(), 1, "{media:?}");
    assert_eq!(
        (
            media[0].kind.as_str(),
            media[0].id.as_str(),
            media[0].title.as_str()
        ),
        ("image", "0-w_1", "Plan")
    );
}

/// An organization that turns optional connected experiences off has no
/// GIF loaded from Giphy by the edit box either: a stand-in shows, and the
/// GIF's own address stays with it for the save. (The policy is read once
/// a process, so the test runs in one of its own.)
#[cfg(feature = "dev-hooks")]
#[test]
fn a_policy_against_connected_experiences_keeps_the_edit_box_off_giphy() {
    let policy = std::env::temp_dir().join(format!("ost-no-giphy-{}.json", std::process::id()));
    std::fs::write(
        &policy,
        r#"{"schemaVersion": 1, "connectedExperiences": false}"#,
    )
    .unwrap();
    let (_, module) = module_path!().split_once("::").unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--ignored", "--nocapture"])
        .arg(format!("{module}::the_edit_box_under_that_policy_child"))
        .env("OST_POLICY_FILE", &policy)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&policy);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
}

#[cfg(feature = "dev-hooks")]
#[test]
#[ignore = "run by a_policy_against_connected_experiences_keeps_the_edit_box_off_giphy, in a child process"]
fn the_edit_box_under_that_policy_child() {
    let gif = "https://media.giphy.com/media/abc/200.gif";
    let sticker = "https://teams.public.onecdn.static.microsoft/evergreen-assets/stickers/cat.png";
    let pics = [
        format!("img src=\"{gif}\" width=\"200\" height=\"100\" alt=\"Cat (GIF Image)\""),
        format!("img src=\"{sticker}\" itemtype=\"http://schema.skype.com/Sticker\""),
    ];
    let (html, media) = edit_form(
        &format!("<p><img src=\"{PIC_SRC}0\"><img src=\"{PIC_SRC}1\"></p>"),
        &pics,
        &[],
    );
    assert!(!html.contains("giphy"), "{html}");
    assert!(
        html.contains(&format!(
            "<img src=\"{BLOCKED_GIF_SRC}0\" width=\"200\" height=\"100\">"
        )),
        "{html}"
    );
    // A sticker is Teams' own, not a connected experience.
    assert!(html.contains(&format!("<img src=\"{sticker}\"")), "{html}");
    let kept: Vec<(&str, &str, &str)> = media
        .iter()
        .map(|m| (m.kind.as_str(), m.title.as_str(), m.url.as_str()))
        .collect();
    assert_eq!(kept, [("gif", "Cat", gif), ("sticker", "", sticker)]);
}
