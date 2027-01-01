---
id: TASK-1334
title: >-
  High contrast: drawn marks (a radio's dot, a selection bar, a slider's filled
  part) don't show on what is light under them
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T17:51:00Z'
updated_date: '2026-12-27T23:28:00Z'
labels:
  - accessibility
  - qml
  - bug
dependencies:
  - TASK-1305
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In High contrast what is under the pointer or picked is filled with the light blue #1AEBFF, which is also Theme.brand, and a primary button, a checked box and a slider's track are white, which is also Theme.brandFill. A mark drawn as a Rectangle in one of these colors can't be seen on them: 1.0 to 1, or 1.5 between the two. TASK-1305 does icons and texts only.

A search over the QML (2026-12-27, tools/lint/qml_ink.py turned on Rectangles) lists 129 Rectangles that may stay light on a light fill. These ten look like real ones. They were read in the code, on origin/main of that day, not seen in the running app and not measured:
- ContextlessDialog.qml:410 and 411, the ring and dot of the chosen place, light blue on light blue
- PlaylistPicker.qml:127, the bar of the picked list
- AddMembersDialog.qml:476, the line under a name while it is edited
- GroupPictureDialog.qml:170, the bar under the picked emoji category, with the pointer on it
- PeopleView.qml:364, a ticked box in the columns menu, with the pointer on its row
- CameraSettingsDialog.qml:135, the filled part of a slider, white on white
- CallsView.qml:1488, the filled part of the voicemail's slider, white on white
- ClipEffectPanels.qml:185, the filled part of a slider, white on white
- AudioRecapPlayer.qml:151, the played part, light blue on white
- ComposeBox.qml:2586, an upload's progress, light blue on white

The rest of the list has not been read one by one. Many in it look like no fault: a row's divider, a button's own hover fill on a lit row, bars that lie beside their row (OneDriveView.qml:547 and 582, PersonalCloudPicker.qml:125).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every Rectangle on the list is read; the real ones show at 3 to 1 or more on what lies under them in High contrast, the others are named in the notes with the reason
- [x] #2 QML tests measure it in the picture on at least a radio's dot, a selection bar and a slider, red before
- [ ] #3 Light and dark look as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the marks on the search's list, the ten named ones first
2. Take the colors from Theme.onFill on a row, and Teams' High contrast theme for sliders and progress bars
3. Measure a mark of each kind in the picture
4. The marks in the recaps and the calendar with those files' icons and texts
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1207): the ten marks of the description and the ones like them.
- On a lit row they turn black: a radio's dot and ring, the bar of what is picked, a tick box's edge, a missed call's dot, the line under a name while it is edited. The picked category of the emoji panel (its icon was light blue on light blue all the time) and of the group picture dialog (icon and bar, with the pointer on the tab) too.
- Sliders and progress bars have the colors of Teams 26334's High contrast theme: filled part and thumb light blue, a slider's rail white, a progress bar's track black. A slider's filled part has 1.5 to 1 on its rail, which is Teams'; the thumb on black shows the value. A progress bar's empty part can't be seen, which is Teams' as well (colorNeutralBackground6 is #000000). A video clip's bar was black on black altogether and has a white rail now.

Read and no fault:
- Bars beside their row, not on it: OneDriveView.qml:547 and 582, PersonalCloudPicker.qml:125, FileActions.qml:2380.
- A button's own hover fill and a divider on a lit row; badges and tiles with a text of their own; avatars, which have their own colors.
- The mixed mark in AssignRoomsDialog; the chosen one in the meeting options, the Outlook form and a channel's notifications, which the pointer doesn't light; BannerImageDialog's thumb; AdaptiveCard.qml:901; DatePickerField.qml:186.

#1: open: OutlookAcceptableTimes.qml:114 and the marks on lit rows in the calendar's and the recaps' files, which come with their icons and texts.
#2: done. tst_marks_in_high_contrast.qml measures in the picture a radio's dot, the bar of the picked playlist, the bar under an emoji tab, a slider's thumb and a progress bar, and by the color they ask for a radio's ring, a ticked box's edge and a slider's rail; red on the views as they were.
#3: open until the rest is in. Light and dark: this pull request's 106 changed QML files were compared with main's, with onFill, hc and pick read as light and dark take them. 97 are the same but for ids and the new row properties; in the other nine the changed lines were read and give the same colors.
Not looked at yet in the running app on a real screen.
<!-- SECTION:NOTES:END -->
