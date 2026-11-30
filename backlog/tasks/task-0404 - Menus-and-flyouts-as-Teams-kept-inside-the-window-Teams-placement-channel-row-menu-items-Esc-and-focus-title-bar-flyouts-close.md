---
id: TASK-0404
title: >-
  Menus and flyouts as Teams: kept inside the window, Teams' placement, channel
  row menu items, Esc and focus, title bar flyouts close
status: To Do
assignee: []
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T05:46:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 C-07: A ··· menu that doesn't fit below its row (chat list near the window's bottom) opens above it as Teams does, so every item (Leave, Hide) can be reached, checked side by side
- [ ] #2 C-08: Chat list row and message ··· menus line up with their button the way Teams does (start-aligned, opening toward the conversation), checked side by side
- [ ] #3 C-09: A channel row's ··· menu has Teams' current items: Open in new window | Mark as unread, Manage notifications, Move to section, Hide | Edit channel, Manage channel, Copy link, Get email address, Workflows | Archive channel, Delete channel (no See new posts at top or Recommend items there), checked side by side
- [ ] #4 C-10: Menus and cards opened with the mouse (a channel row's ···, a calendar event's card) take the keyboard focus and close on Esc, and switching apps moves the focus into the new app instead of leaving it in a hidden view, checked side by side
- [ ] #5 C-11: The profile flyout and Settings and more close on Esc and on a click anywhere else, as Teams does, checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: MenuPopup.qml takes the focus and handles Esc, arrows and Tab when it gets the focus (TASK-0370), and its rows, separators and submenus are Teams'; ChannelMenu.qml was measured on 2026-11-09 (row menu with See new posts at top and Recommend / Stop recommending for owners); the title bar's profile flyout (TitleBar.qml menu) and Settings and more (moreMenu) are plain items toggled by their buttons. Outside clicks already close MenuPopup menus.
<!-- SECTION:NOTES:END -->
