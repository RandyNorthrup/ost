---
id: TASK-0884
title: >-
  Branded meeting: Teams' Dark and High contrast pre-join, the branded lobby and
  the footer's info icon, as Teams
status: To Do
assignee: []
created_date: '2026-12-18T16:48:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0780 made OST's pre-join draw a meeting's Teams Premium theme, checked live against Teams in Light, with the Dark shades computed by Teams' own recipe. Still unread from Teams:
- its Dark branded pre-join (the background gradient's colour over the dark picture: the light one is rgb(240, 240, 240) to clear at 70%, and OST draws none in Dark yet), and whether its Dark colours are the shades OST computes;
- its High contrast branded pre-join (OST keeps Teams' own colours and no picture there);
- the branded lobby ("Hi, <name>. Someone will let you in shortly." over the theme);
- the info icon after "Need help?" in the branded pre-join's footer, which OST doesn't draw.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26304's branded pre-join in Dark and High contrast and its branded lobby are recorded live: background layers, colours, logo, and the footer's info icon and what it opens
- [ ] #2 OST's branded pre-join in Dark and High contrast and its branded lobby match Teams side by side at 1184 and 1008 wide
- [ ] #3 A meeting without a theme still shows OST's unthemed pre-join and lobby as before
<!-- AC:END -->
