// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The whole screen drawn for an app state.

use super::*;
use crate::tui::app::ui_tests::{message, rows, sample_chats, sample_teams, screen};
use crate::tui::log_capture::LogBuffer;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

fn app() -> App {
    App::new(LogBuffer::new())
}

#[test]
fn the_status_indicator_reads_online_or_not() {
    assert_eq!(status_indicator(true), ("*", Color::Green));
    assert_eq!(status_indicator(false), ("o", Color::Red));
}

#[test]
fn header_and_status_bar_while_connecting() {
    let a = app();
    let s = screen(&a, 100, 20);
    assert!(s[0].starts_with(" OST Client "), "{}", s[0]);
    assert!(s[0].contains("[?] Help"));
    assert!(s[0].contains("o Connecting..."));
    assert!(s[0].trim_end().ends_with("Loading..."), "{}", s[0]);
    let status = &s[19];
    assert!(
        status.contains("o Connecting...  | (none) | Tab: sidebar  | ?: help | C-k: search"),
        "{status}"
    );
    // The sidebar shows it is loading; the messages pane what to do.
    assert!(
        s.iter()
            .any(|r| r.contains("Loading...") && r.starts_with('║'))
    );
    assert!(
        s.iter()
            .any(|r| r.contains("Select a channel or chat to view messages"))
    );
    assert!(s.iter().any(|r| r.contains("Type a message to ...")));
}

#[test]
fn online_with_a_chat_open() {
    let mut a = app();
    a.user_name = "Pat Doe".into();
    a.is_online = true;
    a.connection_state = "Connected".into();
    a.sidebar.update_teams(sample_teams(), None);
    a.sidebar.update_chats(sample_chats(), None);
    a.sidebar.loading = false;
    a.channel_name = "Engineering > #Dev".into();
    a.current_chat_id = Some("19:dev@thread.tacv2".into());
    a.messages.update_messages(
        "Engineering > #Dev",
        vec![message("Alice", "standup in five")],
    );
    a.active_pane = Pane::Compose;
    let mut term =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).expect("terminal");
    term.draw(|f| a.render(f)).expect("drawn");
    let buf = term.backend().buffer().clone();
    let s = rows(&buf);
    assert!(s[0].contains("* online"));
    assert!(s[0].trim_end().ends_with("Pat Doe"));
    let star = s[0].find("* online").unwrap() as u16;
    assert_eq!(buf[(star, 0)].fg, Color::Green);
    assert!(
        s[19].contains("* Connected  | Engineering > #Dev | Tab: compose "),
        "{}",
        s[19]
    );
    assert!(s.iter().any(|r| r.contains(" Engineering > #Dev ")));
    assert!(s.iter().any(|r| r.contains("standup in five")));
    assert!(
        s.iter()
            .any(|r| r.contains("Type a message to Engineering > #Dev..."))
    );
    // Only the focused pane has the double border.
    let compose_top = s.iter().rposition(|r| r.contains('╔')).unwrap();
    assert!(compose_top >= 15, "compose is the focused pane: {s:#?}");
    assert_eq!(s.iter().filter(|r| r.contains('╔')).count(), 1);
    // The cursor is in the compose box.
    assert!(term.backend().cursor_visible());
    assert_eq!(term.backend().cursor_position().y, 17);
}

#[test]
fn status_messages_replace_the_status_line() {
    let mut a = app();
    a.status_message = Some("Message sent".into());
    a.status_is_error = false;
    let mut term =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 12)).expect("terminal");
    term.draw(|f| a.render(f)).expect("drawn");
    let s = rows(term.backend().buffer());
    assert!(s[11].starts_with(" Message sent "), "{}", s[11]);
    assert!(!s[11].contains("Tab:"));
    assert_eq!(term.backend().buffer()[(1, 11)].fg, Color::Green);

    a.status_message = Some("Failed to send".into());
    a.status_is_error = true;
    term.draw(|f| a.render(f)).expect("drawn");
    assert_eq!(term.backend().buffer()[(1, 11)].fg, Color::Red);
}

#[test]
fn the_debug_log_takes_the_bottom_of_the_screen() {
    let logs = LogBuffer::new();
    for i in 0..30 {
        logs.push(format!("2026-11-20T10:00:00Z  INFO log line {i:02}"));
    }
    let mut a = App::new(logs);
    let (backend, _rx) = crate::tui::backend::net_tests::channel_backend();
    let ctrl_d = Event::Key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL));
    a.handle_event(ctrl_d, &backend);
    a.debug_log.refresh();
    let s = screen(&a, 80, 30);
    let title = s.iter().position(|r| r.contains(" Debug Log ")).unwrap();
    assert!(title > 15, "below the panes: {title}");
    assert!(s.iter().any(|r| r.contains("log line 29")), "newest shown");
    assert!(!s.iter().any(|r| r.contains("log line 10")));
    a.handle_event(
        Event::Key(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE)),
        &backend,
    );
    let s = screen(&a, 80, 30);
    assert!(!s.iter().any(|r| r.contains("log line 29")), "scrolled up");
    assert!(s.iter().any(|r| r.contains("log line 19")));
    a.handle_event(
        Event::Key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE)),
        &backend,
    );
    let s = screen(&a, 80, 30);
    assert!(s.iter().any(|r| r.contains("log line 29")));
}

#[test]
fn search_and_help_draw_over_the_panes() {
    let mut a = app();
    a.search.activate();
    let s = screen(&a, 80, 24);
    assert!(s[1].contains(" Search (Esc to close) "), "{}", s[1]);
    assert!(s[2].contains("Search channels, chats, messages..."));
    a.search.deactivate();
    a.show_help = true;
    let s = screen(&a, 100, 40);
    assert!(s.iter().any(|r| r.contains(" HELP (? to close) ")));
    assert!(s.iter().any(|r| r.contains(" Press any key to close ")));
    // The header and status bar stay.
    assert!(s[0].contains("OST Client"));
    assert!(s[39].contains("Tab: sidebar"));
}
