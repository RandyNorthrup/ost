---
id: TASK-0632
title: >-
  Title bar as Teams: Back/Forward history menu (Ctrl+H, 12 places) and
  search-box slash commands
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop: hovering Back or Forward opens a list of up to 12 recently visited places (chats, channels, files, tabs, apps); Ctrl+H opens it from the keyboard (docs/parity/shell-settings.md §1 "History menu", §9). History records files, tabs and apps, not only views and chats. Typing "/" in the search box lists commands: /available, /busy, /dnd, /brb, /away, /offline, /goto, /unread, /mentions (SS §1 "Slash commands"); /settings opens Settings ▸ General with Find focused (docs/spec/settings.md "Links into Settings"). Confirm the current command list on Teams desktop (winpc) first.
Gap items: docs/parity/gaps-shell-calendar-files.md §1 (2 items), §2 (1 item).
Built so far: Back/Forward with Alt+Left / Alt+Right over a 50-entry stack of {view, chatId} (desktop/qml/Main.qml:786-812, TitleBar.qml:18-20); Ctrl+G go-to mode with Teams' /goto chip (TASK-0371, TitleBar.qml:209).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hovering Back or Forward, and Ctrl+H, open Teams' history list with up to 12 places, each opening that place, measured against Teams desktop
- [ ] #2 History records chats, channels, channel and chat tabs, files and apps the way Teams does, and Back/Forward step through them
- [ ] #3 Typing / in the search box lists Teams' commands, and each command does what it does in Teams (status changes reach the presence service, /goto enters go-to mode, /unread and /mentions open those views)
- [ ] #4 Live side-by-side comparison with Teams desktop for the history menu and the command list
- [ ] #5 Unit or harness tests cover the history stack's depth and entries and each slash command
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "Hide app and bot messages" filters only the hits already loaded (SearchView.qml:717); it isn't sent with the query (SearchView.qml:143-150)
<!-- AC:END -->
