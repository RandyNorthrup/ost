---
id: TASK-0593
title: 'Quick views check: group chat Seen by everyone (C-16) fails on main'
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
`--quick-views-check` (desktop/qml/QuickViewsTest.qml, TASK-0405) fails one step on main e6cb2c8d, run on linuxlt as OST Test 3 (profile test3) on 2026-12-08: "Release planning: your newest message is Sent, not Seen by everyone (C-16)". The check expects a group chat where a member shares no read horizon to show your newest message as Sent; OST shows it Seen by everyone. Found while checking TASK-0589 (the same failure on its branches); not caused by it.

Built so far: TASK-0405 built the group Seen rule (git 2a56651f). Unknown yet whether the test data changed (a member now shares read receipts) or OST's rule is wrong: compare with Teams desktop on testpc2 for the same chat.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is known: test data drift or OST's group read-receipt rule
- [ ] #2 --quick-views-check passes as OST Test 3 on linuxlt, or its C-16 step uses a chat whose expected state matches Teams desktop
<!-- AC:END -->
