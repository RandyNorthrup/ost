---
id: TASK-0944
title: >-
  Trouter: connect alongside the chat list's load, not after it, so live updates
  come sooner than Teams'
status: To Do
assignee: []
created_date: '2026-12-21T14:10:00Z'
labels:
  - desktop
  - chat
  - calls
  - performance
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both of OST's Trouter paths (socket.io on main, v4/c since TASK-0823) start only after the window's backend has shown the chat list ("chat list shown"), so live updates (pushes, call callbacks) wait for the list. In the TASK-0823 live check (2026-12-21) the socket opened 0.62-1.00 s (v4/c) and the endpoint was registered and listening 1.47-1.99 s after "chat list shown"; Teams desktop 26334 sends its check request 184 ms before its v4/c socket opens (chat list agent's capture, 2026-12-15). Start Trouter's check and connect alongside the chat list's load instead of after it, so OST is listening earlier than it is now, and earlier than Teams where it can be (the coordinator's "better than Teams" goal). Picked up after #833 (TASK-0823) merges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Trouter's check request and v4/c connect start alongside the chat list's load, not after it, and nothing that needs the chat list (its kept state, the chat sync after a message loss) runs before it's ready
- [ ] #2 Time from OST's start to registered and listening is measured live against main and against Teams desktop's 184 ms check-to-socket, and is no slower on any leg
- [ ] #3 Pushes that arrive before the chat list is ready are applied once it is, not lost (checked live: a message sent in the first seconds of a start shows)
<!-- AC:END -->
