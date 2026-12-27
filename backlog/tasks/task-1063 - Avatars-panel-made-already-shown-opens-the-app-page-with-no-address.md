---
id: TASK-1063
title: Avatars panel made already shown opens the app page with no address
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-24T05:23:00Z'
updated_date: '2026-12-26T23:41:00Z'
labels:
  - shell
  - video
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
AvatarPanel.qml sets its app page address (the avatar and background chosen) only in the page Loader's onActiveChanged. A panel made already shown, with the Avatars app's address known, has its Loader active from the start, which onActiveChanged doesn't see, so the page opens with an empty address. Found while testing AvatarPanel for qmllint (step 3e-2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A panel made already shown frames the app page for the chosen avatar and background, as one shown later does
- [x] #2 A QML test makes the panel shown and shown later; red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-24, branch avatar-panel-shown (from main 236895701), ca408dc08: the page Loader sets its address on completion too (Component.onCompleted when active), so a panel made shown frames the chosen avatar and background.
- tst_avatar_panel_shown.qml: made shown and shown later, both frame https://example.invalid/avatars?uiOnly=true&avatarId=&backgroundId=bg1; red drill: without the onCompleted line the made-shown test fails (empty address), the other passes. qmllint on the file: 0 above the baseline.

State check 2026-12-26 (main 169e81628): on main through b49e0f106. #1 and #2: desktop/tests/tst_avatar_panel_shown.qml makes the panel shown and shown later, and both frame the app page for the chosen avatar and background (AvatarPanel.qml's Component.onCompleted); its red drill is above. Nothing is open.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An avatar panel made already shown frames the app page for the chosen avatar and background, as one shown later does. tst_avatar_panel_shown.qml covers both; without the fix the made-shown case fails.
<!-- SECTION:FINAL_SUMMARY:END -->
