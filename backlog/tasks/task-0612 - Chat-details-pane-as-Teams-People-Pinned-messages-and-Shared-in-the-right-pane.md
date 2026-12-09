---
id: TASK-0612
title: >-
  Chat details pane as Teams: People, Pinned messages and Shared in the right
  pane
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/chat-list-and-header.md §7.4; docs/parity/chat.md §9):
- "Open chat details" / "Close chat details" (PanelRightExpand / PanelRightContract icon; Alt+P "In this chat" in ··· below 640) opens a right-side pane: People (up to 7 with presence, See all), Pinned messages (up to 10), Shared.

Gap items: docs/parity/gaps-chat-messages.md §B8 Chat details pane. The Shared tab itself is the chat Shared tab task.

Built so far: the header button with Teams' label (desktop/qml/Conversation.qml:2429-2441) opens the roster flyout (Conversation.qml:5730-5750); the pinned banner (Conversation.qml:6353); Find in chat as a right pane (FindPane.qml).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The chat details button opens Teams' right pane with People, Pinned messages and Shared, and toggles its label and icon
- [ ] #2 People lists up to 7 with presence and See all; Pinned lists up to 10 and jumps to each
- [ ] #3 Find in chat and the details pane share the slot as Teams' do
- [ ] #4 Compared side by side with Teams desktop on testpc1/testpc2
- [ ] #5 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: opening the info pane on pin (the chat details pane is TASK-0612)
<!-- AC:END -->
