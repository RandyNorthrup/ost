---
id: TASK-0993
title: URGENT! is drawn over the schedule line in the compose box
status: To Do
assignee: []
created_date: '2026-12-22T14:57:00Z'
labels:
  - compose
  - main
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With a delivery option (Important/Urgent) and a scheduled time both set, the compose box draws the URGENT!/IMPORTANT! header (y 3) and the "Select Send to deliver on ... at ..." line (y 5) in the same 26 px header row, one over the other (0.6.2 live check C4, testpc1 1000x720: c4-a-sched2.png). Old: the same code in 0.5.0 to 0.6.2 (ComposeBox headerH and the two header items).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With Urgent (or Important) and a schedule set, both lines show, neither over the other, in the order and spacing Teams 26334 uses (from its bundle or measured)
- [ ] #2 The box height grows by the second line, and the editor, quote and cards move down with it
- [ ] #3 A QML test fails if the two lines overlap, with its red drill
<!-- AC:END -->
