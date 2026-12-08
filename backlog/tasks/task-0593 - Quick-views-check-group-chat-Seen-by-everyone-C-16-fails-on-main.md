---
id: TASK-0593
title: 'Quick views check: group chat Seen by everyone (C-16) fails on main'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-08T17:20:00Z'
updated_date: '2026-12-08T20:53:00Z'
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
- [x] #1 The cause is known: test data drift or OST's group read-receipt rule
- [x] #2 --quick-views-check passes as OST Test 3 on linuxlt, or its C-16 step uses a chat whose expected state matches Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Open Release planning in Teams as OST Test 3 and read its receipt.
2. If Teams agrees with OST, make the C-16 step check the receipt against the chat's Read by list instead of fixed data.
3. --quick-views-check on linuxlt as test3.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams web as OST Test 3 (headless Chrome on linuxlt, 2026-12-08): Release planning's newest message from OST Test 3 (11/25 9:11 AM, the release notes PDF) shows "Seen by everyone", as OST does. The chat now has a read horizon for every member, so the check's fixed "Sent" was stale test data; OST's group rule (TASK-0405, unit tested in messages_net_tests) is right.
- C-16 now loads the message's Read by list (loadMessageReaders) and expects Seen by everyone exactly when it lists every other member, so it holds as members read on.
- linuxlt, test3: --quick-views-check 0 failures ("read by 2 of 2", Seen by everyone).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cause: test data drift. When TASK-0405 wrote C-16, a Release planning member had no read horizon (so Teams and OST said Sent). Now every member has one, and Teams web as OST Test 3 shows the newest message "Seen by everyone", as OST does.

Fix: QuickViewsTest's C-16 step checks the receipt against the chat's Read by list (Seen by everyone exactly when every other member read it), not against a fixed state.

Live: linuxlt, OST Test 3, --quick-views-check: 0 failures.
<!-- SECTION:FINAL_SUMMARY:END -->
