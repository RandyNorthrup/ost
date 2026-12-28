---
id: TASK-1269
title: >-
  A search combobox opens its list from a click on its text too, as Fluent's
  Combobox
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-27T04:06:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SearchCombobox.qml (the searchable list of languages and its kind) opens its list from a click on its chevron or its frame, but not from one on the text in it: the TextInput takes the press (selectByMouse) and the frame's TapHandler under it never sees a tap. Found while reading TASK-0857's keyboard round d (2026-12-27): a test clicking at x 60 of a 300 px box leaves the list shut, one at x 285 opens it (laptop Qt). It was so before that round. Fluent's Combobox with freeform text opens its list from a click anywhere in the box.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A click on the text of a search combobox opens its list, and one more closes it, as a click on its chevron does; a test clicks on the text, with a red drill
- [ ] #2 Selecting text by the mouse in the field still works (a press and a drag selects, without opening or closing the list)
<!-- AC:END -->
