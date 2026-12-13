---
id: TASK-0769
title: >-
  System message rows at Teams desktop's x: the icon 7 and the text 41 into the
  row (OST is 5 px left)
status: To Do
assignee: []
created_date: '2026-12-13T16:12:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen while checking TASK-0706 (2026-12-12, testpc2, Teams desktop 26334 at a 1600 x 852 page, OST as test2 at the same size, chat "OST Test 3").

Teams draws a system message (ChatControlMessage, data-tid chat-pane-item) as a 30 px row:
- the row starts at x 522;
- its 20 px icon is 7 in (529), y +8.2;
- its text starts 41 in (563), y +10.2.

OST's event rows put the icon at 524 and the text at 558: 5 px left of Teams', for every event row (member added, renamed, call, recording, Show hidden chat history...). The text lands 5 px left of the message column that Teams lines it up with (the author line's x).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every system message row (calls, members, renames, recordings, hidden history...) puts its icon and text where Teams desktop does, within 1 px, checked live against Teams on testpc2
- [ ] #2 Compared side by side in Light, Dark and High contrast
<!-- AC:END -->
