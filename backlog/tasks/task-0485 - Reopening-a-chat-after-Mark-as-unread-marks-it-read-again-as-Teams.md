---
id: TASK-0485
title: Reopening a chat after Mark as unread marks it read again, as Teams
status: In Progress
assignee:
  - '@claude-q17'
created_date: '2026-12-03T11:34:00Z'
updated_date: '2026-12-03T11:35:00Z'
labels:
  - bug
  - desktop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0457: after Mark as unread on a message, opening another chat and then this one again leaves it unread in OST (mark_current_read skips a message id it already marked). In Teams, opening the chat again marks it read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After Mark as unread, reopening the chat marks it read again (chat list bold/badge clears, read horizon updated)
- [ ] #2 A test covers the repeated mark-read after mark-unread
<!-- AC:END -->
