---
id: TASK-0599
title: >-
  Keyboard as Teams in the chat list and messages: message focus and letter
  keys, Alt+Shift+R, Ctrl+Enter and double-click pop-out, reordering keys
status: To Do
assignee: []
created_date: '2026-12-09T01:01:00Z'
updated_date: '2026-12-09T01:06:00Z'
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
- [ ] #1 Messages can be focused from the keyboard; focusing one shows its hover bar, Enter reaches the first reaction, Esc closes it, and the hidden More message options button opens the ··· menu
- [ ] #2 E, Del, P, S, U, F, T, R, Q act on the focused message as Teams does (each only where its menu item would show), and Shift+Up/Down extends a Forward selection
- [ ] #3 Alt+Shift+R starts a quoted reply to the last message
- [ ] #4 Chat list: Ctrl+Enter and double-click on a row open it in a new window; Ctrl+Alt+Shift+Up/Down moves an item in a Custom section and saves the order
- [ ] #5 The list doesn't re-sort under the selected item while it stays selected, as Teams' snapshot-and-sort
- [ ] #6 Checked key by key against Teams desktop on testpc1/testpc2, with a harness keys test
<!-- AC:END -->
