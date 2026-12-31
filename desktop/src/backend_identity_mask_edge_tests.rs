// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A hidden name beside an "@" or a slash, and one that a longer hidden name
//! begins with (backend_identity_mask.rs, TASK-1411). Every name, address and
//! message here is made up.

use super::accent_tests::{MESSAGES, meeting, seen, seen_both};

/// A hidden name of one word goes right after an "@" or a slash and right
/// before a slash, the same in plain text and in HTML.
#[test]
fn a_one_word_name_goes_beside_an_at_sign_and_a_slash() {
    let m = meeting(&["Ann", "Zoë", "田中"], &[]);
    for (text, shown) in [
        ("@Ann", "@Attendee"),
        ("@Ann hello", "@Attendee hello"),
        ("thanks @ann, and @Zoe!", "thanks @Attendee, and @Attendee!"),
        ("(@Ann)", "(@Attendee)"),
        ("/Ann", "/Attendee"),
        ("ask /Ann now", "ask /Attendee now"),
        ("Ann/", "Attendee/"),
        ("Ann/Bob", "Attendee/Bob"),
        ("Bob/Ann", "Bob/Attendee"),
        ("Bob/Ann.", "Bob/Attendee."),
        ("Ann/Zoe/Bob", "Attendee/Attendee/Bob"),
        ("@Ann/@Bob", "@Attendee/@Bob"),
        ("Bob/@Ann", "Bob/@Attendee"),
        ("is it /Ann?", "is it /Attendee?"),
        ("@田中さん", "@Attendeeさん"),
        // (An address elsewhere in the text is no reason to leave it.)
        (
            "https://x.example/Ann says Ann/Bob",
            "https://x.example/Ann says Attendee/Bob",
        ),
        ("Ann/Bob (ann@x.example)", "Attendee/Bob (ann@x.example)"),
    ] {
        assert_eq!(seen_both(&m, text), shown, "{text:?}");
    }
    for (html, shown) in [
        ("<p>@<b>Ann</b> hi</p>", "<p>@<b>Attendee</b> hi</p>"),
        ("<p><b>@</b>Ann hi</p>", "<p><b>@</b>Attendee hi</p>"),
        ("<p>@A<b>nn</b>/Bob</p>", "<p>@Attendee<b></b>/Bob</p>"),
        (
            "<p><a href=\"https://x.example/Ann\">Ann/Bob</a></p>",
            "<p><a href=\"https://x.example/Ann\">Attendee/Bob</a></p>",
        ),
        (
            "<p><a href=\"/Ann\">/Ann</a></p>",
            "<p><a href=\"/Ann\">/Attendee</a></p>",
        ),
    ] {
        assert_eq!(seen(&m, html), shown, "{html:?}");
    }
}

/// Mail addresses, links, file names and paths stay as they are written,
/// alone and in a sentence, in plain text and in HTML.
#[test]
fn a_one_word_name_stays_in_an_address() {
    let m = meeting(&["Ann"], &[]);
    for address in [
        "ann@contoso.example",
        "mailto:ann@contoso.example",
        "bob+ann@contoso.example",
        "bob@ann",
        "bob.lee@ann.example",
        "@ann@social.example",
        "https://x.example/Ann",
        "HTTPS://X.example/Ann/notes",
        "https://x.example/~ann/a?b=c",
        "https://x.example/a(b)/Ann",
        "https://x.example/a;b,c/Ann",
        "https://x.example/@Ann",
        "x.example/Ann",
        "www.x.example/ann/",
        "/home/ann",
        "/home/ann/notes.txt",
        "~/ann",
        "./ann",
        "../ann/x",
        "docs/ann.txt",
        "C:\\ann",
        "C:/ann",
        "\\\\server\\ann",
        "ann_contoso_example",
        "ann.lee",
    ] {
        for text in [
            address.to_string(),
            format!("see {address} today"),
            format!("({address})"),
        ] {
            assert_eq!(seen_both(&m, &text), text);
        }
    }
}

/// What the edges find by mistake, on the sample of chat in many languages:
/// each of its words as a hidden name stays in every kind of address, and
/// goes from beside an "@" and a slash.
#[test]
fn a_sample_of_words_stays_in_addresses() {
    let words: std::collections::BTreeSet<&str> = MESSAGES
        .iter()
        .flat_map(|t| t.split(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.chars().count() > 1)
        .collect();
    let mut wrong = Vec::new();
    for w in &words {
        let m = meeting(&[w], &[]);
        let addresses = format!(
            "1: {w}@q1.example 2: qq@{w}.example 3: https://q1.example/{w} 4: https://q1.example/{w}/q2?q3=q4 \
             5: www.q1.example/{w}/ 6: q1.example/{w} 7: /q1/{w} 8: /q1/{w}/q2.txt 9: ~/{w}/q1 \
             10: ../{w}/q1 11: C:\\q1\\{w} 12: q1/{w}.txt"
        );
        for text in [addresses.clone(), format!("<p>{addresses}</p>")] {
            if seen(&m, &text) != text {
                wrong.push(format!("{w}: {}", seen(&m, &text)));
            }
        }
        assert_eq!(
            seen_both(&m, &format!("Qa: @{w}, {w}/Qb Qc/{w}")),
            "Qa: @Attendee, Attendee/Qb Qc/Attendee",
            "{w}"
        );
    }
    println!("EDGES words={} wrong={}", words.len(), wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// With "Nick" and "Nick Moss" both hidden the longer name goes whole
/// wherever it is found: across tags, in mentions word by word, with a
/// no-break space, with more than one space. "Nick" alone goes as before,
/// also where only a tag parts it from other letters.
#[test]
fn a_name_that_begins_another_leaves_the_longer_one_whole() {
    let m = meeting(&["Nick", "Nick Moss"], &[]);
    for text in [
        "Nick Moss",
        "Nick  Moss",
        "Nick\u{a0}Moss",
        "Nick&nbsp;Moss",
        "Nick \u{a0} Moss",
        "@Nick  Moss",
        "Nick\u{a0}Moss/Bob",
    ] {
        let shown = seen_both(&m, &format!("so {text} said, and Nick too"));
        let around = text.replace("&nbsp;", " ");
        let around = around.replace(|c: char| c.is_whitespace(), "");
        let name = around.replace("NickMoss", "Attendee");
        assert_eq!(
            shown,
            format!("so {name} said, and Attendee too"),
            "{text:?}"
        );
    }
    for (html, shown) in [
        ("<p><b>Nick</b> Moss</p>", "<p><b>Attendee</b></p>"),
        (
            "<p><b>Nick</b> <i>Moss</i> hi</p>",
            "<p><b>Attendee</b><i></i> hi</p>",
        ),
        ("<p>N<b>ick</b> Moss</p>", "<p>Attendee<b></b></p>"),
        ("<p>Nick<br>Moss</p>", "<p>Attendee<br></p>"),
        (
            "<p><span class=\"mention\">Nick</span> <span class=\"mention\">Moss</span> hi</p>",
            "<p><span class=\"mention\">Attendee</span><span class=\"mention\"></span> hi</p>",
        ),
        (
            "<p><span class=\"mention\">Nick</span> hi</p>",
            "<p><span class=\"mention\">Attendee</span> hi</p>",
        ),
        ("<p><b>Nick</b> hi</p>", "<p><b>Attendee</b> hi</p>"),
        ("<p><b>Nick</b>s hat</p>", "<p><b>Attendee</b>s hat</p>"),
        ("<p>x<b>Nick</b></p>", "<p>x<b>Attendee</b></p>"),
        ("<p>x<b>Nick</b> Moss</p>", "<p>x<b>Attendee</b></p>"),
        ("<p>x <Nick  Moss> hi</p>", "<p>x <Attendee> hi</p>"),
    ] {
        assert_eq!(seen(&m, html), shown, "{html:?}");
    }
    // The end of a longer name, and one of three.
    let m = meeting(&["Moss", "Nick Moss", "Nick Moss Lee"], &[]);
    for html in [
        "<p>Nick <b>Moss</b></p>",
        "<p>Nick <b>Moss</b> Lee</p>",
        "<p><b>Moss</b></p>",
    ] {
        let shown = seen(&m, html);
        assert!(
            !shown.contains("Nick") && !shown.contains("Moss"),
            "{shown}"
        );
        assert!(
            !shown.contains("Lee") && shown.contains("Attendee"),
            "{shown}"
        );
        assert_eq!(shown.matches("Attendee").count(), 1, "{shown}");
    }
}

/// The longer name goes whole also where only the full pass finds it, as an
/// "ß" is written "ss", and the shorter one, which the plain pass finds
/// without its accent, is one of its words (Codex).
#[test]
fn a_name_in_a_longer_one_spelled_otherwise_leaves_it_whole() {
    for (short, long) in [
        ("Fíona", "Fiona Groß"),
        ("Fiona", "Fíona Gross"),
        ("Groß", "Fiona Gross"),
        ("Gross", "Fíona Groß"),
    ] {
        let m = meeting(&[short, long], &[]);
        for text in ["Fiona Gross", "Fiona Groß", "Fíona Gross", "FÍONA GROSS"] {
            assert_eq!(
                seen_both(&m, &format!("Hi {text}!")),
                "Hi Attendee!",
                "{short} and {long}: {text:?}"
            );
        }
        assert_eq!(
            seen(&m, "<p>Hi <b>Fiona</b> Gross and Fiona Groß!</p>"),
            "<p>Hi <b>Attendee</b> and Attendee!</p>"
        );
    }
    let m = meeting(&["Fíona", "Fiona Groß"], &[]);
    assert_eq!(
        seen_both(&m, "Hi Fiona, not Gross"),
        "Hi Attendee, not Gross"
    );
}

/// The same in any letters that look alike or have accents: with a shorter
/// name hidden too, a longer one goes whole wherever it goes alone (Codex: a
/// Greek capital "Ν" is an "N" as it is written and a "v" in lower case).
#[test]
fn a_name_in_a_longer_one_in_other_letters_leaves_it_whole() {
    let firsts = [
        "Nick",
        "NICK",
        "N\u{ed}ck",
        "\u{39d}ick",
        "N\u{456}ck",
        "Ni\u{441}k",
        "N\u{131}ck",
    ];
    let mut whole = 0;
    for (long, text) in firsts.iter().flat_map(|l| firsts.map(|t| (*l, t))) {
        let long = format!("{long} Moss");
        let text = format!("Hi {text} Moss!");
        if seen_both(&meeting(&[&long], &[]), &text) != "Hi Attendee!" {
            continue;
        }
        whole += 1;
        for short in firsts {
            assert_eq!(
                seen_both(&meeting(&[short, &long], &[]), &text),
                "Hi Attendee!",
                "{short:?} and {long:?}: {text:?}"
            );
        }
    }
    assert!(whole > firsts.len(), "{whole}");
    let m = meeting(&["N\u{ed}ck", "\u{39d}ick Moss"], &[]);
    assert_eq!(seen_both(&m, "Hi Nick Moss!"), "Hi Attendee!");
    assert_eq!(seen_both(&m, "Hi Nick!"), "Hi Attendee!");
}

/// A name goes, or stays, the same whether or not a longer one that begins
/// with it is hidden too. One split by tags has the edges the text shows: it
/// stays in a link, a mail address and a longer word (Codex).
#[test]
fn a_name_split_by_tags_has_the_edges_the_text_shows() {
    for hidden in [&["Ann"][..], &["Ann", "Ann Lee"][..]] {
        let m = meeting(hidden, &[]);
        for html in [
            "<p>https://x.example/<b>A</b>nn<i>/notes</i></p>",
            "<p>x.example/<b>A</b>nn</p>",
            "<p>/home/<b>A</b>nn<i>/notes</i></p>",
            "<p><b>A</b>nn<i>@contoso.example</i></p>",
            "<p><b>A</b>nn<i>a</i></p>",
        ] {
            assert_eq!(seen(&m, html), html, "{hidden:?}");
        }
        for (html, shown) in [
            ("<p>Bob/<b>A</b>nn</p>", "<p>Bob/<b>Attendee</b></p>"),
            (
                "<p>@<b>A</b>nn<i>/Bob</i></p>",
                "<p>@<b>Attendee</b><i>/Bob</i></p>",
            ),
            ("<p>Ann.<i>x</i></p>", "<p>Attendee.<i>x</i></p>"),
            // (Nothing before or after it, the tags right at its ends.)
            ("<b>A</b>nn", "<b>Attendee</b>"),
            ("A<b>nn</b>", "Attendee<b></b>"),
            ("<b>Ann</b>", "<b>Attendee</b>"),
            ("<p><b>A</b><i>nn</i></p>", "<p><b>Attendee</b><i></i></p>"),
            ("<p>x\u{200b}Ann</p>", "<p>x\u{200b}Attendee</p>"),
        ] {
            assert_eq!(seen(&m, html), shown, "{hidden:?}");
        }
    }
    let m = meeting(&["Ann Lee"], &[]);
    let link = "<p>https://x.example/<b>Ann</b> Lee</p>";
    assert_eq!(seen(&m, link), link);
    assert_eq!(seen(&m, "<b>Ann</b> <i>Lee</i>"), "<b>Attendee</b><i></i>");
}

/// A hidden "Nick" inside the shown name "Nick Moss" stays, also when that
/// is written with a tag in it; "Nick" alone goes.
#[test]
fn a_shown_name_that_begins_with_a_hidden_one_stays() {
    let m = meeting(&["Nick"], &["Nick Moss"]);
    for html in [
        "<p>Nick Moss hi</p>",
        "<p><b>Nick</b> Moss hi</p>",
        "<p>Nick&nbsp;Moss hi</p>",
        "<p><span class=\"mention\">Nick</span> <span class=\"mention\">Moss</span> hi</p>",
    ] {
        assert_eq!(seen(&m, html), html);
    }
    assert_eq!(
        seen(&m, "<p><b>Nick</b> and Nick Moss</p>"),
        "<p><b>Attendee</b> and Nick Moss</p>"
    );
    assert_eq!(seen(&m, "Nick and Nick Moss"), "Attendee and Nick Moss");
    // The shown name is longer than one hidden name and shorter than another.
    let m = meeting(&["Nick", "Nick Moss Lee"], &["Nick Moss"]);
    for (text, shown) in [
        (
            "Nick Moss Lee, Nick Moss, Nick",
            "Attendee, Nick Moss, Attendee",
        ),
        (
            "<p>Nick <b>Moss</b> Lee, Nick <b>Moss</b>, <i>Nick</i></p>",
            "<p>Attendee<b></b>, Nick <b>Moss</b>, <i>Attendee</i></p>",
        ),
        (
            "Nick&nbsp;Moss Lee, Nick&nbsp;Moss, Nick",
            "Attendee, Nick&nbsp;Moss, Attendee",
        ),
    ] {
        assert_eq!(seen(&m, text), shown, "{text:?}");
    }
}

/// Thousands of names in one text with no white space, half of them beside
/// slashes: what stands around each is read once, not for each.
#[test]
fn a_long_run_of_names_and_slashes_is_read_once() {
    let m = meeting(&["Ann"], &[]);
    let started = std::time::Instant::now();
    let shown = seen(&m, &"Ann/x,".repeat(20_000));
    assert_eq!(shown, "Attendee/x,".repeat(20_000));
    let html = |name: &str| format!("<p>{}</p>", format!("{name}/x,").repeat(20_000));
    assert_eq!(seen(&m, &html("Ann")), html("Attendee"));
    let link = format!("https://x.example/{}", "Ann/".repeat(20_000));
    assert_eq!(seen(&m, &link), link);
    assert_eq!(
        seen(&m, &format!("see {link} now")),
        format!("see {link} now")
    );
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
}
