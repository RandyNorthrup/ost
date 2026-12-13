---
id: TASK-0772
title: 'Meeting chat pane compose box: Teams 26334''s gutters, top and height'
status: To Do
assignee: []
created_date: '2026-12-13T16:58:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane at 1008x712, Teams 26334's compose box (testpc2, 2026-12-12/13, screenshots meetx scratch shots/s9-teams-msg.png) spans x 663..993 (331 wide) with its top edge at y 603 and its bottom edge at 687 (a 2 px brand focus line at 685-686 while focused). OST's (shots/s14-ost-own.png, harness build) spans 661..994, its top hairline split across 604/605, its bottom at 686, so it is 2 px further left, 1 px further right, about 1.5 px lower at the top and 1 px shorter. The side gutter is the pane-only paneComposeGut (12). Teams' box sits 14-15 in. Read Teams' compose container (gutter, border, radius, padding, editor and toolbar rows, focused and unfocused) over CDP and match it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The meeting chat pane's compose box has Teams' left and right gutters, top and bottom edges and height at the same pane size, focused and unfocused
- [ ] #2 Its border, radius and focus line match Teams'
- [ ] #3 Side-by-side measurements in the notes
<!-- AC:END -->
