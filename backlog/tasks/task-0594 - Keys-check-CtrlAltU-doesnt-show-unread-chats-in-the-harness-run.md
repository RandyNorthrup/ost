---
id: TASK-0594
title: 'Keys check: Ctrl+Alt+U doesn''t show unread chats in the harness run'
status: To Do
assignee: []
created_date: '2026-12-08T17:20:00Z'
labels:
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`--keys-test` (desktop/qml/KeysTest.qml) fails one step on main e6cb2c8d, run on linuxlt as OST Test 3 on 2026-12-08: "Ctrl+Alt+U shows unread" (the chat list's chip filter isn't "unread" after the key). Also seen on TASK-0589's harness branch (PR #309 report) before and after its change, so not caused by it.

Built so far: the shortcut is part of TASK-0183's keyboard shortcuts (git 387b2d43). Unknown whether Ctrl+Alt+U no longer reaches the chat list (focus in the harness run) or the shortcut changed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is known (shortcut handling, focus in the harness run, or a changed shortcut) and Teams desktop's behavior for Ctrl+Alt+U is checked on testpc2
- [ ] #2 --keys-test passes on linuxlt
<!-- AC:END -->
