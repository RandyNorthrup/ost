// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::super::messages::{Quote, message_view, quote_html, split_quote};
use super::{MAX_PROPS, html};

/// A quoted draft as Teams desktop 26334 keeps it (2026-12-24).
const TEAMS: &str = "<card class=\"skipProofing\" itemscope=\"QuotedReplyCard\" itemid=\"2ce8fa8a971a4f98ba3602afed7696a0\" data-itemprops=\"{&quot;from&quot;:&quot;8:orgid:aaaa&quot;,&quot;messageId&quot;:&quot;1797953783192&quot;,&quot;preview&quot;:&quot;the question&quot;,&quot;timestamp&quot;:1797953783192,&quot;userName&quot;:&quot;OST Test 1&quot;,&quot;quotedMessageReplyChainId&quot;:&quot;&quot;,&quot;emojis&quot;:[]}\"> </card><p>my answer</p>";

fn quote(preview: &str) -> Quote {
    Quote {
        message_id: "1797953783192".into(),
        sender_mri: "8:orgid:aaaa".into(),
        sender_name: "OST Test 1".into(),
        preview: preview.into(),
    }
}

/// A card holding `props` (JSON as it is) as Teams writes the attribute.
fn card(props: &str) -> String {
    format!(
        "<card itemscope=\"QuotedReplyCard\" data-itemprops=\"{}\"> </card>",
        props.replace('&', "&amp;").replace('"', "&quot;")
    )
}

#[test]
fn teams_card_reads_as_the_quote_and_the_text_after_it() {
    assert_eq!(
        split_quote(TEAMS),
        (Some(quote("the question")), "<p>my answer</p>".into())
    );
    // Through a message's view, as apply_roamed reads a roamed draft: the
    // card is in neither the text nor the form that goes in the box.
    let v = message_view(
        &serde_json::json!({
            "id": "1", "messagetype": "RichText/Html", "content": TEAMS,
            "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "OST Test 2",
            "originalarrivaltime": "2026-12-24T03:50:00.000Z", "version": "1",
        }),
        "8:orgid:bbbb",
        "OST Test 2",
    )
    .unwrap();
    assert_eq!(v.quote, Some(quote("the question")));
    assert_eq!(v.text, "my answer");
    assert!(
        v.edit_html.contains("my answer") && !v.edit_html.contains("card"),
        "{}",
        v.edit_html
    );
}

/// The card OST writes has Teams' own attributes, in Teams' order, and the
/// same fields of the same kinds in its JSON.
#[test]
fn the_card_is_written_as_teams_writes_it() {
    let ours = html(&quote("the question"));
    let parts = |card: &str| {
        let tag = &card[..card.find("> </card>").unwrap()];
        let names: Vec<String> = tag
            .split("=\"")
            .filter_map(|p| p.rsplit([' ', '"']).next())
            .map(str::to_string)
            .take(4)
            .collect();
        let id = super::super::tag_attr(card, "itemid").unwrap().to_string();
        let props: serde_json::Value = serde_json::from_str(&super::attr_text(
            super::super::tag_attr(card, "data-itemprops").unwrap(),
        ))
        .unwrap();
        (names, id, props)
    };
    let (names, id, props) = parts(&ours);
    let (teams_names, teams_id, teams_props) = parts(TEAMS);
    assert_eq!(names, ["class", "itemscope", "itemid", "data-itemprops"]);
    assert_eq!(names, teams_names);
    assert_eq!(props, teams_props);
    assert_eq!(id.len(), teams_id.len());
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()), "{id}");
    assert!(ours.starts_with("<card class=\"skipProofing\" itemscope=\"QuotedReplyCard\" "));
    // The same quote is the same card, so an unchanged draft is the same HTML.
    assert_eq!(ours, html(&quote("the question")));
    assert_ne!(
        id,
        parts(&html(&Quote {
            message_id: "1797953783193".into(),
            ..quote("the question")
        }))
        .1
    );
}

#[test]
fn whatever_a_preview_holds_comes_back() {
    for preview in [
        "a \"quick\" one",
        "R&D &amp; &quot;more&quot; &lt;b&gt;",
        "a < b > c <b>not bold</b> </card> \"> </card>",
        "\u{1F642}\u{200D}\u{2764}\u{FE0F} \u{5E9}\u{5DC}\u{5D5}\u{5DD}",
        "back\\slash\nand\tlines",
        "",
    ] {
        let q = Quote {
            sender_name: "Bee \"B\" <b> & Co".into(),
            ..quote(preview)
        };
        let written = html(&q);
        let value = super::super::tag_attr(&written, "data-itemprops").unwrap();
        assert!(!value.contains(['<', '>', '"']), "{value}");
        assert_eq!(
            split_quote(&format!("{written}<p>x</p>")),
            (Some(q), "<p>x</p>".into()),
            "{preview:?}"
        );
    }
    // A browser needn't write a `>` or `<` in an attribute's value escaped.
    let plain = card(
        r#"{"messageId":"1797953783192","from":"8:orgid:aaaa","userName":"OST Test 1","preview":"a > b <p>"}"#,
    );
    assert!(plain.contains("a > b <p>"));
    assert_eq!(
        split_quote(&format!("{plain}<p>x</p>")),
        (Some(quote("a > b <p>")), "<p>x</p>".into())
    );
    // Numbers for ids, in single quotes, in capitals, the text before it.
    let other = "<p>before</p><CARD ITEMSCOPE='QuotedReplyCard' DATA-ITEMPROPS='{\"messageId\":1797953783192,\"from\":\"8:orgid:aaaa\",\"userName\":\"OST Test 1\",\"preview\":\"hi\"}'></CARD>\n<p>x</p>";
    assert_eq!(
        split_quote(other),
        (Some(quote("hi")), "<p>before</p><p>x</p>".into())
    );
}

/// No quote, and nothing of the draft lost: a card of another kind, one
/// that names no message or isn't readable, or is past any size of Teams'.
#[test]
fn a_card_that_quotes_nothing_is_left_as_it_is() {
    let big = format!(
        r#"{{"messageId":"1797953783192","preview":"{}"}}"#,
        "x".repeat(MAX_PROPS)
    );
    for html in [
        "<card itemscope=\"OtherCard\" data-itemprops=\"{&quot;messageId&quot;:&quot;1797953783192&quot;}\"> </card><p>x</p>".to_string(),
        "<cardinal itemscope=\"QuotedReplyCard\" data-itemprops=\"{&quot;messageId&quot;:&quot;1797953783192&quot;}\"> </cardinal><p>x</p>".to_string(),
        "<card itemscope=\"QuotedReplyCard\"> </card><p>x</p>".to_string(),
        card("{}") + "<p>x</p>",
        card(r#"{"messageId":""}"#) + "<p>x</p>",
        card(r#"{"messageId":"\"><script>"}"#) + "<p>x</p>",
        card(r#"{"messageId":["1797953783192"]}"#) + "<p>x</p>",
        card("[1797953783192]") + "<p>x</p>",
        card("{\"messageId\":\"1797953783192\"") + "<p>x</p>",
        card(&big) + "<p>x</p>",
        // Only written about, or inside another tag's value.
        "<p>&lt;card itemscope=\"QuotedReplyCard\"&gt;</p>".to_string(),
        format!("<img alt='{}'><p>x</p>", TEAMS.replace('\'', "")),
        "<!-- <card itemscope=\"QuotedReplyCard\" data-itemprops='{\"messageId\":1}'> --><p>x</p>".to_string(),
        "<card itemscope=\"QuotedReplyCard\" data-itemprops=\"{".to_string(),
        "a < b & c".to_string(),
        String::new(),
    ] {
        assert_eq!(split_quote(&html), (None, html.clone()), "{html:.120}");
    }
    // A quote card after another card is still the draft's.
    let after = format!("<card itemscope=\"OtherCard\"> </card>{TEAMS}");
    assert_eq!(
        split_quote(&after),
        (
            Some(quote("the question")),
            "<card itemscope=\"OtherCard\"> </card><p>my answer</p>".into()
        )
    );
}

/// A card left open, or with something in it: what it quotes is read, and
/// what follows or is in it stays in the text.
#[test]
fn odd_nesting_loses_no_text() {
    let open = &TEAMS[..TEAMS.find(" </card>").unwrap()];
    for (rest, left) in [
        ("<p>my answer</p>", "<p>my answer</p>"),
        ("<p>in it</p></card><p>x</p>", "<p>in it</p></card><p>x</p>"),
        ("words</card>", "words</card>"),
        ("", ""),
        ("  \n</CARD>\n<p>x</p>", "<p>x</p>"),
        ("\u{1F642}\u{1F642}", "\u{1F642}\u{1F642}"),
    ] {
        assert_eq!(
            split_quote(&format!("{open}{rest}")),
            (Some(quote("the question")), left.into()),
            "{rest}"
        );
    }
    // Two of them: the first is the quote.
    let second = html(&Quote {
        message_id: "1797953783100".into(),
        ..quote("another")
    });
    let (q, rest) = split_quote(&format!("{open}{second}<p>x</p>"));
    assert_eq!(q, Some(quote("the question")));
    assert_eq!(rest, format!("{second}<p>x</p>"));
}

/// A long HTML of tags that never end is read once, not once a tag.
#[test]
fn a_flood_of_open_tags_is_left() {
    for flood in [
        "<card ".repeat(200_000),
        "<card itemscope=\"".repeat(100_000),
        "<".repeat(400_000),
    ] {
        assert_eq!(split_quote(&flood).0, None);
    }
}

/// The sent form is read as before.
#[test]
fn a_sent_quote_is_still_its_blockquote() {
    let q = quote("the question");
    assert_eq!(
        split_quote(&format!("{}<p>x</p>", quote_html(&q))),
        (Some(q), "<p>x</p>".into())
    );
}
