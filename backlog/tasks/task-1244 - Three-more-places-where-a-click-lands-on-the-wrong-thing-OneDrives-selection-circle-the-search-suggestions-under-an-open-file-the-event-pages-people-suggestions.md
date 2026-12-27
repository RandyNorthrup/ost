---
id: TASK-1244
title: >-
  Three more places where a click lands on the wrong thing: OneDrive's selection
  circle, the search suggestions under an open file, the event page's people
  suggestions
status: To Do
assignee: []
created_date: '2026-12-27T01:53:00Z'
updated_date: '2026-12-27T02:10:00Z'
labels:
  - bug
  - desktop
dependencies: []
references:
  - desktop/qml/OneDriveView.qml
  - desktop/qml/Main.qml
  - desktop/qml/PersonalEventPage.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while fixing TASK-1005, by reading the QML; none of the three has been tried live yet.

1. desktop/qml/OneDriveView.qml, the files table's selection circle: its TapHandler has the default gesture policy, so the row's TapHandler acts on the same click. The circle toggles the item, then the row selects it alone: a second circle replaces the first instead of adding to it, and a click on a filled circle doesn't clear it. Home's list and the tiles already take the click for themselves (ReleaseWithinBounds).
2. desktop/qml/Main.qml: the search suggestions are an item inside the title bar (z 10), while the call-failed pane, the file viewer and the picture viewer lie over the window at z 50. With one of them open the suggestions are painted behind it and a click can't reach them. The title bar's menus are popups and not affected.
3. desktop/qml/PersonalEventPage.qml, the people suggestions while editing: a plain rectangle inside the attendees row, so the rows after it (date, time, place) are painted over it and get the click as well.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OneDrive's files table: a click on a selection circle adds or removes only that item, as in Home's list and on the tiles
- [ ] #2 The search suggestions show over an open file, picture or call-failed pane, and a click on one opens it
- [ ] #3 The event page's people suggestions show over the rows below, and a click on one adds that person and does nothing else
- [ ] #4 A QML test for each, red on the code before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Point 1 is also in TASK-1235's list (group 2, OneDriveView.qml 1141), whose branch already fixes it there. If that lands first, #1 only needs its test looked at.
<!-- SECTION:NOTES:END -->
