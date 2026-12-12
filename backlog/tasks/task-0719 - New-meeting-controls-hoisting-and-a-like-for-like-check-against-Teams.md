---
id: TASK-0719
title: 'New meeting controls: hoisting and a like-for-like check against Teams'
status: To Do
assignee: []
created_date: '2026-12-12T01:27:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Teams with New meeting controls on (Teams Labs NewMeetingControls, per-device opt-in), More's controls with hoistingBehaviour come onto the bar for the rest of the call once used: Captions, Rooms, RTT, Facilitator and the app sections when active, Timer and Whiteboard when clicked, Notes when clicked or badged (callingControlsSessionSettings, hoistControl + positionAsLastInGroup: in More's group, after More). OST never hoisted. Also compare the whole new-controls bar with Teams desktop (testpc1 26304, lab on; testpc2 26334): order and grouping, More's 3x3 grid and the list under it, sizes, icons.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Captions, Rooms, RTT and Facilitator come onto the bar after More once on, Timer and Notes once clicked, and stay for the call, as Teams
- [ ] #2 A pinned or unpinned control is not hoisted again; a new call starts with nothing hoisted
- [ ] #3 The new-controls bar, More grid and list match Teams desktop side by side (order, grouping, sizes, icons), differences fixed or recorded
- [ ] #4 Unit tests cover the hoisting order and which controls hoist
<!-- AC:END -->
