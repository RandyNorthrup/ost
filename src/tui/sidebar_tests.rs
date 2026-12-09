// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The sidebar's data, navigation and drawing.

use super::*;
use crate::tui::app::ui_tests::{chat, rows, sample_chats, sample_teams, team};

fn loaded() -> SidebarState {
    let mut s = SidebarState::default();
    s.update_teams(sample_teams(), None);
    s.update_chats(sample_chats(), None);
    s.loading = false;
    s
}

fn draw(state: &SidebarState, width: u16, height: u16, focused: bool) -> (Buffer, Vec<String>) {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    render(area, &mut buf, state, focused);
    let text = rows(&buf);
    (buf, text)
}

/// The row whose text contains `needle`.
fn row_of(text: &[String], needle: &str) -> u16 {
    text.iter()
        .position(|r| r.contains(needle))
        .unwrap_or_else(|| panic!("{needle} not drawn: {text:#?}")) as u16
}

/// The first cell of `needle` on its row.
fn cell_of<'a>(buf: &'a Buffer, text: &[String], needle: &str) -> &'a ratatui::buffer::Cell {
    let y = row_of(text, needle);
    let first = needle.chars().next().unwrap().to_string();
    let x = (0..buf.area.width)
        .find(|x| buf[(*x, y)].symbol() == first && rows_from(buf, *x, y).starts_with(needle))
        .unwrap();
    &buf[(x, y)]
}

fn rows_from(buf: &Buffer, x: u16, y: u16) -> String {
    (x..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn the_flat_list_has_headers_teams_open_channels_and_chats() {
    let s = loaded();
    assert_eq!(
        s.flat_items(),
        [
            SidebarItem::TeamsHeader,
            SidebarItem::Team(0),
            SidebarItem::Channel(0, 0),
            SidebarItem::Channel(0, 1),
            SidebarItem::Team(1),
            SidebarItem::ChatsHeader,
            SidebarItem::Chat(0),
            SidebarItem::Chat(1),
        ]
    );
    assert_eq!(s.item_count(), 8);
    let empty = SidebarState::default();
    assert_eq!(
        empty.flat_items(),
        [SidebarItem::TeamsHeader, SidebarItem::ChatsHeader]
    );
}

#[test]
fn selection_names_and_ids() {
    let mut s = loaded();
    assert_eq!(s.selected, 1);
    assert_eq!(s.selected_item_name().as_deref(), Some("Engineering"));
    assert_eq!(s.selected_item_id(), None, "a team is not a conversation");
    s.selected = 3;
    assert_eq!(
        s.selected_item_name().as_deref(),
        Some("Engineering > #Dev")
    );
    assert_eq!(s.selected_item_id().as_deref(), Some("19:dev@thread.tacv2"));
    s.selected = 7;
    assert_eq!(s.selected_item_name().as_deref(), Some("Project group"));
    assert_eq!(s.selected_item_id().as_deref(), Some("19:grp@thread.v2"));
    s.selected = 5;
    assert_eq!(s.selected_item_name(), None);
    assert_eq!(s.selected_item_id(), None);
    s.selected = 99;
    assert_eq!(s.selected_item_name(), None);
    assert_eq!(s.selected_item_id(), None);
}

#[test]
fn toggling_and_clamping() {
    let mut s = loaded();
    // Not on a team: nothing folds.
    s.selected = 2;
    s.toggle_expand();
    assert!(s.teams[0].expanded);
    s.selected = 1;
    s.toggle_expand();
    assert!(!s.teams[0].expanded);
    assert_eq!(s.item_count(), 6);
    s.selected = 40;
    s.clamp_selection();
    assert_eq!(s.selected, 5, "the last row");
    // On the Chats header with no chats below it, it stays on the header.
    s.chats.clear();
    s.selected = 3;
    s.clamp_selection();
    assert_eq!(s.flat_items()[s.selected], SidebarItem::ChatsHeader);
    // A bare list: up and down never leave it.
    let mut e = SidebarState::default();
    e.move_down();
    e.move_up();
    e.clamp_selection();
    assert!(e.selected <= 1);
}

#[test]
fn a_reload_keeps_your_folds_your_row_and_the_open_chat_read() {
    let mut s = loaded();
    // You folded Engineering and opened Design, then chose Art.
    s.teams[0].expanded = false;
    s.teams[1].expanded = true;
    s.selected = s
        .flat_items()
        .iter()
        .position(|i| *i == SidebarItem::Channel(1, 0))
        .unwrap();
    // The new list puts a team first; Art is the open (read) channel.
    let mut teams = vec![team(
        "t0",
        "Admin",
        true,
        &[("19:adm@thread.tacv2", "Ops", true)],
    )];
    teams.extend(sample_teams());
    s.update_teams(teams, Some("19:art@thread.tacv2"));
    assert!(s.teams[0].expanded, "a new team as Teams has it");
    assert!(!s.teams[1].expanded, "Engineering stays folded");
    assert!(s.teams[2].expanded, "Design stays open");
    assert_eq!(s.selected_item_name().as_deref(), Some("Design > #Art"));
    assert!(!s.teams[2].channels[0].unread, "the open channel is read");
    assert!(s.teams[0].channels[0].unread);

    // Chats: the order changes, the selection follows its chat.
    s.selected = s
        .flat_items()
        .iter()
        .position(|i| *i == SidebarItem::Chat(0))
        .unwrap();
    let mut chats = sample_chats();
    chats.reverse();
    chats[0].unread = true;
    s.update_chats(chats, Some("19:grp@thread.v2"));
    assert_eq!(s.selected_item_name().as_deref(), Some("Alice"));
    assert!(!s.chats[0].unread, "the open chat is read");

    // The selected chat went away: the selection stays in range.
    s.update_chats(vec![chat("19:zed@unq.gbl.spaces", "Zed")], None);
    assert!(s.selected < s.item_count());
    assert_eq!(s.chats.len(), 1);
}

#[test]
fn unread_flags_renames_and_lookups() {
    let mut s = loaded();
    assert_eq!(s.unread_chats(), 1);
    assert!(s.set_unread("19:alice@unq.gbl.spaces", true));
    assert!(!s.set_unread("19:alice@unq.gbl.spaces", true), "no change");
    assert_eq!(s.unread_chats(), 2);
    s.chats[0].muted = true;
    assert_eq!(s.unread_chats(), 1, "muted chats don't count");
    assert!(s.set_unread("19:gen@thread.tacv2", true));
    assert!(s.teams[0].channels[0].unread);
    assert!(s.set_unread("19:gen@thread.tacv2", false));
    assert!(!s.set_unread("19:nowhere", true));
    assert!(s.is_channel("19:art@thread.tacv2"));
    assert!(!s.is_channel("19:alice@unq.gbl.spaces"));
    s.rename_chat("19:alice@unq.gbl.spaces", "Alice A.".into());
    assert_eq!(s.chats[0].name, "Alice A.");
    s.rename_chat("19:nowhere", "x".into());
    assert_eq!(s.chats.len(), 2);
}

#[test]
fn loading_shows_until_data_comes() {
    let s = SidebarState::default();
    let (buf, text) = draw(&s, 22, 6, true);
    assert!(text[1].contains("Loading..."), "{text:#?}");
    assert_eq!(buf[(0, 0)].symbol(), "╔", "focused: double border");
    assert_eq!(buf[(0, 0)].fg, Color::Yellow);
    let (buf, _) = draw(&s, 22, 6, false);
    assert_eq!(buf[(0, 0)].symbol(), "┌");
    assert_eq!(buf[(0, 0)].fg, Color::DarkGray);
    // Too small for the text: just the border.
    let (_, text) = draw(&s, 2, 2, true);
    assert!(!text.concat().contains("Loading"));
    // Loaded but empty: the headers.
    let s = SidebarState {
        loading: false,
        ..Default::default()
    };
    let (_, text) = draw(&s, 22, 6, true);
    assert!(text[1].contains(">> TEAMS"));
    assert!(text[2].contains("-- CHATS ---"));
}

#[test]
fn rows_show_folds_cursor_unread_and_badges() {
    let mut s = loaded();
    s.chats.push(Chat {
        name: "Online Olga".into(),
        id: "19:olga".into(),
        is_group: false,
        unread: false,
        muted: false,
        online: true,
    });
    s.chats.push(Chat {
        name: "Muted Max".into(),
        id: "19:max".into(),
        is_group: true,
        unread: true,
        muted: true,
        online: false,
    });
    let (buf, text) = draw(&s, 30, 14, true);
    assert!(text[1].contains(">> TEAMS"));
    assert!(
        text[2].contains("\u{25BA}\u{25BC} Engineering"),
        "{}",
        text[2]
    );
    assert!(text[3].contains("# General"));
    assert!(text[5].contains(" \u{25B6} Design"));
    assert!(text[6].contains(" -- CHATS (1) ----"), "{}", text[6]);
    assert!(text[7].contains("Alice"));
    assert!(text[8].contains("Project group") && text[8].trim_end().ends_with("\u{25CF}║"));

    // Selected: highlighted; unread: bold; a folded team with unread
    // channels is bold, an open one is not.
    let eng = cell_of(&buf, &text, "Engineering");
    assert_eq!(eng.bg, Color::DarkGray);
    assert!(eng.modifier.contains(Modifier::BOLD));
    let dev = cell_of(&buf, &text, "Dev");
    assert!(dev.modifier.contains(Modifier::BOLD));
    assert_eq!(dev.fg, Color::White);
    let general = cell_of(&buf, &text, "General");
    assert!(!general.modifier.contains(Modifier::BOLD));
    assert_eq!(general.fg, Color::Gray);
    let design = cell_of(&buf, &text, "Design");
    assert!(design.modifier.contains(Modifier::BOLD));
    let dot_row = row_of(&text, "Project group");
    let dot = &buf[(28, dot_row)];
    assert_eq!(dot.symbol(), "\u{25CF}");
    assert_eq!(dot.fg, Color::Yellow);
    // Online: a green star; muted and unread: bold without a dot.
    let olga = row_of(&text, "Online Olga");
    assert_eq!(buf[(28, olga)].symbol(), "*");
    assert_eq!(buf[(28, olga)].fg, Color::Green);
    let max = row_of(&text, "Muted Max");
    assert!(!text[max as usize].contains('\u{25CF}'));
    assert!(
        cell_of(&buf, &text, "Muted Max")
            .modifier
            .contains(Modifier::BOLD)
    );

    // Unfocused: no ">>" on the header.
    let (_, text) = draw(&s, 30, 14, false);
    assert!(text[1].contains("   TEAMS") && !text[1].contains(">>"));

    // The selected chat with a dot keeps the highlight under the dot.
    s.selected = 7;
    let (buf, text) = draw(&s, 30, 14, true);
    let dot = &buf[(28, row_of(&text, "Project group"))];
    assert_eq!(dot.bg, Color::DarkGray);
    assert!(text[row_of(&text, "Project group") as usize].contains('\u{25BA}'));
}

#[test]
fn long_names_are_cut_to_leave_the_badge() {
    let mut s = loaded();
    s.chats[1].name = "A very long group chat name indeed".into();
    let (_, text) = draw(&s, 16, 12, true);
    let r = &text[row_of(&text, "A very") as usize];
    assert!(r.contains('\u{25CF}'), "the badge stays: {r}");
    assert!(!r.contains("indeed"));
    // No room at all: rows are skipped, not drawn over the border.
    let (_, text) = draw(&s, 2, 10, true);
    assert!(!text.concat().contains("TEAMS"));
}

#[test]
fn the_list_scrolls_to_keep_the_selection_visible() {
    assert_eq!(compute_scroll_offset(0, 10, 5), 0, "it all fits");
    assert_eq!(compute_scroll_offset(3, 4, 8), 0, "already visible");
    assert_eq!(compute_scroll_offset(5, 4, 8), 2);
    assert_eq!(compute_scroll_offset(7, 4, 8), 4);
    assert_eq!(compute_scroll_offset(9, 4, 8), 4, "never past the end");

    let mut s = loaded();
    s.selected = 7;
    // Four rows inside the border.
    let (_, text) = draw(&s, 24, 6, true);
    assert!(!text.concat().contains("TEAMS"), "scrolled: {text:#?}");
    assert!(text[4].contains("Project group"), "{text:#?}");
}

#[test]
fn moving_skips_both_headers() {
    let mut s = loaded();
    s.selected = 4;
    s.move_down();
    assert_eq!(s.selected, 6);
    s.move_up();
    assert_eq!(s.selected, 4);
    s.selected = 1;
    s.move_up();
    assert_eq!(s.selected, 1, "the Teams header is skipped back down");
    // No teams, no chats: down from the top header lands on the other.
    let mut e = SidebarState::default();
    e.move_down();
    assert_eq!(e.selected, 1);
}
