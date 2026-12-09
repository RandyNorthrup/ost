// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Global search: the query, what it finds and the overlay it draws.

use super::*;
use crate::tui::app::ui_tests::{message, rows, sample_chats, sample_teams};
use ratatui::{Terminal, backend::TestBackend};

fn data() -> (SidebarState, MessagesState) {
    let mut sidebar = SidebarState::default();
    sidebar.update_teams(sample_teams(), None);
    sidebar.update_chats(sample_chats(), None);
    let mut messages = MessagesState::default();
    messages.update_messages(
        "h",
        vec![
            message("Alice", "Lunch plans?\nsecond line"),
            message(
                "Bob",
                "this is a rather long message about lunch that goes on and on and on",
            ),
            message("Lunchbot", "menu: soup"),
        ],
    );
    (sidebar, messages)
}

fn search(query: &str) -> SearchState {
    let (sidebar, messages) = data();
    let mut s = SearchState::default();
    s.activate();
    for c in query.chars() {
        s.insert_char(c);
    }
    s.update_results(&sidebar, &messages);
    s
}

fn draw(state: &SearchState, width: u16, height: u16) -> (Buffer, Vec<String>, Option<(u16, u16)>) {
    let mut term = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    term.draw(|f| render_search_overlay(f, state))
        .expect("drawn");
    let b = term.backend();
    let pos = b.cursor_position();
    let cursor = if b.cursor_visible() {
        Some((pos.x, pos.y))
    } else {
        None
    };
    (b.buffer().clone(), rows(b.buffer()), cursor)
}

#[test]
fn the_query_edits_by_character() {
    let mut s = SearchState::default();
    s.activate();
    assert!(s.active);
    for c in "naïve".chars() {
        s.insert_char(c);
    }
    s.move_left();
    s.move_left();
    s.backspace();
    assert_eq!(s.query, "nave");
    s.move_home();
    s.move_left();
    s.backspace();
    assert_eq!(s.query, "nave", "nothing before the start");
    s.delete_at_cursor();
    assert_eq!(s.query, "ave");
    s.move_end();
    s.move_right();
    s.delete_at_cursor();
    assert_eq!(s.query, "ave", "nothing after the end");
    assert_eq!(s.cursor_pos, 3);
    s.results = vec![SearchResult {
        kind: SearchResultKind::Chat(0),
        label: "x".into(),
        context: "y".into(),
    }];
    s.selected = 0;
    s.deactivate();
    assert!(!s.active && s.query.is_empty() && s.results.is_empty());
    assert_eq!(s.cursor_pos, 0);
    // Opening it again starts afresh.
    s.query = "old".into();
    s.activate();
    assert!(s.query.is_empty());
}

#[test]
fn a_blank_query_finds_nothing() {
    assert!(search("").results.is_empty());
    assert!(search("   ").results.is_empty());
}

#[test]
fn channels_match_by_their_own_or_their_team_name() {
    let s = search("ENGIN");
    let labels: Vec<_> = s.results.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["# Engineering > #General", "# Engineering > #Dev"]);
    assert_eq!(s.results[0].context, "Channel in Engineering");
    assert!(matches!(s.results[1].kind, SearchResultKind::Channel(0, 1)));
    let s = search("art");
    assert!(matches!(s.results[0].kind, SearchResultKind::Channel(1, 0)));
}

#[test]
fn chats_say_whether_they_are_groups() {
    let s = search("project");
    assert_eq!(s.results.len(), 1);
    assert_eq!(s.results[0].label, "Project group");
    assert_eq!(s.results[0].context, "Group conversation");
    assert!(matches!(s.results[0].kind, SearchResultKind::Chat(1)));
    // "Alice" is a one-on-one chat, and a message's sender.
    let s = search("alice");
    assert_eq!(s.results[0].context, "Chat conversation");
    assert!(matches!(s.results[1].kind, SearchResultKind::Message(0)));
}

#[test]
fn messages_match_by_sender_or_text_with_a_snippet() {
    let s = search("lunch");
    let found: Vec<_> = s
        .results
        .iter()
        .map(|r| (r.label.as_str(), r.context.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("Alice (2026-11-20T10:00:00)", "Lunch plans?"),
            (
                "Bob (2026-11-20T10:00:00)",
                "this is a rather long message about lunch that goe..."
            ),
            // Only the sender matched: the text as it is.
            ("Lunchbot (2026-11-20T10:00:00)", "menu: soup"),
        ]
    );
}

#[test]
fn moving_through_results_stays_in_range() {
    let mut s = search("lunch");
    s.select_previous();
    assert_eq!(s.selected, 0);
    s.select_next();
    s.select_next();
    s.select_next();
    assert_eq!(s.selected, 2);
    assert_eq!(
        s.selected_result().unwrap().label,
        "Lunchbot (2026-11-20T10:00:00)"
    );
    let mut none = search("nothing like this");
    none.select_next();
    assert_eq!(none.selected, 0);
    assert!(none.selected_result().is_none());
}

#[test]
fn closed_search_draws_nothing() {
    let s = SearchState::default();
    let (_, text, cursor) = draw(&s, 40, 10);
    assert!(text.iter().all(|r| r.trim().is_empty()));
    assert_eq!(cursor, None);
}

#[test]
fn an_empty_query_shows_the_hint_and_the_cursor() {
    let mut s = SearchState::default();
    s.activate();
    let (_, text, cursor) = draw(&s, 60, 10);
    assert!(text[0].trim().is_empty(), "the header row is left alone");
    assert!(text[1].contains(" Search (Esc to close) "));
    assert!(text[2].contains("Search channels, chats, messages..."));
    assert!(text[4].trim().is_empty(), "no dropdown yet");
    assert_eq!(cursor, Some((2, 2)));
    // A narrow bar cuts the hint by display width.
    let (_, text, _) = draw(&s, 12, 10);
    assert!(text[2].starts_with("│ \u{1F50D}"), "{text:#?}");
    assert!(!text[2].contains("chats"));
}

#[test]
fn results_list_under_the_bar_with_the_selection_highlighted() {
    let mut s = search("lunch");
    s.select_next();
    let (buf, text, cursor) = draw(&s, 80, 20);
    assert!(text[2].contains(" lunch"));
    assert_eq!(cursor, Some((7, 2)), "after the query");
    // Results: borders on rows 4 and 8, three rows between.
    assert!(
        text[5].contains("Alice (2026-11-20T10:00:00) - Lunch plans?"),
        "{text:#?}"
    );
    assert!(text[6].contains("Bob"));
    assert!(text[7].contains("Lunchbot"));
    assert!(text[5].contains('\u{1F4AC}'));
    let bob_x = text[6].find("Bob").unwrap();
    let bob_col = text[6][..bob_x].chars().count() as u16;
    let bob = &buf[(bob_col, 6)];
    assert_eq!(bob.bg, Color::DarkGray);
    assert!(bob.modifier.contains(Modifier::BOLD));
    let alice_col = text[5][..text[5].find("Alice").unwrap()].chars().count() as u16;
    assert_eq!(buf[(alice_col, 5)].bg, Color::Reset);
    assert!(text[9].trim().is_empty(), "nothing below the list");

    // Channel and chat icons.
    let s = search("e");
    let (_, text, _) = draw(&s, 80, 20);
    assert!(text[5].contains(" # # Engineering > #General - Channel in Engineering"));
    assert!(
        text.iter()
            .any(|r| r.contains('\u{1F464}') && r.contains("Alice"))
    );
}

#[test]
fn no_results_says_so() {
    let s = search("zzz");
    let (_, text, _) = draw(&s, 60, 12);
    assert!(text[5].contains(" No results found"), "{text:#?}");
}

#[test]
fn a_long_list_shows_ten_and_scrolls_to_the_selection() {
    let mut s = SearchState::default();
    s.activate();
    s.insert_char('m');
    s.results = (0..15)
        .map(|i| SearchResult {
            kind: SearchResultKind::Message(i),
            label: format!("result {i:02}"),
            context: "ctx".into(),
        })
        .collect();
    let (_, text, _) = draw(&s, 60, 30);
    assert!(text[5].contains("result 00"));
    assert!(text[14].contains("result 09"));
    assert!(!text.iter().any(|r| r.contains("result 10")));
    s.selected = 12;
    let (_, text, _) = draw(&s, 60, 30);
    assert!(text[5].contains("result 03"), "{text:#?}");
    assert!(text[14].contains("result 12"));
    // A short terminal clips the list.
    s.selected = 0;
    let (_, text, _) = draw(&s, 60, 8);
    assert!(text[5].contains("result 00"), "{text:#?}");
    assert!(!text.iter().any(|r| r.contains("result 01")));
}

#[test]
fn tiny_terminals_draw_what_fits() {
    let s = search("lunch");
    // Two rows: no room once the header and status are kept.
    let (_, text, cursor) = draw(&s, 60, 2);
    assert!(text.iter().all(|r| r.trim().is_empty()));
    assert_eq!(cursor, None);
    // The bar's border only, no results.
    let (_, text, _) = draw(&s, 60, 4);
    assert!(!text.concat().contains("Alice"));
    // Two more rows: one for the results' border, none for results.
    let (_, text, _) = draw(&s, 60, 6);
    assert!(text[2].contains(" lunch"));
    assert!(!text.concat().contains("Alice"));
}

#[test]
fn a_long_query_scrolls_to_the_cursor() {
    let mut s = SearchState::default();
    s.activate();
    for c in "abcdefghijklmnopqrstuvwxyz".chars() {
        s.insert_char(c);
    }
    // 20 wide: 18 inside the border, 16 for the query.
    let (_, text, cursor) = draw(&s, 20, 10);
    assert!(text[2].contains(" lmnopqrstuvwxyz"), "{text:#?}");
    assert!(!text[2].contains('k'));
    assert_eq!(cursor, Some((17, 2)));
    s.move_home();
    let (_, text, cursor) = draw(&s, 20, 10);
    assert!(text[2].contains(" abcdefghijklmnop"), "{text:#?}");
    assert_eq!(cursor, Some((2, 2)));
}

#[test]
fn result_rows_cut_the_context_to_fit() {
    let r = SearchResult {
        kind: SearchResultKind::Chat(0),
        label: "Label".into(),
        context: "a context that is far too long".into(),
    };
    let area = Rect::new(0, 0, 24, 1);
    let mut buf = Buffer::empty(area);
    render_result_row(area, &mut buf, &r, false);
    let row = &rows(&buf)[0];
    assert!(row.contains("Label - a context"), "{row}");
    assert!(!row.contains("long"));
    // No width: nothing drawn.
    let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
    render_result_row(Rect::new(0, 0, 0, 1), &mut buf, &r, true);
    assert_eq!(rows(&buf)[0], "    ");
    // A dropdown with no room inside its border draws the border only.
    let area = Rect::new(0, 0, 10, 2);
    let mut buf = Buffer::empty(area);
    render_results_dropdown(area, &mut buf, &search("lunch"));
    assert_eq!(rows(&buf), ["┌────────┐", "└────────┘"]);
    let mut buf = Buffer::empty(area);
    render_results_dropdown(Rect::new(0, 0, 0, 0), &mut buf, &search("lunch"));
    assert!(rows(&buf).concat().trim().is_empty());
}
