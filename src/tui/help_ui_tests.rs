// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The help popup's layout in large and tiny areas.

use super::*;
use crate::tui::app::ui_tests::rows;
use ratatui::{Terminal, backend::TestBackend};

fn draw(width: u16, height: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    term.draw(|f| render_help_popup(f, f.area()))
        .expect("drawn");
    rows(term.backend().buffer())
}

#[test]
fn the_popup_is_centred_with_two_columns_of_keys() {
    let text = draw(100, 40);
    // 84 x 30, centred: columns 8..92, rows 5..35.
    assert!(
        text[5][8..].starts_with("┌ HELP (? to close) "),
        "{}",
        text[5]
    );
    assert!(text[34].contains(" Press any key to close "));
    let body = text.join("\n");
    for title in ["NAVIGATION", "PANES", "ANYWHERE", "COMPOSE"] {
        assert!(body.contains(title), "{title}");
    }
    // Left and right columns share rows.
    let nav = text.iter().find(|r| r.contains("NAVIGATION")).unwrap();
    assert!(nav.contains("COMPOSE"), "{nav}");
    let send = text.iter().find(|r| r.contains("Ctrl+Enter")).unwrap();
    assert!(send.contains("New line"));
}

#[test]
fn a_small_area_shrinks_the_popup_and_a_tiny_one_draws_only_its_frame() {
    let text = draw(40, 12);
    assert!(text[1].starts_with(" ┌ HELP"), "{text:#?}");
    assert!(text[10].starts_with(" └"));
    // One cell: no room inside the border.
    let text = draw(3, 3);
    assert!(text[0].trim().is_empty() && text[2].trim().is_empty());
    assert!(!text[1].trim().is_empty(), "the frame's one cell");
    assert!(!text.concat().contains("NAV"));
}

#[test]
fn geometry_helpers() {
    let area = Rect::new(10, 5, 20, 10);
    assert_eq!(centered_rect(8, 4, area), Rect::new(16, 8, 8, 4));
    assert_eq!(centered_rect(30, 20, area), Rect::new(10, 5, 30, 20));
    assert_eq!(inset(area, 1, 2), Rect::new(11, 7, 18, 6));
    assert_eq!(inset(Rect::new(0, 0, 1, 1), 1, 1), Rect::new(1, 1, 0, 0));
}
