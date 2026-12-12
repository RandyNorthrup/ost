---
id: TASK-0762
title: >-
  Chat list unread dot as Teams 26334: Dark #4F52B2, High contrast white, 15
  from the row's end
status: To Do
assignee: []
created_date: '2026-12-12T08:48:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams' unread dot (fui-Badge, 8 x 8, y 12 in a 32 row): Light #5B5FC7, Dark #4F52B2, High contrast #FFFFFF; its right edge 15.04 from the row's right edge (row 337.94 wide, dot at 314.9).
OST: theme.brand (#5B5FC7 / #7F85F5 / #1AEBFF); 12 from the row's right edge (x = width - 16 - 8 - 12).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The unread dot is #5B5FC7 Light, #4F52B2 Dark and #FFFFFF High contrast
- [ ] #2 Its right edge is 15 from the row's right edge, as Teams
- [ ] #3 Compared side by side with Teams desktop 26334 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
