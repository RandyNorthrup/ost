---
id: TASK-1376
title: >-
  After a start's report of lost pushes, every kept thread counts as old until
  the chat list is read again
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-28T02:43:00Z'
labels:
  - performance
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST keeps a chat's thread (members, pins, tabs, meeting, picture) and takes it as kept on the chat's next open while the chat list's row gives the same stamp and no push was lost since the list was read (TASK-0935). The push service's first connection of a run reports lost pushes, as it does after a break. When that report comes after the start's list read, nothing kept is trusted any more until something else has the list read again: each chat opened until then reads its thread, though it hasn't changed. How often that happens after a real start, and how long it lasts, isn't known: the coverage flow chat_load has to push a change to get the list read again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured live over at least five starts: when the report comes after the start's chat list read, how long it takes until the list is read again, and how many opens in between read a thread that hadn't changed
- [ ] #2 Decided from that and written down here: the list is read once more after such a report, or it stays as it is
- [ ] #3 If it is read once more: a start asks for the chat list at most twice, and an open after it takes an unchanged thread as kept (a test or a coverage flow counts both)
<!-- AC:END -->
