// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The debug log pane: its history limit, colours and drawing.

use super::*;
use crate::tui::app::ui_tests::rows;

fn with_lines(n: usize) -> DebugLogState {
    let buffer = LogBuffer::new();
    for i in 0..n {
        buffer.push(format!("line {i:04}"));
    }
    let mut state = DebugLogState::new(buffer);
    state.refresh();
    state
}

fn draw(state: &DebugLogState, width: u16, height: u16) -> (Buffer, Vec<String>) {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    render(area, &mut buf, state);
    let text = rows(&buf);
    (buf, text)
}

#[test]
fn history_keeps_the_newest_thousand_lines() {
    let buffer = LogBuffer::new();
    let mut state = DebugLogState::new(buffer.clone());
    for batch in 0..3 {
        for i in 0..400 {
            buffer.push(format!("line {}", batch * 400 + i));
        }
        state.refresh();
        if batch == 1 {
            // Scrolled far back when the oldest lines go.
            state.scroll_up(790);
            assert_eq!(state.scroll_offset, 790);
        }
    }
    assert_eq!(state.line_count(), 1000);
    assert_eq!(state.lines[0], "line 200");
    assert_eq!(state.lines[999], "line 1199");
    assert_eq!(state.scroll_offset, 590, "moved by the 200 dropped");
    // Nothing new: nothing changes.
    state.refresh();
    assert_eq!(state.line_count(), 1000);
}

#[test]
fn opening_the_pane_goes_back_to_the_newest_lines() {
    let mut state = with_lines(20);
    state.toggle();
    state.scroll_up(5);
    state.toggle();
    state.toggle();
    assert!(state.visible);
    assert_eq!(state.scroll_offset, 0);
    // Closing keeps the place.
    state.scroll_up(3);
    state.toggle();
    assert_eq!(state.scroll_offset, 3);
}

#[test]
fn levels_have_colours() {
    let colour = |l: &str| colorize_log_line(l).spans[0].style.fg;
    assert_eq!(
        colour("2024-01-15T10:30:00Z ERROR failed"),
        Some(Color::Red)
    );
    assert_eq!(colour("ERROR: failed"), Some(Color::Red));
    assert_eq!(
        colour("2024-01-15T10:30:00Z  WARN slow"),
        Some(Color::Yellow)
    );
    assert_eq!(colour("WARN: slow"), Some(Color::Yellow));
    assert_eq!(colour("2024-01-15T10:30:00Z  INFO ok"), Some(Color::Green));
    assert_eq!(colour("INFO: ok"), Some(Color::Green));
    assert_eq!(colour("t DEBUG chats"), Some(Color::DarkGray));
    assert_eq!(colour("DEBUG: chats"), Some(Color::DarkGray));
    assert_eq!(colour("t TRACE bytes"), Some(Color::DarkGray));
    assert_eq!(colour("TRACE: bytes"), Some(Color::DarkGray));
    assert_eq!(colour("no level here"), Some(Color::White));
    assert_eq!(colorize_log_line("x WARN y").spans[0].content, "x WARN y");
}

#[test]
fn the_pane_shows_the_newest_lines_or_where_you_scrolled() {
    let mut state = with_lines(30);
    let (buf, text) = draw(&state, 40, 7);
    assert!(text[0].contains(" Debug Log "));
    let title_x = text[0].find("Debug").unwrap() as u16;
    assert_eq!(buf[(title_x, 0)].fg, Color::Cyan);
    // Five lines inside the border: the last five.
    assert!(text[1].contains("line 0025"), "{text:#?}");
    assert!(text[5].contains("line 0029"));
    state.scroll_up(10);
    let (_, text) = draw(&state, 40, 7);
    assert!(text[1].contains("line 0015"));
    assert!(text[5].contains("line 0019"));
    // Scrolled to the oldest: fewer lines than rows.
    state.scroll_up(100);
    let (_, text) = draw(&state, 40, 7);
    assert!(text[1].contains("line 0000"), "{text:#?}");
    assert!(text[2].trim_matches(['│', ' ']).is_empty());
    // An empty log, and a pane too small for any line.
    let (_, text) = draw(&with_lines(0), 40, 4);
    assert!(text[1].trim_matches(['│', ' ']).is_empty());
    let (_, text) = draw(&state, 40, 2);
    assert!(!text.concat().contains("line"));
}
