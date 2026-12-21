// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The messages pane: paging and selection state, and the cards it draws.

use super::*;
use crate::tui::app::ui_tests::{message, rows};
use crate::tui::rich::{Fmt, Kind, RichLine};

fn plain(sender: &str, content: &str) -> Message {
    Message {
        sender: sender.into(),
        timestamp: "2026-11-20T10:00:00".into(),
        content: content.into(),
        subject: String::new(),
        rich: Vec::new(),
        reactions: Vec::new(),
        reply_count: 0,
        replies: Vec::new(),
        attachments: Vec::new(),
    }
}

fn state_with(messages: Vec<Message>) -> MessagesState {
    let n = messages.len();
    MessagesState {
        channel_header: "Team > #general".into(),
        messages,
        expanded_threads: vec![false; n],
        ..Default::default()
    }
}

fn draw(state: &MessagesState, width: u16, height: u16, focused: bool) -> (Buffer, Vec<String>) {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    render(area, &mut buf, state, focused, "Me");
    let text = rows(&buf);
    (buf, text)
}

fn texts(lines: &[Line<'_>]) -> Vec<String> {
    lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect()
}

fn today() -> NaiveDate {
    jiff::civil::date(2026, 11, 20)
}

fn card(
    msg: &Message,
    width: usize,
    selected: bool,
    reply: bool,
    idx: usize,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    render_message_card(
        &mut lines,
        msg,
        &CardLayout {
            width,
            is_selected: selected,
            is_reply: reply,
            indent: if reply { 4 } else { 0 },
            msg_idx: idx,
            today: today(),
            user_name: "Me",
        },
    );
    lines
}

/// The background of the card's first line (after any margin).
fn card_bg(lines: &[Line<'_>]) -> Option<Color> {
    lines[0].spans.iter().find_map(|s| s.style.bg)
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[test]
fn a_new_pane_asks_you_to_choose_a_chat() {
    let st = MessagesState::default();
    assert_eq!(st.channel_header, "Select a channel or chat");
    assert_eq!(st.limit, PAGE);
    assert!(!st.loading && !st.all_loaded);
    let (_, text) = draw(&st, 60, 8, false);
    assert!(text[1].contains(" Select a channel or chat "));
    assert!(text[2].contains("Select a channel or chat to view messages"));
}

#[test]
fn an_empty_chat_and_a_loading_one() {
    let mut st = state_with(vec![]);
    let (_, text) = draw(&st, 60, 8, true);
    assert!(text[2].contains(" No messages yet"), "{text:#?}");
    st.loading = true;
    let (_, text) = draw(&st, 60, 8, true);
    assert!(text[2].contains(" Loading messages..."));
    // Older messages load with the list still shown.
    st.messages = vec![plain("Ann", "still here")];
    st.expanded_threads = vec![false];
    let (_, text) = draw(&st, 60, 8, true);
    assert!(text.iter().any(|r| r.contains("still here")));
    assert!(!text.iter().any(|r| r.contains("Loading")));
}

#[test]
fn tiny_panes_draw_only_what_fits() {
    let st = state_with(vec![plain("Ann", "hello")]);
    // Border only.
    let (_, text) = draw(&st, 2, 2, true);
    assert_eq!(text, ["╔╗", "╚╝"]);
    // Room for the header only.
    let (_, text) = draw(&st, 40, 3, true);
    assert!(text[1].contains("Team > #general"));
    assert!(!text.concat().contains("hello"));
    // Too narrow for a card: the blank separators only.
    let (_, text) = draw(&st, 12, 8, true);
    assert!(!text.concat().contains("Ann"), "{text:#?}");
}

#[test]
fn the_border_shows_focus() {
    let st = state_with(vec![]);
    let (buf, _) = draw(&st, 30, 5, true);
    assert_eq!(buf[(0, 0)].symbol(), "╔");
    assert_eq!(buf[(0, 0)].fg, Color::Yellow);
    let (buf, _) = draw(&st, 30, 5, false);
    assert_eq!(buf[(0, 0)].symbol(), "┌");
    assert_eq!(buf[(0, 0)].fg, Color::DarkGray);
}

#[test]
fn selection_moves_within_the_list() {
    let mut st = state_with(vec![plain("A", "1"), plain("B", "2")]);
    st.select_previous();
    assert_eq!(st.selected, 0);
    st.select_next();
    st.select_next();
    assert_eq!(st.selected, 1);
    st.select_previous();
    assert_eq!(st.selected, 0);
    let mut empty = state_with(vec![]);
    empty.select_next();
    assert_eq!(empty.selected, 0);
}

#[test]
fn threads_fold_only_when_they_have_replies() {
    let mut st = state_with(vec![plain("A", "1"), plain("B", "2")]);
    st.toggle_thread();
    assert!(!st.expanded_threads[0], "no replies: nothing to fold");
    st.messages[1].replies = vec![plain("C", "r")];
    st.selected = 1;
    st.toggle_thread();
    assert!(st.expanded_threads[1]);
    st.toggle_thread();
    assert!(!st.expanded_threads[1]);
    // A selection past the list does nothing.
    st.selected = 9;
    st.toggle_thread();
}

#[test]
fn a_new_conversation_starts_paging_again() {
    let mut st = state_with(vec![]);
    st.limit = 250;
    st.loading_older = true;
    st.all_loaded = true;
    st.loaded_before = 70;
    st.live_reload = true;
    st.reload_pending = true;
    st.reset_paging();
    assert_eq!(st.limit, PAGE);
    assert!(!st.loading_older && !st.all_loaded && !st.live_reload && !st.reload_pending);
    assert_eq!(st.loaded_before, 0);
    // Nothing loaded: there is nothing older to ask for.
    assert_eq!(st.wants_older(), None);
    st.messages = vec![plain("A", "1")];
    st.loading = true;
    assert_eq!(st.wants_older(), None, "a load is under way");
}

#[test]
fn a_pushed_update_follows_the_newest_or_stays_on_your_message() {
    let msgs = |n: usize| -> Vec<api::MessageInfo> {
        (0..n).map(|i| message("A", &format!("m{i}"))).collect()
    };
    let mut st = MessagesState::default();
    st.update_messages("h", msgs(5));
    assert_eq!(st.selected, 4);
    assert!(st.all_loaded, "fewer than a page");
    assert_eq!(st.expanded_threads, vec![true; 5]);
    // On the newest: follow the new ones.
    st.live_reload = true;
    st.update_messages("h", msgs(7));
    assert_eq!(st.selected, 6);
    assert!(!st.live_reload);
    // Reading an older one: stay on it.
    st.selected = 2;
    st.live_reload = true;
    let mut more = vec![message("B", "new above")];
    more.extend(msgs(7));
    st.update_messages("h", more);
    assert_eq!(st.messages[st.selected].content, "m2");
    // It was deleted: keep the place, within the list.
    st.selected = 3;
    st.live_reload = true;
    st.update_messages(
        "h",
        vec![
            message("Z", "z0"),
            message("Z", "z1"),
            message("Z", "z2"),
            message("Z", "z3"),
            message("Z", "z4"),
            message("Z", "z5"),
        ],
    );
    assert_eq!(st.selected, 3);
    st.selected = 4;
    st.live_reload = true;
    st.update_messages("h", vec![message("Q", "only"), message("Q", "two")]);
    assert_eq!(st.selected, 1);
    assert!(!st.loading);
    assert_eq!(st.scroll_offset, 0);
}

// ---------------------------------------------------------------------------
// Cards
// ---------------------------------------------------------------------------

#[test]
fn cards_show_sender_time_and_selection() {
    let msg = plain("Ann", "hello there");
    let lines = texts(&card(&msg, 50, true, false, 0));
    assert!(lines[0].starts_with("> Ann"), "{lines:?}");
    assert!(lines[0].trim_end().ends_with("10:00"), "{lines:?}");
    assert_eq!(lines[1].trim_end(), "    hello there");
    assert!(lines.iter().all(|l| l.chars().count() == 50), "{lines:?}");
    let lines = texts(&card(&msg, 50, false, false, 0));
    assert!(lines[0].starts_with("  Ann"));
}

#[test]
fn backgrounds_tell_cards_apart() {
    let other = plain("Ann", "x");
    let own = plain("Me", "x");
    assert_eq!(
        card_bg(&card(&other, 50, false, false, 0)),
        Some(Color::Rgb(35, 35, 45))
    );
    assert_eq!(
        card_bg(&card(&other, 50, false, false, 1)),
        Some(Color::Rgb(42, 42, 52))
    );
    assert_eq!(
        card_bg(&card(&other, 50, true, false, 0)),
        Some(Color::Rgb(55, 55, 70))
    );
    assert_eq!(
        card_bg(&card(&own, 60, true, false, 0)),
        Some(Color::Rgb(45, 55, 70))
    );
    assert_eq!(
        card_bg(&card(&own, 60, false, false, 0)),
        Some(Color::Rgb(30, 38, 50))
    );
    assert_eq!(
        card_bg(&card(&other, 50, false, true, 0)),
        Some(Color::Rgb(30, 30, 38))
    );
}

#[test]
fn your_own_messages_sit_on_the_right() {
    let own = plain("Me", "mine");
    let lines = card(&own, 80, false, false, 0);
    let t = texts(&lines);
    // 75% wide, after a 20-column margin.
    assert!(
        t[0].starts_with(&format!("{}  Me", " ".repeat(20))),
        "{t:?}"
    );
    assert_eq!(t[0].chars().count(), 80);
    assert_eq!(lines[0].spans[0].style.bg, None, "the margin is unpainted");
    // Narrow panes keep at least 40 columns.
    let t = texts(&card(&own, 44, false, false, 0));
    assert!(t[0].starts_with("      Me"), "{t:?}");
    assert_eq!(t[0].chars().count(), 44);
    // A reply of yours is not moved.
    let t = texts(&card(&own, 80, false, true, 0));
    assert!(t[0].starts_with("     -> "), "{t:?}");
}

#[test]
fn narrow_cards_are_left_out() {
    assert!(card(&plain("Ann", "x"), 11, false, false, 0).is_empty());
    assert!(card(&plain("Ann", "x"), 17, false, true, 0).is_empty());
    assert!(!card(&plain("Ann", "x"), 12, false, false, 0).is_empty());
}

#[test]
fn files_reactions_and_reply_counts() {
    let mut msg = plain("Ann", "see attached");
    msg.attachments = vec![Attachment {
        name: "report.pdf".into(),
    }];
    msg.reactions = vec![
        Reaction {
            label: "+1".into(),
            count: 3,
        },
        Reaction {
            label: "<3".into(),
            count: 1,
        },
    ];
    msg.reply_count = 2;
    let lines = card(&msg, 60, false, false, 0);
    let t = texts(&lines);
    assert!(t.iter().any(|l| l.contains("[file] report.pdf")), "{t:?}");
    let r = t.iter().find(|l| l.contains("+1 3")).unwrap();
    assert!(r.contains("+1 3   <3 1   >> 2 replies"), "{r}");
    // Reactions alone end without a separator.
    msg.reply_count = 0;
    let t = texts(&card(&msg, 60, false, false, 0));
    let r = t.iter().find(|l| l.contains("+1 3")).unwrap();
    assert!(r.trim_end().ends_with("<3 1"), "{r}");
    // A reply count alone.
    msg.reactions.clear();
    msg.reply_count = 4;
    let t = texts(&card(&msg, 60, false, false, 0));
    assert!(t.iter().any(|l| l.trim() == ">> 4 replies"), "{t:?}");
}

#[test]
fn threads_show_their_replies_or_a_fold_line() {
    let mut root = plain("Ann", "root post");
    root.reply_count = 3;
    root.replies = vec![plain("Bob", "first reply"), plain("Cy", "second reply")];
    let mut st = state_with(vec![root.clone()]);
    st.expanded_threads = vec![true];
    let (lines, ranges) = build_message_lines(&st, 60, "Me");
    let t = texts(&lines);
    let reply = t.iter().find(|l| l.contains("Bob")).unwrap();
    assert!(reply.starts_with("     -> "), "{reply}");
    assert!(t.iter().any(|l| l.contains("second reply")));
    assert_eq!(ranges, [(0, lines.len())]);
    assert_eq!(t.last().unwrap(), "", "a blank line after each message");

    // Folded: one line says how many there are.
    st.expanded_threads = vec![false];
    let (lines, _) = build_message_lines(&st, 60, "Me");
    let t = texts(&lines);
    assert!(!t.iter().any(|l| l.contains("first reply")));
    let fold = t.iter().find(|l| l.contains("(Enter to expand)")).unwrap();
    assert_eq!(fold, "     >> 3 replies (Enter to expand)");

    // No fold state for it (e.g. before a load): folded.
    st.expanded_threads.clear();
    let (lines, _) = build_message_lines(&st, 60, "Me");
    assert!(
        texts(&lines)
            .iter()
            .any(|l| l.contains("(Enter to expand)"))
    );
}

#[test]
fn rich_lines_get_their_marks() {
    let f = Fmt::default();
    let mut msg = plain("Ann", "ignored when rich");
    msg.rich = vec![
        RichLine {
            kind: Kind::Heading(2),
            spans: vec![("Second level".into(), f)],
        },
        RichLine {
            kind: Kind::Item("1. ".into()),
            spans: vec![(
                "an item long enough to wrap onto a second row here".into(),
                f,
            )],
        },
        RichLine {
            kind: Kind::Code,
            spans: vec![("let x = 1;".into(), Fmt { code: true, ..f })],
        },
        RichLine {
            kind: Kind::Text,
            spans: vec![("[Image]".into(), Fmt { media: true, ..f })],
        },
    ];
    let lines = card(&msg, 40, false, false, 0);
    let t = texts(&lines);
    assert!(!t.iter().any(|l| l.contains("ignored")));
    let h = lines
        .iter()
        .flat_map(|l| &l.spans)
        .find(|s| s.content.contains("Second level"))
        .unwrap();
    assert!(h.style.add_modifier.contains(Modifier::BOLD));
    assert!(!h.style.add_modifier.contains(Modifier::UNDERLINED));
    let item = t.iter().position(|l| l.contains("1. an item")).unwrap();
    assert!(
        t[item + 1].starts_with("       "),
        "continuation under the text: {:?}",
        t[item + 1]
    );
    assert!(!t[item + 1].contains("1."));
    let code = t.iter().find(|l| l.contains("let x = 1;")).unwrap();
    assert!(code.contains("▏ let x = 1;"), "{code}");
    let code_span = lines
        .iter()
        .flat_map(|l| &l.spans)
        .find(|s| s.content.contains("let x"))
        .unwrap();
    assert_eq!(code_span.style.fg, Some(Color::LightYellow));
    let img = lines
        .iter()
        .flat_map(|l| &l.spans)
        .find(|s| s.content.contains("[Image]"))
        .unwrap();
    assert_eq!(img.style.fg, Some(Color::Magenta));
    assert!(img.style.add_modifier.contains(Modifier::ITALIC));
}

#[test]
fn span_styles_add_up() {
    let base = Style::default().fg(Color::White);
    let all = Fmt {
        bold: true,
        italic: true,
        underline: true,
        strike: true,
        code: false,
        media: false,
    };
    let st = span_style(base, all);
    assert!(st.add_modifier.contains(
        Modifier::BOLD | Modifier::ITALIC | Modifier::UNDERLINED | Modifier::CROSSED_OUT
    ));
    assert_eq!(st.fg, Some(Color::White));
    assert_eq!(span_style(base, Fmt::default()), base);
}

// ---------------------------------------------------------------------------
// Wrapping, colours, scrolling
// ---------------------------------------------------------------------------

#[test]
fn text_wraps_at_words() {
    assert!(wrap_text("anything", 0).is_empty());
    assert_eq!(wrap_text("short\nlines", 10), ["short", "lines"]);
    assert_eq!(
        wrap_text("the quick brown fox jumps", 10),
        ["the quick", "brown fox", "jumps"]
    );
    // A word longer than the line stays whole.
    assert_eq!(
        wrap_text("a supercalifragilistic b", 8),
        ["a", "supercalifragilistic", "b"]
    );
    assert!(wrap_text("", 5).is_empty());
}

#[test]
fn code_wraps_anywhere_and_long_words_are_cut() {
    let f = Fmt::default();
    let rows = wrap_spans(&[("abc d".into(), f)], 2, true);
    let t: Vec<String> = rows
        .iter()
        .map(|r| r.iter().map(|(t, _)| t.as_str()).collect())
        .collect();
    assert_eq!(t, ["ab", "c ", "d"]);
    let rows = wrap_spans(&[("abcdefgh ij".into(), f)], 4, false);
    let t: Vec<String> = rows
        .iter()
        .map(|r| r.iter().map(|(t, _)| t.as_str()).collect())
        .collect();
    assert_eq!(t, ["abcd", "efgh", "ij"]);
    // A zero width still makes progress.
    assert_eq!(wrap_spans(&[("ab".into(), f)], 0, false).len(), 2);
}

#[test]
fn names_get_steady_colours_around_the_wheel() {
    assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), Color::Rgb(255, 0, 0));
    assert_eq!(hsv_to_rgb(60.0, 1.0, 1.0), Color::Rgb(255, 255, 0));
    assert_eq!(hsv_to_rgb(120.0, 1.0, 1.0), Color::Rgb(0, 255, 0));
    assert_eq!(hsv_to_rgb(180.0, 1.0, 1.0), Color::Rgb(0, 255, 255));
    assert_eq!(hsv_to_rgb(240.0, 1.0, 1.0), Color::Rgb(0, 0, 255));
    assert_eq!(hsv_to_rgb(300.0, 1.0, 1.0), Color::Rgb(255, 0, 255));
    assert_eq!(username_to_color("Ann"), username_to_color("Ann"));
    assert_ne!(username_to_color("Ann"), username_to_color("Bob"));
    // The empty name hashes to hue 0.
    assert_eq!(username_to_color(""), hsv_to_rgb(0.0, 0.7, 0.9));
}

#[test]
fn auto_scroll_keeps_the_selection_in_view() {
    let ranges = [(0, 4), (4, 8), (8, 20), (20, 24)];
    assert_eq!(compute_auto_scroll(5, 0, &[], 10, 0), 0, "nothing to show");
    assert_eq!(compute_auto_scroll(5, 0, &ranges[..1], 10, 4), 0, "it fits");
    assert_eq!(
        compute_auto_scroll(7, 9, &ranges, 10, 24),
        7,
        "no such message"
    );
    assert_eq!(
        compute_auto_scroll(0, 2, &ranges, 10, 24),
        8,
        "taller than the view"
    );
    assert_eq!(
        compute_auto_scroll(10, 1, &ranges, 10, 24),
        4,
        "above: scroll up"
    );
    assert_eq!(
        compute_auto_scroll(0, 3, &ranges, 10, 24),
        14,
        "below: scroll down"
    );
    assert_eq!(
        compute_auto_scroll(30, 3, &ranges, 10, 24),
        14,
        "never past the end"
    );
    assert_eq!(
        compute_auto_scroll(2, 1, &ranges, 10, 24),
        2,
        "already visible"
    );
}

#[test]
fn every_month_and_weekday_has_its_name() {
    let names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    for (m, name) in names.iter().enumerate() {
        let ts = format!("2025-{:02}-15T10:00:00", m + 1);
        assert_eq!(format_timestamp(&ts, today()), format!("{name} 15"));
    }
    // 2026-11-21 is a Saturday: the six days before it.
    let sat = jiff::civil::date(2026, 11, 21);
    for (day, name) in [
        (20, "Fri"),
        (19, "Thu"),
        (18, "Wed"),
        (17, "Tue"),
        (16, "Mon"),
        (15, "Sun"),
    ] {
        let ts = format!("2026-11-{day}T08:30:00");
        assert_eq!(format_timestamp(&ts, sat), format!("{name} 08:30"));
    }
    assert_eq!(
        format_timestamp("2026-11-14T08:30:00", sat),
        "Nov 14",
        "a week ago"
    );
}

#[test]
fn the_pane_scrolls_to_the_selected_message() {
    let msgs: Vec<Message> = (0..20)
        .map(|i| plain("Ann", &format!("message {i:02}")))
        .collect();
    let mut st = state_with(msgs);
    st.selected = 0;
    let (_, text) = draw(&st, 50, 12, true);
    assert!(text.iter().any(|r| r.contains("message 00")));
    assert!(!text.iter().any(|r| r.contains("message 19")));
    // Only the down arrow: nothing above.
    assert!(!text.iter().any(|r| r.ends_with("^║")));
    assert!(text[10].ends_with("v║"), "{text:#?}");
    st.selected = 19;
    let (_, text) = draw(&st, 50, 12, true);
    assert!(text.iter().any(|r| r.contains("message 19")));
    assert!(!text.iter().any(|r| r.contains("message 00")));
    assert!(text[2].ends_with("^║"), "{text:#?}");
    assert!(!text[10].ends_with("v║"));
}
