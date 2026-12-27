---
id: TASK-0940
title: >-
  Effects pane: the Frames thumbnails OST left empty; Teams' Snap and Maybelline
  filters documented (read-only, licensing is Randy's)
status: To Do
assignee: []
created_date: '2026-12-21T09:54:00Z'
updated_date: '2026-12-26T18:25:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-21 12:39 UTC (TASK-0721's BlurOnly side by side, Teams 26334.1703.5459.7547, ost-test2, testpc2): Teams' own pane showed the Filters accordion with None and the chips Frames, Styles, Snapchat and Maybelline, and an empty Frames grid. That is what OST showed at 09:51, when Teams' grid was full. Teams had just restarted, rejoined as an added device, and had its camera off ("Waiting for others to join..."). So the empty grid may be a loading or camera-off state in both apps, not an OST bug. Re-check AC #1's premise before building: compare both apps' Frames grid with the camera on, after the filters app has loaded, at the same moment.

Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 open (live first): no code change; this task's own 12-21 note says Teams also showed an empty Frames grid with its camera off, so whether OST's is a bug isn't settled. OST with a real camera on the laptop next to Teams desktop on testpc2, camera on, about 30 min. #2 open (live): the spec (call-and-meeting-window.md:1071) has the app ids only, no endpoint, SDK or terms; read-only look at Teams 26334 on a test PC, about 45 min. #3 holds today (no Snap or Maybelline loading code anywhere; VideoEffectsPane.qml:475 has Frames and Styles only); ticked when the task closes.

Task check 2026-12-25: To Do is the true status. Main has no code for this task: its commits there (8d74fe468, 9ea281a47) only change the backlog. #1's premise isn't settled yet (see the 12-21 note).

State check 2026-12-26 (main babc5d5f7): To Do is the true status, and nothing is ticked because nothing is proven. The description's 'Built so far' is groundwork from TASK-0139 (the Custom Filters app, the Frames and Styles chips, the quick filters), not work on these criteria. Missing: #1, a side by side with the camera on in both apps to settle whether OST's empty Frames grid is a bug (the 12-21 note), then the fix and its test; #2, the read-only look at how Teams 26334 loads the Snap and Maybelline filters; #3 waits for Randy's written OK: until it is recorded here, no Snap or Maybelline loading code is written.

- 2026-12-22, from Teams 26334's bundle (read offline; not yet confirmed live). Teams' own empty Frames grid comes from load order, not from policy or licence:
  - VideoEffectsGridWithCategoriesContainer keeps the selected category in useState. Its first value is the applied filter's category, else the first of the filter list's categories. It is only updated later when a filter app is applied.
  - The grid shows filters.filter(f => order.includes(cat) ? f.category === cat : !order.includes(f.category)), with order from ECS videoEffectsCategoriesOrder.
  - So when the pane opens before the filter list has loaded, the category stays undefined. The grid then shows only the filters outside the known categories: none, since Frames and Styles are in the order.
  - That fits the two sessions. At 09:51 Teams had been running a while and its grid was full. At 12:39 it had just been restarted with its policy cache cleared, and its grid was empty while the chips showed.
  - Neither licence nor meeting policy appears in that path. The only gates are the filter apps' availability and the category order.
- So AC #1's premise needs restating: Teams' empty grid is its own race, not something to match. OST's empty grid (09:51, WSL, no camera) needs its own diagnosis: open OST's pane after the filters have loaded, and read what OST's Custom Filters list holds there.
<!-- SECTION:NOTES:END -->
