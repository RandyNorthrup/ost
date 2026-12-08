---
id: TASK-0594
title: 'Keys check: Ctrl+Alt+U doesn''t show unread chats in the harness run'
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
`--keys-test` (desktop/qml/KeysTest.qml) fails one step on main e6cb2c8d, run on linuxlt as OST Test 3 on 2026-12-08: "Ctrl+Alt+U shows unread" (the chat list's chip filter isn't "unread" after the key). Also seen on TASK-0589's harness branch (PR #309 report) before and after its change, so not caused by it.

Built so far: the shortcut is part of TASK-0183's keyboard shortcuts (git 387b2d43). Unknown whether Ctrl+Alt+U no longer reaches the chat list (focus in the harness run) or the shortcut changed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause is known (shortcut handling, focus in the harness run, or a changed shortcut) and Teams desktop's behavior for Ctrl+Alt+U is checked on testpc2
- [x] #2 --keys-test passes on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compare Teams desktop (testpc2) Ctrl+Alt+U and Ctrl+Alt+Z.
2. Fix the keys check (it read the old chipFilter, not the pill state) and any shortcut fault found.
3. --keys-test on linuxlt.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop on testpc2 (OST Test 2, UIA): Ctrl+Alt+U toggles the Unread pill on and off, on top of a category pill (Channels stayed on); Ctrl+Alt+Z clears every pill. OST's shortcut does the same (setChip("unread") toggles unreadOn).
- Cause: the keys check read ChatList.chipFilter, a legacy setter the shortcut no longer touches since TASK-0403 split the pills into Unread plus one category. Its Ctrl+Alt+Z step passed only because chipFilter was always "".
- Found with it: Main.qml bound Ctrl+Alt+Z twice with always-on Shortcuts, so Qt treated it as ambiguous and Clear all filters never ran. One binding kept (the one that also opens Chat); desktop/tests/qml_shortcuts.test.mjs fails on a key bound twice (red on main).
- linuxlt, test3: --keys-test 0 failures.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cause: the keys check read ChatList.chipFilter, which the Unread pill no longer sets (TASK-0403). The shortcut itself works as in Teams desktop (testpc2: Ctrl+Alt+U toggles Unread on top of a category, Ctrl+Alt+Z clears all).

Fix: the check reads unreadOn and category. That exposed a real bug: Ctrl+Alt+Z was bound twice in Main.qml, so Qt found it ambiguous and Clear all filters never ran; now bound once, and desktop/tests/qml_shortcuts.test.mjs fails on any key bound twice by always-on Shortcuts.

Live: linuxlt, OST Test 3, --keys-test: 0 failures (Ctrl+Alt+U shows unread, Ctrl+Alt+Z clears filters).
<!-- SECTION:FINAL_SUMMARY:END -->
