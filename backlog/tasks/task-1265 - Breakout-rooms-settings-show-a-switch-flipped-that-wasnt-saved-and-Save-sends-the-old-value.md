---
id: TASK-1265
title: >-
  Breakout rooms' settings show a switch flipped that wasn't saved, and Save
  sends the old value
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T03:43:00Z'
updated_date: '2026-12-27T03:45:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting's breakout rooms, Settings: flip a switch, go Back without saving, and open Settings again. The switch still shows the flip, but Save sends the stored value. The page's switch (Switch40, in BreakoutRoomsPane.qml and BreakoutSettingsDialog.qml) sets its own checked when clicked, which ends its binding to the stored value, so it no longer follows it. Other hand-made check controls flip their own checked the same way (ConfirmDialog, ContentCameraDialog, SmartReplyFeedback, TabConfigDialog, TeamActionDialog, TitleBar's pin box); where one of them is bound to a stored value on a page that can be opened again it has the same fault. One fix in how such a control is bound (it asks, the page changes the value) is better than one per page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Flip, Back, open again: the switch shows the stored value, and Save sends what is shown
- [ ] #2 Every hand-made switch or check control bound to a stored value is found (by file and name) and fixed the same way; the list is written down
- [ ] #3 A test per kind turns it, leaves and comes back, red without the fix
- [ ] #4 A lint rule (or qml_keyboard's) reports a control that assigns its own checked while a caller binds it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scan (2026-12-27, small-fixes agent and mine, by grep only, not yet checked by use): the breakout switch at BreakoutRoomsPane.qml:132 and BreakoutSettingsDialog.qml:80; also AdaptiveCard.qml:842, ConfirmDialog.qml:160, ContentCameraDialog.qml:609, SmartReplyFeedback.qml:93, TabConfigDialog.qml:417, TeamActionDialog.qml:125, TitleBar.qml:2568. It bites only where a caller binds the value and the page is shown again. Way to fix: the shared control emits toggled() and leaves checked to its caller (or binds again when shown). The list for criterion #2 says which of these nine really show a wrong value.
<!-- SECTION:NOTES:END -->
