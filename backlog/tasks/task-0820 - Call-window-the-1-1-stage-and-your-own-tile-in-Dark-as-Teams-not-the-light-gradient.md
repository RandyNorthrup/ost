---
id: TASK-0820
title: >-
  Call window: the 1:1 stage and your own tile in Dark as Teams, not the light
  gradient
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-15T05:39:00Z'
labels:
  - calls
  - theme
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In OST's 1:1 call window in Dark (new meeting controls; the TASK-0622 hold run of 2026-12-15 05:20 UTC, OST Test 1 calling Teams 26334 as OST Test 2), the stage keeps Teams' light 1:1 gradient (#F2F1F8 to #EEF6F6, CallWindow.qml's oneToOne Gradient) and your own tile its light one (#F6EEF2 to #EEF0F8, in CallWindow.qml and CompactCallWindow.qml): theme.hc() swaps them only for High contrast. The stage text that follows the theme ("On hold 00:02", white in Dark) is then nearly unreadable. Measure Teams 26334's 1:1 stage and self tile in Dark and match them, keeping Light and High contrast as they are.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's 1:1 stage and self-tile backgrounds in Dark are measured on testpc2 in a coordinator slot and recorded in docs/spec/call-and-meeting-window.md
- [ ] #2 OST's 1:1 stage and self tile (CallWindow and CompactCallWindow) match them in Dark; Light and High contrast are unchanged
- [ ] #3 The held call's "On hold" and the stage's other text read on the Dark stage, checked live in all three themes
<!-- AC:END -->
