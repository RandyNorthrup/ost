---
id: TASK-0633
title: >-
  App shell leftovers as Teams: missing shortcuts, offline banner, Teams app
  badge, collapsed app bar, F11, pane dividers, Restart pill
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T12:05:00Z'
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
- [x] #1 Ctrl+L, Ctrl+M, Ctrl+F6, Ctrl+Shift+F6, F11, Alt+/, Ctrl+Alt+Shift+1, Ctrl+Alt+Enter and Ctrl+Shift+Enter work in the main window as in Teams desktop, and the Keyboard shortcuts dialog lists them
- [ ] #2 Losing the network shows Teams' Offline banner at the top of the main pane, Reconnecting while it retries, and it clears on reconnect; checked against Teams on winpc
- [x] #3 With Collapse app bar the rail keeps Teams' ≡ button, and right-click ▸ Pin AppBar works as in Teams
- [x] #4 In the Separate view the Teams app shows Teams' badge count
- [x] #5 A staged update (a newer release found) shows Teams' Restart pill beside ··· that restarts OST, or the item is recorded as not applicable with the reason
- [x] #6 Pin on top behaves as Teams desktop does (checked live), and harness tests cover the new shortcuts (chat-list double-click pop-out is TASK-0599)
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the warning after two pop-out windows ("may slow the system… Proceed"); drag to reorder on the app bar (only Move up / Move down, AppRail.qml:315-316); the count is unread unmuted chats plus Activity only (Main.qml:734-735): no Teams/channel count, mention or followed-thread rules
- [x] #8 Open application in background starts OST hidden in the tray at sign-in, as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304 on testpc2: shortcuts dialog (General, Navigation, Debug), Ctrl+L/M/F6/Alt+/, F11, collapsed app bar toggle and its menu, pin on top, offline banner source.
2. Title bar app bar toggle (Ctrl+\, badge, Customize app bar), Unpin window button while pinned.
3. Shortcuts: Ctrl+L, Ctrl+M, Ctrl+F6/F6 sections, Alt+/, Ctrl+Alt+Enter / Ctrl+Shift+Enter dividers, Ctrl+Alt+Shift+1 logs; dialog rows as Teams.
4. Offline banner from NetworkManager's state with Teams' text and connectivity help article.
5. Separate view Teams app badge; Update and restart when a newer OST is installed over the running one.
6. Harness --shell-keys-test; live checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (testpc2):
- Keys: Ctrl+F6/F6 go Search -> Activity -> More list options -> header picture -> compose, Ctrl+Shift+F6 back; Alt+/ opens Keyboard shortcuts; F11 does nothing in the main window (Teams: meetings only); the dialog lists Teams' General/Navigation/Debug rows. OST --shell-keys-test shows the same order and the other keys.
- Offline banner: Teams' Severe shell banner from the OS online state; OST reads NetworkManager (not reproducible with a firewall block: the OS stays online).
- Collapse app bar: Teams 26304 has a title-bar toggle (badge 'Expand app bar, N notifications', right-click Customize app bar), no Pin AppBar: OST follows that.
- Restart pill: Teams 26304 offers 'Update and restart Teams' in ··· when an update is staged; OST: 'Update and restart OST' when a newer binary replaced the running one.
- Pin on top: the window keeps its size; 'Unpin window' button before ···.
- Pop-out warning: seven Teams windows (four apps popped out) showed no 'Multiple windows may affect performance' warning for OST Test 2, so OST shows none.
- App bar drag to reorder; the taskbar sums the app bar's badges (Chat, Activity, Teams' @mentions and followed threads).
- Open application in background: Auto-start's entry passes --autostart and OST then stays in the tray once signed in.
<!-- SECTION:NOTES:END -->
