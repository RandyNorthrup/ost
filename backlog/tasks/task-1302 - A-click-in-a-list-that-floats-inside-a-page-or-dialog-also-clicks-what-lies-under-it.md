---
id: TASK-1302
title: >-
  A click in a list that floats inside a page or dialog also clicks what lies
  under it
status: To Do
assignee: []
created_date: '2026-12-27T14:41:00Z'
updated_date: '2026-12-27T14:45:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A popup is to get a shield, so that a press in it is its own (in work, not on main yet). Some panels only look like popups: an Item with a FluentSurface that floats over other content of the same page or dialog, such as the list of people in the Add members dialog, the one in Choose moderators, the Tags dialog and Share a file, or the search suggestions (TASK-1005 was this fault there). A row with a TapHandler of the default gesture policy taps what lies beneath it as well: picking a person can press a button of the dialog. Seen by reading the code; none of them has been tried yet except the search suggestions. The lint for nested taps only looks at ancestors, and the one for popups only at popups.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each floating panel that isn't a popup is listed, with what lies beneath it and whether a press goes through (tried in a test)
- [ ] #2 No press in one reaches what lies beneath it; scrolling, picking by mouse, finger and keyboard work as before
- [ ] #3 A lint or a shared part keeps a new one from coming without it
<!-- AC:END -->
