---
id: TASK-0763
title: 'High contrast: the chat list''s keyboard focus ring in #1AEBFF, as Teams 26334'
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

Teams' focus ring on a tree row (fui-TreeItemLayout outline, 2 px solid, offset 0, radius 4): Light #000000, Dark #FFFFFF, High contrast #1AEBFF.
OST: ChatList.qml ringColor = theme.pick("#000000", "#FFFFFF", "#FFFFFF"): white in High contrast.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The chat list's keyboard focus ring is #1AEBFF in High contrast (Light and Dark unchanged)
- [ ] #2 Compared with Teams desktop 26334 on testpc2 in High contrast
<!-- AC:END -->
