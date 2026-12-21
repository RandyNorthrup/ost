---
id: TASK-0940
title: >-
  Effects pane: the Frames thumbnails OST left empty; Teams' Snap and Maybelline
  filters documented (read-only, licensing is Randy's)
status: To Do
assignee: []
created_date: '2026-12-21T09:54:00Z'
updated_date: '2026-12-21T09:55:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen side by side on 2026-12-21 (TASK-0721 s52, Teams 26334.1703.5459.7547, ost-test2, testpc2):
- **Pane:** Teams' Filters accordion showed None, the chips Frames, Styles, Snapchat and Maybelline, and a grid of Frames thumbnails (Animated golden spark, Animated purple gradient, ...). OST's pane, in testpc2's WSL with no camera, showed None, the chips Frames and Styles, and no thumbnails, although its quick filters had loaded (3). Frames are Microsoft's own Custom Filters app, so they're in scope.
- **Pre-join quick picker:** Teams showed Cat on Head by Snap, Basic by Snap and Sweet. OST's quick filters are Sweet, Animated purple gradient and Blue waves.

The Snapchat and Maybelline filters are third-party content that Teams loads under Microsoft's own agreements with those companies. OST can't load or ship them on parity grounds alone; whether it may is a licensing decision for Randy (coordinator, 2026-12-21). TASK-0139 already left them out. This task only documents how Teams gets them. Built so far: the Custom Filters app, the Frames and Styles chips and the quick filters (TASK-0139).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Fix the empty Frames thumbnails in OST's pane (Microsoft's Custom Filters): find why they didn't show in s52, fix it, add a test, and check side by side with Teams desktop
- [ ] #2 Document, read-only, exactly how Teams 26334 gets the Snap and Maybelline filters: the endpoint, the SDK, and any terms it shows. Record it as a finding in the task and the spec
- [ ] #3 Add no Snap or Maybelline loading code without Randy's written OK, recorded in this task
<!-- AC:END -->
