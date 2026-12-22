---
id: TASK-0958
title: >-
  Chat: a suggested app's compose command opens only in the chat it was picked
  in
status: To Do
assignee: []
created_date: '2026-12-22T01:10:00Z'
labels:
  - chat
  - bug
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. ComposeBox.qml pendingOpen: after a suggested app finishes installing, its compose command opens in whatever chat is open then.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The command opens only in the chat (box) it was picked in, or not at all after a switch
- [ ] #2 Test with a switch during the install
<!-- AC:END -->
