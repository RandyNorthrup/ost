---
id: TASK-0765
title: Chat list row ··· buttons 24 x 24 at 4, as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-12T08:49:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams' More chat options / More team options button on a hovered row: 24 x 24 at y 4, 8 from the row's right edge (fui-Button, 1 px transparent border, radius 4).
OST: 24 x 23.3 at y 4.3 (ChatList.qml moreButton, teamMore).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Row ··· buttons are 24 x 24 at y 4, 8 from the row's end, as Teams 26334
<!-- AC:END -->
