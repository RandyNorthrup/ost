---
id: TASK-0405
title: >-
  Quick views and messages as Teams: Mentions rows and unread state, row dates,
  Saved pictures, message menu order, group read receipts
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
- [ ] #1 C-12: The Mentions quick view shows Teams' rows (chat name with its picture, the sender's picture and 'Sender: text' over two lines, Save and ··· on the row), Teams' items and unread state (dot, bold, the Mentions row's count) and its empty-pane illustration, checked side by side
- [ ] #2 C-13: Quick view rows (Mentions, Followed threads) date anything before today as Teams does (month/day), checked side by side
- [ ] #3 C-14: Saved rows for group chats show the chat's merged picture, as the chat list and Teams do, checked side by side
- [ ] #4 C-15: A message's and a post's ··· menu list Share to Outlook before Mark as unread, as Teams desktop does, checked side by side
- [ ] #5 C-16: A group chat's read receipt on your newest message (Sent / Seen by everyone) matches Teams' for the same message, checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: MentionsView.qml (sender rows, filters, keyboard), QuickListView.qml (Followed threads and Saved in Teams' row layout with the chat picture and 'Sender: text'), Saved / Remind me / Ask Copilot in the message menu (TASK-0363, 0373; MessageHost.qml, order measured on Teams on the web), read receipts (Conversation.qml statusIcon, api::messages::apply_seen).
<!-- SECTION:NOTES:END -->
