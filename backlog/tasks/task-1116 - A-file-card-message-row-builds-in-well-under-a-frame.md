---
id: TASK-1116
title: A file-card message row builds in well under a frame
status: To Do
assignee: []
created_date: '2026-12-24T18:29:00Z'
labels:
  - performance
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The row bench of TASK-0857 (winpc, release build, the real message delegate in a copy of Conversation, 20 rows per kind, 20 rounds with the order swapping, 10 order-balanced pairs) measured a message row with a file card at 4.27 ms to build, before any PressTap. A photo row took 6.6 ms, a plain one 2.4 ms. Scrolling fast makes about 3 new rows per frame: three file-card rows are 12.8 ms of a 60 Hz frame's 16.7 ms, so on a slower PC the row itself, not its buttons, is what makes scrolling a chat full of files stutter. This task makes the file-card row cheaper to build, measured with that same bench.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The row bench (TASK-0857's method: same tree layout, 20 rows, 20 rounds, 10 order-balanced pairs, on winpc's release build) is kept as a script in the tree and gives the file-card row's build time per row with its spread
- [ ] #2 A file-card row builds in at most half its 2026-12-24 time (4.27 ms on winpc), every pair of rounds below the old median
- [ ] #3 The file card still draws and behaves as before: its existing QML tests pass unchanged, and a before/after screenshot of a chat with file cards shows no difference
- [ ] #4 Plain, reaction and photo rows get no slower (their medians within the bench's own spread)
<!-- AC:END -->
