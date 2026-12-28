---
id: TASK-0859
title: >-
  Dialog scrims dim at Teams' 50% in High contrast: 92 dialogs use a fixed 40%
  black
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-17T03:59:00Z'
updated_date: '2026-12-27T03:49:00Z'
labels:
  - overlap
  - translucency
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The overlap scan's translucency sweep (test-infra, 2026-12-17, linuxlt, OST as ost-test1) found the Leave chat dialog's scrim at 40% black in High contrast. Teams dims behind a dialog with Fluent's colorBackgroundOverlay: 40% black in Light and 50% in High contrast (TASK-0806, desktop/tests/dialog_overlay.test.mjs).

Built so far: TASK-0806 and TASK-0612 put 35 of the 127 Overlay.modal scrims on theme.hc("#66000000", "#80000000") or pick(0.4, 0.5). The other 92 use a colour that ignores the theme, so High contrast gets 40%. Examples: LeaveChatDialog, PauseNotificationsDialog, WebAuthDialog, RenameMyselfDialog, RecordingConsent, MeetingFileShareDialog, ContentCameraDialog, RingOthersDialog; MeetingForm and CalendarView have 8 each, FileActions 6. Odd ones to check against Teams: ShareContactDialog's scrim is transparent; RoleChangeDialog dims with #252424 at 75%; PreJoin uses 40/60/80%.

Dialog_overlay.test.mjs only checks the theme.hc() spellings, so it misses these.

Dark: Fluent's webDarkTheme uses 50%. Teams 26304's own dialog backdrop is read in Light, Dark and HC by the test-infra agent's 07:25 UTC session on testpc2; the numbers go in this task's notes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every dialog's Overlay.modal dims at Teams' alpha for the theme: 40% black in Light and 50% in High contrast, and in Dark as Teams 26304 measures (this task's notes)
- [ ] #2 desktop/tests/dialog_overlay.test.mjs checks every Overlay.modal, whatever its spelling. A colour that ignores the theme fails unless it's listed with the Teams measurement it matches
- [ ] #3 The overlap scan's translucency sweep in High contrast (tools/testinfra/overlap/translucency-sweep.sh) reports no dialog scrim off Teams' alpha (overlap_check.mjs SCRIM)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-17 07:25-07:36 UTC, test-infra over CDP on testpc2, Teams 26334: the dialog backdrop (fui-DialogSurface__backdrop) is rgba(0,0,0,0.4) in Light, rgba(0,0,0,0.5) in Dark and rgba(0,0,0,0.5) in High contrast. So Dark is 50% too: OST's fixed 40% scrims are off in Dark as well as HC.
- The overlap scan's SCRIM (overlap_check.mjs) now holds Light 0.4, Dark 0.5, HC 0.5 from that read.

State check 2026-12-26 (shell, against origin/main babc5d5f7): To Do stays, nothing ticked: on main 81 of the 127 Overlay.modal scrims are still a fixed Qt.rgba(0, 0, 0, 0.4) (Dark and High contrast want 50 %), and desktop/tests/dialog_overlay.test.mjs (TASK-0806's) refuses only an opaque black, not a colour that ignores the theme. The part done is other tasks' (TASK-0806, TASK-0612), as the line above says.

Built so far (#1104): Theme.dialogScrim holds Teams 26334's backdrop (black at 40 % in Light, 50 % in Dark and High contrast, the 07:25 read above), and all 103 Overlay.modal scrims that had a fixed or partly themed colour use it. desktop/tests/dialog_overlay.test.mjs reads every Overlay.modal however it's spelled and fails one that isn't Theme.dialogScrim unless listed; tst_dialog_scrim.qml reads the dimming off the picture in each theme, over a theme change and with two dialogs stacked (cloud run at 21cfca071: green; drills Theme at 40 % everywhere, ConfirmDialog fixed, LeaveChatDialog transparent each red at its own line). Still open: #1, the scrims left as they are: OPEN in the test (ShareContactDialog and AddPeopleDialog transparent, RoleChangeDialog and PersonalCloudPicker 75 % #252424, PreJoin 40/60/80 %, CreateTeamDialog's discard question 20 %, CloudPicker's New folder), unmeasured on Teams in each theme, and the files in other hands (MeetingForm, CalendarView, MeetingOptionsDialog, Main.qml, TASK-0831's UnsavedChangesDialog), still a fixed 40 %; #2, the OPEN ones are listed without a Teams measurement, which the criterion asks for; #3, the translucency sweep in High contrast hasn't been run since.
<!-- SECTION:NOTES:END -->
