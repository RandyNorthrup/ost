---
id: TASK-0599
title: >-
  Keyboard as Teams in the chat list and messages: message focus and letter
  keys, Alt+Shift+R, Ctrl+Enter and double-click pop-out, reordering keys
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:01:00Z'
updated_date: '2026-12-09T11:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §11, §13, §20; docs/spec/chat-list-and-header.md §5.1, §5.3, §6; docs/parity/chat.md §23):
- A message takes keyboard focus (Tab / arrows into the message list); focusing it opens its hover bar; Enter moves to the first quick reaction, Esc closes the bar; a hidden "More message options" button opens ···.
- On a focused message: E Edit (own), Del Delete (own), P Pin, S Save, U Mark as unread, F Forward, T Translate, R / Q Reply with quote, Ctrl+Alt+R react to the last message; Shift+Up/Down extends a Forward multiselect.
- Alt+Shift+R replies (with quote) to the last message.
- Chat list: role=tree; Ctrl+Enter on a row and double-click open the chat in a new window; Ctrl+Alt+Shift+Up/Down moves the focused item in a Custom-sorted section. With enableSnapshotAndSortOnConversationSelect the list keeps its order while an item is selected (snapshot-and-sort).

Gap items: docs/parity/gaps-chat-messages.md §A9 (Open in new window keys), §A11 (snapshot-and-sort), §A12 (2 items), §D1 Keyboard, §D3 Reply with quote (P1, keys only) and Message keyboard shortcuts; docs/parity/gaps-shell-calendar-files.md "Pop out a chat" (double-click).

Built so far: Ctrl+Alt+R focuses the newest message's bar with Left/Right (desktop/qml/Conversation.qml:266-278, HoverBar.qml:44); the menus already show each item's key (MessageHost.qml:188-261); Reply with quote from the bar and menus (TASK-0043/0044); chat list Up/Down focus ring with Enter/Space and the "Use Enter or Spacebar to show content" setting (ChatList.qml:89-146); Start reordering with Move Up / Move Down (ChatList.qml:159-170); Open in new window in the row menu (TASK-0075).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Messages can be focused from the keyboard; focusing one shows its hover bar, Enter reaches the first reaction, Esc closes it, and the hidden More message options button opens the ··· menu
- [x] #2 E, Del, P, S, U, F, T, R, Q act on the focused message as Teams 26304 does, each only where its menu item would show: T opens the thread (there is no Translate key), and Shift+Up/Down do nothing (measured on Teams desktop 26304 and Teams web, 2026-12-09)
- [x] #3 Alt+Shift+R starts a quoted reply to the last message
- [x] #4 Chat list: Ctrl+Enter and double-click on a row open it in a new window; Ctrl+Alt+Shift+Up/Down moves an item in a Custom section and saves the order
- [x] #5 The list doesn't re-sort under the selected item while it stays selected, as Teams' snapshot-and-sort
- [x] #6 Checked key by key against Teams desktop on testpc1/testpc2, with a harness keys test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams' keys on Teams web (OST Test 3) and Teams desktop 26304 on testpc2 (WebView2 CDP), and read the keymaps in the 26304 bundles (763654, 358761, 653656)
2. Chat list as a tree: focus ring, arrows, Left/Right folding and ···, typeahead, Home/End, Enter/Space, Ctrl+Enter, double-click, Shift+F10, keyboard drag with Teams' announcements
3. Messages: focus, ring, hover bar, letter keys, Enter/Esc/Tab, Alt+Shift+R
4. Snapshot-and-sort under a filter
5. --chat-keys-test harness, docs/spec updates, live runs
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured on Teams web (OST Test 3) and Teams desktop 26304 on testpc2 (OST Test 2, WebView2 CDP), with the keymaps from the 26304 bundles; written up in docs/spec/chat-list-and-header.md §5.1/§6 and docs/spec/messages-and-composer.md §20.
- AC #2: Teams 26304 has no Translate key. T opens the thread, and only where there is a reply chain (a threaded channel). Shift+Up / Down did nothing in either client, and Forward ▸ Multiple messages is a listbox (Up / Down move, Space picks). OST does the same. The AC's "T Translate" and "Shift+Up/Down extends a Forward selection" come from the keymap table and don't match what Teams does.
- AC #4: Teams' keyboard drag (dnd-kit) starts on Alt+Shift with or without Ctrl, so Ctrl+Alt+Shift+Up/Down works too. Dropping saves the order (folder reorder / move / remove), as dragging with the mouse does.
- qmlcachegen took more than 2 GB on ChatList.qml with the rows built in a binding, so they moved to desktop/qml/chat_nav.js (tested under Node).
- Live: --chat-keys-test passed with 0 failures on linuxlt and on testpc1 WSL as OST Test 3 (2026-12-09). On testpc1 it fails intermittently when the machine is slow (keyClick and Shortcut timing); a rerun passes.

- 2026-12-09: AC #2 was reworded to match Teams 26304 as measured. It said "T Translate" and "Shift+Up/Down extends a Forward selection", taken from the keymap table in the spec. Teams has no Translate key, T opens the thread, and Shift+Up/Down do nothing. (Coordinator's instruction.)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat list and messages take the keyboard as in Teams desktop.

Chat list (role tree, Teams' focus ring):
- Up / Down / Home / End and typeahead; the open row follows the focus after 200 ms (or only on Enter / Space with that setting).
- Left / Right fold and unfold, go to the parent, or reach the row's ···; Shift+F10 opens the row menu.
- Enter opens a row and focuses the message box; Space focuses the newest message.
- Ctrl+Enter and double-click pop a chat or channel out.
- Alt+Shift(+Ctrl)+Up / Down keyboard-drags a row with Teams' announcements and saves the order; Esc cancels.
- Snapshot-and-sort: a conversation picked under Unread or Unmuted stays listed until another is picked.

Messages:
- Tab or Space reaches the newest message; Up / Down / Home / End move between messages.
- A focused message shows its ring and hover bar; Enter / R go to its reactions, Esc goes back to the message and then to the list, Tab goes to the message box, Shift+F10 opens its menu.
- E, Del, P, S (toast with View), U, F, T (thread) and Q act on the focused message, each only where its menu item shows.
- Alt+Shift+R quotes the last message.

Tests: --chat-keys-test (harness; 0 failures on linuxlt and testpc1), desktop/tests/chat_nav.test.mjs, cargo/clippy/qmllint in CI.
See the notes for AC #2: Teams has no Translate key, and Shift+Up / Down do nothing in Teams.
<!-- SECTION:FINAL_SUMMARY:END -->
