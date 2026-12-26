---
id: TASK-1207
title: A switch or check box inside a clickable row acts on one click twice
status: To Do
assignee: []
created_date: '2026-12-26T10:30:00Z'
labels:
  - desktop
  - bug
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A click on a switch or a check box that sits inside a row with its own TapHandler acts twice. Qt 6 delivers one click to every TapHandler under the point when the inner one keeps the default gesturePolicy (DragThreshold, a passive grab): measured offscreen on Qt 6.11 (2026-12-26), an inner default TapHandler fires together with its parent's, whatever the parent's policy; an inner TapHandler with WithinBounds or ReleaseWithinBounds, a MouseArea or a Controls Button fires alone.

So where the row does the same as the switch, a click right on the switch changes nothing (it flips twice), and only a click beside it works; where the row does something else, both happen.

Found on main (coordinator, reading PR #1041, 2026-12-26):
- KeyboardShortcuts.qml, View options, "Highlight shortcuts from other apps" and "Bring shortcuts from other apps to top": SettingsParts.Toggle (its own TapHandler) inside vrow, whose TapHandler flips the same setting: a click on the switch leaves it as it was.
- MeetingForm.qml, the Outlook options' switch rows (osmRow): OutlookSwitch (its own TapHandler) inside a row whose TapHandler calls the same osm.toggled(index): the same fault.
- PersonalFilesTab.qml, a file row's Check (its own TapHandler, toggles the selection) inside the row, whose TapHandler opens the file: a click on the check box selects the file and opens it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A click on the View options switches in Keyboard shortcuts (on the track, on the name, on the row's empty part) changes the setting exactly once
- [ ] #2 The same holds for MeetingForm's Outlook option switches, and a click on a file row's check box in Personal files selects it without opening the file
- [ ] #3 Every other place in desktop/qml where a control with its own drag-threshold TapHandler sits inside an element with a TapHandler is reviewed, and each one that acts twice is fixed or recorded with the reason it is right
- [ ] #4 A QML test clicks the switch, the name and the row's empty part and counts exactly one change each, with a red drill by name
<!-- AC:END -->
