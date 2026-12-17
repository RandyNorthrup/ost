---
id: TASK-0612
title: >-
  Chat details pane as Teams: People, Pinned messages and Shared in the right
  pane
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-12T00:26:00Z'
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
- [x] #1 The chat details button opens Teams' right pane with People, Pinned messages and Shared, and toggles its label and icon
- [x] #2 People lists up to 7 with presence and See all; Pinned lists up to 10 and jumps to each
- [x] #3 Find in chat and the details pane share the slot as Teams' do
- [x] #4 Compared side by side with Teams desktop on testpc1/testpc2
- [x] #5 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: opening the info pane on pin (the chat details pane is TASK-0612)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. ChatDetailsPane "In this chat": People (7, See all), Pinned (10), Shared, Teams' empty cards; Teams' end-slot width.
2. Header button label/icon toggle; Find shares the slot.
3. Pinned banner See all and pin behaviour per the recheck (AC5).
4. Compare with Teams desktop on testpc2.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ChatDetailsPane measured on Teams web and compared with Teams desktop on testpc2 (OST Test 2): "In this chat", People (3) with See all, Teams' three empty cards; as wide as Teams' end slot (360/420/480/600 by window width, theme.endSlotWidth), Find in chat and Close 84/52 from the end.
- The header button toggles Open/Close chat details with PanelRightExpand/Contract; Find in chat replaces the pane and the pane replaces Find.
- Live: --chat-details-test on testpc1 WSL.

- AC5: Teams web (2026-12-09): pinning a message opens "In this chat"; with two pins the banner's ··· adds See all, which opens Pinned's own view (Back, Esc). OST does both (MessageHost.pinnedByMe, Conversation.pinnedSeeAll, ChatDetailsPane view "pinned"). Test pins were unpinned and the second test message deleted.

- Gold-polish audit against Teams desktop 26304 on testpc2 (2026-12-11): "In this chat", Pinned's heading and the empty cards' titles are NeutralForeground1 (#242424); the empty cards start 93 down in a 1:1 (9 higher) with their text centred beside the picture; the header keeps the details button, pressed, while the pane is open and drops the 1:1 Add people (also while Find is open), the call buttons closing up 64 before Find.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat details pane "In this chat" as Teams desktop.

Changes:
- ChatDetailsPane: People (7, See all), Pinned (10), Shared, Teams' empty cards, in Teams' end slot (360/420/480/600), sharing the place with Find; header button label and icon toggle.
- Pinning opens the pane; the pinned banner's See all opens Pinned's own view with Back.

Tests: harness --chat-details-test live on testpc1 WSL, compared with Teams desktop on testpc2 (PR #354).
<!-- SECTION:FINAL_SUMMARY:END -->
