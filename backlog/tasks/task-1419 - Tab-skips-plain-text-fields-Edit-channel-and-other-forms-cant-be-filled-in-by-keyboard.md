---
id: TASK-1419
title: >-
  Tab skips plain text fields: Edit channel and other forms can't be filled in
  by keyboard
status: To Do
assignee: []
created_date: '2026-12-31T01:36:00Z'
labels:
  - accessibility
  - keyboard
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Edit channel can't be filled in by keyboard: Tab stops neither at the channel's name nor at its description. A click is the only way in.

Both are a plain TextInput and TextEdit. Qt makes a TextField and a TextArea a Tab stop by itself, but not these two: they need activeFocusOnTab. A test with one of each in an open dialog, on CI's Qt 6.10.2, shows Tab passing both over and stopping only at a field that sets it.

A rough search of desktop/qml finds about 78 fields like these, with no Tab stop, no focus of their own as the view opens, and nothing in the file that puts the focus there. That is the upper limit: some are reached another way, for instance through a component around them, and some may only show text.

The keyboard lint (tools/lint/qml_keyboard.py, TASK-0857) doesn't see them for two reasons. It looks for buttons made with a pointer handler, and a field has none. And it lists TextInput and TextEdit with the Controls that handle focus and keys themselves, which is right for the keys but not for Tab.

To do, in this order:

1. The rule: a TextInput or TextEdit that can be typed in is a Tab stop, or says on its line why not. With a count per file that may only shrink, as for the buttons.
2. One shared text field in Fluent's look that is a Tab stop by itself, used in place of the single fields.
3. The fields, file by file, the dialogs first. The calendar form and its dialogs belong to TASK-0857.01, .02 and .04.

Found by TASK-1271's test for its live look, against stand-in services.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In Edit channel, Tab goes to the name, then the description, then the buttons, and Shift+Tab goes back: a test, red without the change
- [ ] #2 tools/lint fails for a new TextInput or TextEdit that can be typed in and isn't a Tab stop, with a reason on the line as the only exemption and a count per file that may only shrink
- [ ] #3 One shared text field is a Tab stop by itself and shows the focus as Fluent's does; the dialogs use it
- [ ] #4 Every field in the baseline is a Tab stop or has its reason, and the baseline is empty
- [ ] #5 A field that only shows text to select, and one that can't be edited just now, behave as in Teams
<!-- AC:END -->
