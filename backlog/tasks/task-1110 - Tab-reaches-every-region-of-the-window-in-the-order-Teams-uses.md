---
id: TASK-1110
title: Tab reaches every region of the window, in the order Teams uses
status: In Progress
assignee:
  - '@claude-callbar'
created_date: '2026-12-24T16:09:00Z'
updated_date: '2026-12-25T19:38:00Z'
labels:
  - a11y
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the TASK-1097 keyboard walk (2026-12-24). In OST, Tab never leaves the app bar and title bar: at start it cycles Collapse app bar, Settings and more, Your profile, Chat (4 stops); with a chat open it adds one message row and an empty stop on the window root; in the calendar it adds the day header and one event. Search, the chat list, the list header, the conversation header, the rest of the messages, the compose box, the calendar toolbar and grid are never reached by Tab. Shift+Tab retraces the same loop. The expected order is Teams' walk of 2026-12-24 (testpc1, ost-test1; TASK-1097).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From start, Tab reaches Search, the app bar, the chat list (one stop, arrows inside), the list header and, with a chat open, the conversation header, the messages (one stop) and the compose box, in Teams' order of 2026-12-24 (TASK-1097)
- [ ] #2 Shift+Tab visits the same stops in reverse, and no Tab lands on an item without a name (the window root)
- [ ] #3 In the calendar, Tab reaches the toolbar, the grid and its events, in Teams' order
- [ ] #4 A test walks Tab and Shift+Tab from start, with a chat open and in the calendar, and fails if any region is missing or the order differs
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Task check 2026-12-25: status was To Do, but work is under way. Branch task-1110-tab-regions (3e2efafbd, 4 commits on main 3e65df624, not pushed yet): Tab from a message never drops the keyboard; a QML test of Tab in the compose box; the harness's --compose-tab-test. So In Progress. Nothing ticked. The PR comes after test-infra's Teams readings of 2026-12-25 (calorder2 19:55 UTC for #3, compose2 20:36 UTC for #1), which give Teams' order to test against.
<!-- SECTION:NOTES:END -->
