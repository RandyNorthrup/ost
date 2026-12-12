---
id: TASK-0672
title: >-
  High contrast: search suggestion text invisible; results tab pills without
  borders
status: To Do
assignee: []
created_date: '2026-12-11T23:55:00Z'
labels:
  - parity
  - desktop
  - search
  - accessibility
  - polish
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
In High contrast, OST's typed search suggestions (Ctrl+E, type 'OST') draw only the avatars and icons: every row's name, the match and the sub-line are invisible, and the 'Recent messages' rows are blank. Teams draws them white (#FFFFFF) with the match bold, the selected row in #1AEBFF. On the results page Teams' tab pills have a 1 px white border (All: #1AEBFF fill, black text); OST's have none.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In High contrast every suggestion row's text (name, match, sub-line, group headers) is visible in Teams' colours
- [ ] #2 The results page's tab pills and filter buttons have Teams' High contrast borders and selected fill
- [ ] #3 Checked side by side with Teams desktop in High contrast
<!-- AC:END -->
