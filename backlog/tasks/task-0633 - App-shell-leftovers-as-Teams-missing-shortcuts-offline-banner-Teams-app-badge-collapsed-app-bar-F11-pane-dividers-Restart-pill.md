---
id: TASK-0633
title: >-
  App shell leftovers as Teams: missing shortcuts, offline banner, Teams app
  badge, collapsed app bar, F11, pane dividers, Restart pill
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T05:39:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop (docs/parity/shell-settings.md §1, §4, §7-§9, §12, §13): Ctrl+H history, Ctrl+L list, Ctrl+M message pane, Ctrl+F6 / Ctrl+Shift+F6 next / previous section, F11 full screen, Ctrl+Alt+Shift+1 downloads diagnostic logs, Ctrl+Alt+Enter focuses the pane divider (arrows resize) and Ctrl+Shift+Enter restores the default width, Alt+/ shows shortcuts. An Offline / Reconnecting banner sits at the top of the main pane ("You're offline…" / "Reconnecting…"; confirm wording on winpc). Collapse app bar leaves a ≡ button in the rail; right-click ▸ Pin AppBar keeps it visible. In the Separate view the Teams app badges channels with unread @mentions and followed threads (2026 badge model, SS §4 "Badges"). A Restart pill appears beside ··· when an update is staged. Pinned windows shrink slightly. With enableResizableSlotsPolishedCursor a focused divider also shows Resize smaller / Resize larger buttons (docs/spec/chat-list-and-header.md §1; check the live flag). (Double-click pop-out of a chat row is in the chat keyboard task.)
Gap items: docs/parity/gaps-shell-calendar-files.md §1 (2 items), §6 (1 item), §7 (3 items), §9 (1 item), §20 (1 item), §21 (1 item); docs/parity/gaps-chat-messages.md §A1 (divider shortcuts, Resize buttons), §A12 (Ctrl+L, Ctrl+F6).
Built so far: F1, Ctrl+=/-/0, Ctrl+Alt+Shift+R, Ctrl+O, Ctrl+Shift+N (Main.qml:383-395, 683-685; Conversation.qml:904); F11 only in the meeting window (CallWindow.qml:5142); chat list divider with drag, double-click reset and arrow keys (ChatList.qml:795-812); Chat badge rules (Main.qml:2618-2620, ChatList.qml:563); auto collapse hides the whole rail (AppRail.qml:84-90); About's update line and Update now (TASK-0154); tray Help ▸ Collect Support Files (TASK-0041); outbox queue and replay (src/api/outbox.rs); the bottom red statusText strip (Main.qml:5135).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Ctrl+L, Ctrl+M, Ctrl+F6, Ctrl+Shift+F6, F11, Alt+/, Ctrl+Alt+Shift+1, Ctrl+Alt+Enter and Ctrl+Shift+Enter work in the main window as in Teams desktop, and the Keyboard shortcuts dialog lists them
- [ ] #2 Losing the network shows Teams' Offline banner at the top of the main pane, Reconnecting while it retries, and it clears on reconnect; checked against Teams on winpc
- [ ] #3 With Collapse app bar the rail keeps Teams' ≡ button, and right-click ▸ Pin AppBar works as in Teams
- [ ] #4 In the Separate view the Teams app shows Teams' badge count
- [ ] #5 A staged update (a newer release found) shows Teams' Restart pill beside ··· that restarts OST, or the item is recorded as not applicable with the reason
- [ ] #6 Pin on top behaves as Teams desktop does (checked live), and harness tests cover the new shortcuts (chat-list double-click pop-out is TASK-0599)
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the warning after two pop-out windows ("may slow the system… Proceed"); drag to reorder on the app bar (only Move up / Move down, AppRail.qml:315-316); the count is unread unmuted chats plus Activity only (Main.qml:734-735): no Teams/channel count, mention or followed-thread rules
- [ ] #8 Open application in background starts OST hidden in the tray at sign-in, as Teams
<!-- AC:END -->
