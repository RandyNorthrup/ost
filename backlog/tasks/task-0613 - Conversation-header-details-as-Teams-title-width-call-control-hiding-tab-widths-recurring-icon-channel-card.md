---
id: TASK-0613
title: >-
  Conversation header details as Teams: title width, call control hiding, tab
  widths, recurring icon, channel card
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/chat-list-and-header.md §7.2-§7.7):
- Title: fit-content, at most 80 % of the header without tabs.
- The call control is hidden when the user is blocked, for a bot without calling, in a write-locked thread, or when you're the only member.
- Header background colorNeutralBackground3 with a bottom border, no border while collaborative tabs show.
- Tab max width 15rem / 7rem by experience width.
- Meeting chats of a recurring series show the recurring icon beside the title.
- Channel: a channel card on title hover, the sensitivity label, and Join channel where you aren't a member.

Gap items: docs/parity/gaps-chat-messages.md §B1 (2), §B2 (1), §B3 (1), §B5 (1), §B6 (1).

Built so far: breakpoints, call controls, roster count, ··· menus (TASK-0046, TASK-0075, TASK-0081, TASK-0374); greyed call control with Teams' tooltip for external chats and over 20 members (Conversation.qml:1086-1089); the title is capped at 35 % (Conversation.qml:1609).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-chat-messages.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Title width follows Teams at each header width, measured side by side
- [ ] #2 The call control hides in Teams' four cases
- [ ] #3 Header colours, border and tab max widths match Teams
- [ ] #4 Recurring meeting chats show the recurring icon
- [ ] #5 Channel title hover shows Teams' card; sensitivity label and Join channel show where Teams shows them
- [ ] #6 The header's More chat options has Leave (group chats of 3+, replacing Remove chat history) and Manage notifications ▸ (group chats, replacing Mute), as the chat list's menu and Teams do
<!-- AC:END -->
