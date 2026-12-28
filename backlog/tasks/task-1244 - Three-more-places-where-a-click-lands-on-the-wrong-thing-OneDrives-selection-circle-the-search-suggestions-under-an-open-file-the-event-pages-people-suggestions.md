---
id: TASK-1244
title: >-
  Three more places where a click lands on the wrong thing: OneDrive's selection
  circle, the search suggestions under an open file, the event page's people
  suggestions
status: In Progress
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T01:53:00Z'
updated_date: '2026-12-27T20:18:00Z'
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
- [x] #1 OneDrive's files table: a click on a selection circle adds or removes only that item, as in Home's list and on the tiles
- [ ] #2 The search suggestions show over an open file, picture or call-failed pane, and a click on one opens it
- [x] #3 The event page's people suggestions show over the rows below, and a click on one adds that person and does nothing else
- [x] #4 A QML test for each, red on the code before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: 2 and 3, and a test for each of the three.
- 1, OneDrive's circle: put right on main by TASK-1235 in the meantime. tst_onedrive_circle_click.qml (a second circle adds, a filled one clears, in a folder's list, Home's list and on the tiles) is red on the code before that and green on main.
- 2, the search suggestions: the title bar goes above an open file, a picture and a failed call (z 50) while its suggestions show. What is picked there closes them first when it opens in the window; a file that opens in the browser or its own app leaves them. Tests: tst_title_bar_over_open_file.qml and title_bar_over_open_file.test.mjs. The first has the real title bar over a stand-in at z 50, not Main.qml, so #2 stays open until it was tried in the running app.
- 3, the event page's people: the suggestions lie in the page, over the card, and keep clicks and hover from what is under them. Test: tst_personal_event_people_suggestions.qml.

On main's QML (66511a733, Qt 6.10.2) the tests of 2 and 3 are red: the title bar's at "nothing reached what lies under them", at "drawn over it" and at Enter; the people's at "added", and for the first two people, whom Qt 6.10 did add, at "no calendar or list of times opened": the click reached the row under them too. With the change all three files are green on Qt 6.10.2.
<!-- SECTION:NOTES:END -->
