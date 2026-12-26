---
id: TASK-0673
title: >-
  App details dialog as Teams: 900 x 720, screenshots carousel, AI stat tile,
  agent badge
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-11T23:55:00Z'
updated_date: '2026-12-26T05:42:00Z'
labels:
  - parity
  - desktop
  - store
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (Store > an app that isn't added, e.g. Jira): the dialog is 900 x 720 (radius 8, shadow 0 0 8 / 0 32 64), the header 'Jira' with the agent badge, publisher, Add (96 x 32) and Share; five stat tiles 100 wide (ratings, installs, 'Includes an agent and uses AI', Works in, Free); then the screenshots carousel (692 x 380 slides, Previous/Next 32 px, dots), then the description; the footer 'By using Jira, you agree to ...'.
OST: a smaller dialog (about 828 x 560) with four stat tiles, no carousel and no agent badge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The app details dialog has Teams' size, header (agent badge), stat tiles (including 'Includes an agent and uses AI' when the app has one) and screenshots carousel with Previous/Next and dots
- [ ] #2 Keyboard and screen-reader names match Teams (carousel buttons 'Previous', 'Next', 'Carousel navigation button N')
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: branch parked/task-0673-app-details (7 commits on 2026-12-11's main, tip 55ca1d130): the screenshots carousel (AppScreenshots.qml), the dialog's 900 x 720 size from the window, the agent badge and the AI stat tile, with app_details.rs reads; work in progress, not yet on main. It is carried over by hand onto a fresh branch from main.

State check 2026-12-26 (meetx, main babc5d5f7): nothing of it is on main (no AppScreenshots.qml, no carousel buttons or names, no 900 x 720 size); the work is only on the local branch parked/task-0673-app-details. No criterion is proven, so none is ticked. Missing: the work carried onto a fresh branch from main with its tests, then #2's names and #3's side-by-side checks against Teams desktop. Status stays In Progress (parked, still assigned).
<!-- SECTION:NOTES:END -->
