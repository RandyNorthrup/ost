// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The compose box: editing, what it shows and where the cursor goes.

use super::*;
use crate::tui::app::ui_tests::rows;
use ratatui::{Terminal, backend::TestBackend};

fn typed(s: &str) -> ComposeState {
    let mut c = ComposeState::default();
    for ch in s.chars() {
        c.insert_char(ch);
    }
    c
}

/// Draws the box filling a `width` x `height` terminal: its rows, and the
/// cursor when it is shown.
fn draw(
    state: &ComposeState,
    width: u16,
    height: u16,
    focused: bool,
) -> (Vec<String>, Option<(u16, u16)>) {
    let mut term = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    term.draw(|f| render(f.area(), f, state, "General", focused))
        .expect("drawn");
    let b = term.backend();
    let pos = b.cursor_position();
    let cursor = if b.cursor_visible() {
        Some((pos.x, pos.y))
    } else {
        None
    };
    (rows(b.buffer()), cursor)
}

#[test]
fn editing_works_on_characters_not_bytes() {
    let mut c = typed("héllo😀");
    assert_eq!(c.cursor_pos, 6);
    c.backspace();
    assert_eq!(c.input, "héllo");
    c.move_home();
    c.move_right();
    c.delete();
    assert_eq!(c.input, "hllo");
    c.insert_char('é');
    assert_eq!(c.input, "héllo");
    assert_eq!(c.cursor_pos, 2);
    c.move_left();
    c.move_left();
    c.move_left();
    assert_eq!(c.cursor_pos, 0, "stops at the start");
    c.backspace();
    assert_eq!(c.input, "héllo", "nothing before the start");
    c.move_end();
    c.move_right();
    assert_eq!(c.cursor_pos, 5, "stops at the end");
    c.delete();
    assert_eq!(c.input, "héllo", "nothing after the end");
    c.insert_newline();
    c.insert_char('x');
    assert_eq!(c.input, "héllo\nx");
    c.clear();
    assert!(c.input.is_empty());
    assert_eq!(c.cursor_pos, 0);
}

#[test]
fn sending_trims_and_clears_but_never_sends_blank_text() {
    let mut c = typed("  hi there \n");
    assert_eq!(c.send().as_deref(), Some("hi there"));
    assert!(c.input.is_empty());
    assert_eq!(c.cursor_pos, 0);
    let mut c = typed(" \n ");
    assert_eq!(c.send(), None);
    assert_eq!(c.input, " \n ", "kept as it was");
}

#[test]
fn the_display_line_flattens_newlines_and_scrolls_to_the_cursor() {
    let d = compose_display_text("ab\ncd", 3, 20);
    assert_eq!(d.visible, "ab | cd");
    assert_eq!(d.cursor_offset, 5, "after the ' | '");
    let d = compose_display_text("abc", 1, 20);
    assert_eq!((d.visible.as_str(), d.cursor_offset), ("abc", 1));
    // Longer than the box (9 columns of text): the cursor stays in view.
    let long = "0123456789abcdef";
    let d = compose_display_text(long, 16, 10);
    assert_eq!(d.visible, "89abcdef");
    assert_eq!(d.cursor_offset, 8);
    let d = compose_display_text(long, 2, 10);
    assert_eq!(d.visible, "012345678");
    assert_eq!(d.cursor_offset, 2);
    // No room at all.
    let d = compose_display_text(long, 3, 1);
    assert_eq!((d.visible.as_str(), d.cursor_offset), ("", 0));
}

#[test]
fn an_empty_box_shows_where_the_message_goes() {
    let (text, cursor) = draw(&ComposeState::default(), 50, 4, true);
    assert_eq!(text[0].chars().next(), Some('╔'));
    assert!(text[1].contains("Ctrl+Enter: new line"));
    assert!(text[1].contains("Enter \u{27A4}"));
    assert!(
        text[2].contains(" Type a message to General..."),
        "{text:#?}"
    );
    assert_eq!(cursor, Some((2, 2)));
    // Not focused: plain border, no cursor.
    let (text, cursor) = draw(&ComposeState::default(), 50, 4, false);
    assert_eq!(text[0].chars().next(), Some('┌'));
    assert_eq!(cursor, None);
    // A narrow box cuts the placeholder.
    let (text, _) = draw(&ComposeState::default(), 12, 4, true);
    assert_eq!(text[2], "║ Type a me║");
}

#[test]
fn typed_text_shows_with_the_cursor_after_it() {
    let mut c = typed("hello");
    let (text, cursor) = draw(&c, 40, 4, true);
    assert!(text[2].starts_with("║ hello "), "{text:#?}");
    assert_eq!(cursor, Some((7, 2)));
    c.move_home();
    let (_, cursor) = draw(&c, 40, 4, true);
    assert_eq!(cursor, Some((2, 2)));
    // A long draft scrolls: its end is shown.
    let c = typed(&("x".repeat(30) + "END"));
    let (text, cursor) = draw(&c, 20, 4, true);
    assert!(text[2].contains("END"), "{text:#?}");
    assert_eq!(cursor, Some((18, 2)));
    let (_, cursor) = draw(&c, 20, 4, false);
    assert_eq!(cursor, None);
}

#[test]
fn a_box_too_small_draws_only_what_fits() {
    let c = typed("hello");
    // Border only.
    let (text, cursor) = draw(&c, 20, 2, true);
    assert!(!text.concat().contains("Enter"));
    assert_eq!(cursor, None);
    // Toolbar only, no input line.
    let (text, cursor) = draw(&c, 30, 3, true);
    assert!(text[1].contains("Enter"));
    assert!(!text.concat().contains("hello"));
    assert_eq!(cursor, None);
}
