---
id: TASK-0688
title: Settings Devices without a camera, and its device-button rows, as Teams
status: To Do
assignee: []
created_date: '2026-12-12T00:00:00Z'
updated_date: '2026-12-26T05:48:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams with no camera: Video settings shows Camera 'None' (disabled) and its rows disabled, with no preview box. Audio settings has 'Sync device buttons' (This lets you use all the buttons on your device. The Teams button will always work.) as one switch row.
OST shows a large black preview box with 'Preview' when no camera exists, and its 'Audio device button controls' row (with 'Transfer controls to this app') draws over the 'Sync audio device buttons when in use on this app' text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With no camera, Devices shows Teams' camera row and disabled settings and no preview box
- [ ] #2 The device-button rows match Teams' wording and layout without overlap
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-25 clean-up): branch parked/task-0688-devices in ~/coding/ost (12-11, 215 lines): the device rows by Teams' calling flag (26334 check), spaced as measured live, the older two device-button rows in Teams' wording, docs/spec/settings.md; its two oldest commits are TASK-0669's (that task is on main by other commits: leave them out). Missing: a rebase on main (SettingsView.qml 42 commits since), the no-camera state (#1: Teams' camera row, disabled settings, no preview) checked on a box without a camera, and the side-by-side check in Light, Dark and High contrast (#3). Start from the branch.

Task state (2026-12-26, calendar agent): no criterion is met on main. The work in the note above is only on the local branch parked/task-0688-devices: not rebased, not in a PR, none of it on origin/main. So nothing is ticked and the status stays To Do until that branch is taken up again. What's missing is listed in the note above.

2026-12-26 (calendar agent): the branch is now on the fork as parked/task-0688-devices at e8731325996b5378e5abca46016e45f29b7ca968, exactly as it was, not rebased. It stays parked: the work is real and what's missing is in the notes above.
<!-- SECTION:NOTES:END -->
