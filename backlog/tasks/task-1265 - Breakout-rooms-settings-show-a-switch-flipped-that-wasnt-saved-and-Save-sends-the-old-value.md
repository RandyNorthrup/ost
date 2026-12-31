---
id: TASK-1265
title: >-
  Breakout rooms' settings show a switch flipped that wasn't saved, and Save
  sends the old value
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T03:43:00Z'
updated_date: '2026-12-28T08:53:00Z'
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
- [x] #2 Every hand-made switch or check control bound to a stored value is found (by file and name) and fixed the same way; the list is written down
- [x] #3 A test per kind turns it, leaves and comes back, red without the fix
- [x] #4 A lint rule (or qml_keyboard's) reports a control that assigns its own checked while a caller binds it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scan (2026-12-27, small-fixes agent and mine, by grep only, not yet checked by use): the breakout switch at BreakoutRoomsPane.qml:132 and BreakoutSettingsDialog.qml:80; also AdaptiveCard.qml:842, ConfirmDialog.qml:160, ContentCameraDialog.qml:609, SmartReplyFeedback.qml:93, TabConfigDialog.qml:417, TeamActionDialog.qml:125, TitleBar.qml:2568. It bites only where a caller binds the value and the page is shown again. Way to fix: the shared control emits toggled() and leaves checked to its caller (or binds again when shown). The list for criterion #2 says which of these nine really show a wrong value.

- 2026-12-27, all of desktop/qml searched, by eye and by the new lint (written by Gemini Neon, reviewed and corrected with Claude). A control that assigns its own checked or on while a caller binds it, on main: 24 places in 6 files, all fixed. BreakoutRoomsPane.qml and BreakoutSettingsDialog.qml (Switch40, three each), SmartReplyFeedback.qml (RoundCheck), AdaptiveCard.qml (Input.Toggle), TokenStoreCard.qml, SettingsView.qml (18 rows).
- ContentCameraDialog.qml: Don't show again was bound to nothing and kept its tick from Whiteboard to Document; it follows the type now.
- Left as they are, no wrong value: ConfirmDialog.qml, TabConfigDialog.qml, TeamActionDialog.qml and TitleBar.qml's status note. Nobody binds them, and each sets its value as it opens. RecapShareDialog.qml and CallsView.qml use Qt's own CheckBox and MenuItem, which keep a binding.
- Found beside it: two switches in Settings wrote their value and never moved until Settings was opened again (Automatically activate meeting room mode, Always ask where to save downloaded file). Fixed the same way; a test presses every switch in Settings that is kept on this device, twice.
- OdslBlock.qml binds ReasoningBlock's open, which a press ends. That stays: only the harness's see-more mode sets the value, before anything is pressed, for its picture.
- tools/lint/qml_checked_assign.py finds the 24 on main's files and none now; its baseline is empty.
- To look at: #1 in a real meeting.

Built so far (#1243): #2, #3 and #4, as described above, and the fix for #1. CI's build and tests and the Coverage run passed at 423e42fc70. Open: #1 looked at in a real meeting's breakout rooms.
<!-- SECTION:NOTES:END -->
