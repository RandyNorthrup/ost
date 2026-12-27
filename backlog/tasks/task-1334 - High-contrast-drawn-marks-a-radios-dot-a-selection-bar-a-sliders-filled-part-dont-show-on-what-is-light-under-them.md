---
id: TASK-1334
title: >-
  High contrast: drawn marks (a radio's dot, a selection bar, a slider's filled
  part) don't show on what is light under them
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T17:51:00Z'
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
- [ ] #2 QML tests measure it in the picture on at least a radio's dot, a selection bar and a slider, red before
- [ ] #3 Light and dark look as before
<!-- AC:END -->
