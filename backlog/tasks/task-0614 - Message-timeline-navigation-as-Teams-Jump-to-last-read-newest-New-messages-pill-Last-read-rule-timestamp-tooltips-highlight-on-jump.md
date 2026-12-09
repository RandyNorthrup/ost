---
id: TASK-0614
title: >-
  Message timeline navigation as Teams: Jump to last read / newest, New messages
  pill, Last read rule, timestamp tooltips, highlight on jump
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/messages-and-composer.md §1, §4, §5):
- Floating buttons: "Jump to last read" while the divider is off-screen, "Jump to newest", a "New messages" pill with a count, "Recent".
- "Last read" shows whenever the horizon is non-zero: above the oldest newer message from someone else (own when bookmarked), role=heading, including above the oldest loaded message.
- Timestamp tooltip / aria: "Today at 10:32 AM", "Yesterday at …", "November 6, 2025 10:32 AM".
- A deep-linked or jumped-to message (quote click, pinned banner, search) is highlighted for 4 s.
- Synthetic rows: the retention notice and "You won't see messages that were sent before you joined the chat."

Gap items: docs/parity/gaps-chat-messages.md §C1 (2), §C3 (4).

Built so far: jumpToMessage (Conversation.qml:1102-1106) used by quotes, the pinned banner and Find; Ctrl+J jumps to newest; the Last read line (Conversation.qml:1376-1386); day dividers and Teams' relative stamps (TASK-0450/0451).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Jump to last read, Jump to newest and the New messages pill appear and act as Teams'
- [ ] #2 Last read follows Teams' rule including above the oldest loaded message, as a heading
- [ ] #3 Message times have Teams' tooltip and accessible text
- [ ] #4 A jumped-to message is highlighted for 4 s
- [ ] #5 The retention and joined-later rows show where Teams shows them
- [ ] #6 Compared side by side with Teams desktop
<!-- AC:END -->
