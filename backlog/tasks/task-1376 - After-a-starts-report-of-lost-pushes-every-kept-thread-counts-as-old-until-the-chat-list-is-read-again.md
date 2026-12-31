---
id: TASK-1376
title: >-
  After a start's report of lost pushes, every kept thread counts as old until
  the chat list is read again
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-28T02:43:00Z'
updated_date: '2026-12-31T10:31:00Z'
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
- [x] #1 Measured live over at least five starts: when the report comes after the start's chat list read, how long it takes until the list is read again, and how many opens in between read a thread that hadn't changed
- [x] #2 Decided from that and written down here: the list is read once more after such a report, or it stays as it is
- [ ] #3 If it is read once more: a start asks for the chat list at most twice, and an open after it takes an unchanged thread as kept (a test or a coverage flow counts both)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built in #1240, not merged yet.

#1, live on testpc2, 2026-12-28 05:27-05:58 UTC: ten starts (debug builds of #1240's branch and of main; eight as ost-test4, two as ost-test5). In all ten the report of lost pushes came after the start's chat list read, 0.5 to 2.9 s after it. In six of them the list was read again 5 to 70 s later, because group chats were being made just then. In the other four nobody changed a chat, and the list wasn't read again in the 65 s to 6 min they were watched. Two of those four had five chats opened: each of the ten first opens read a thread that hadn't changed.

#2, decided: the list is read once more after such a report. It costs one request in a start and saves one in the first open of every chat that didn't change. One read for a burst of reports, none while Teams has asked OST to wait, and the settings aren't read with it. The same after a break in the middle of a run.

#3, in #1240: the flow start-fresh counts two reads of the chat list in a start; chat_load counts them too, and that an open after the second read takes the thread as kept.

Built so far (#1240): the second read, #3's first half counted by start-fresh. Since 2026-12-31 an open of a group chat reads its thread once whatever is kept (TASK-0935's note of that day), so for now the second read saves no request in an open; the pins and the layout come from the kept thread sooner. #3's second half stays open until that read goes.
<!-- SECTION:NOTES:END -->
