---
id: TASK-0820
title: >-
  Call window: the 1:1 stage and your own tile in Dark as Teams, not the light
  gradient
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-15T05:39:00Z'
updated_date: '2026-12-26T03:27:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 open (live): the spec has no 1:1 Dark stage or self-tile colours; testpc2 (Teams 26334, Dark), a 1:1 between OST Test 1 and OST Test 2, colours read over CDP, about 30 min. #2 not built: CallWindow.qml:4047-4048 and 5206-5207 and CompactCallWindow.qml:288-289 still use theme.hc(light, "#000000"), with no Dark value. #3 open (live, after #2): a held 1:1 in all three themes, same accounts, about 20 min.

Teams 26334 1:1 call, testpc2 in Dark (cb1226r leg C, 2026-12-26 02:29 UTC, call window 1073 x 673, C-stage2.json): calling-screen-background rgb(31, 31, 31) (#1F1F1F) flat over the whole window; title bar rgb(10, 10, 10); the bar (ubar-toolbar-wrapper) rgb(41, 41, 41); the remote tile (84% of the window) and the self tile (241 x 133, rgb(31, 31, 31)) each carry Teams' soft radial glows at alpha .1 (e.g. rgba(138, 202, 255, .1), rgba(209, 79, 77, .1), rgba(120, 196, 187, .1), rgba(0, 0, 0, .1)), all colours in OST's dark tile palette. Light on testpc1 at the same time (C-stage1.json, 1008 x 712): calling-screen-background rgb(245, 245, 245) flat, glows at alpha .08. OST's 1:1 stage (CallWindow.qml, the stage's Gradient oneToOne) is #F2F1F8 → #EEF6F6 via theme.hc(), so it stays light in Dark; Teams' stage is flat #1F1F1F there. Not yet in docs/spec (#1). The held call's look wasn't read: Teams 26334 offered no Hold through the kit's old path (the Hold button is on the bar, hold-button).

Built so far (#1015): branch task-0820-dark-stage at fb4ad7af1 (on main e470f7df7): the Dark 1:1 stage and your tile flat #1F1F1F with the glows (none under their video or shared screen), TileGlow.qml shared with MeetingTile, spec §8.2c, changelog; #1 and #2 ticked there with their evidence, #3 open.
<!-- SECTION:NOTES:END -->
