---
id: TASK-1290
title: Most dialogs tell a screen reader only "dialog"
status: To Do
assignee: []
created_date: '2026-12-27T06:16:00Z'
labels:
  - accessibility
  - qml
dependencies:
  - TASK-0857
references:
  - desktop/qml/ConfirmDialog.qml
  - desktop/qml/FluentSurface.qml
  - tools/lint/qml_keyboard.py
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a dialog comes up, a screen reader should say which one it is. Qt's Popup has the role Dialog but no name. Measured with Orca 50.2 on Qt 6.11.2 (2026-12-27, a session of its own without sound, ConfirmDialog.qml): it opens with the focus on none of its buttons, and Orca said "dialog" and nothing else. TASK-0857's round h gives that dialog its title and text as its name, and Orca says them.

By a text search on the same day, 122 of the 127 QML files with a modal popup name no dialog in them. How many of those really say only "dialog" isn't measured. Dialogs that open with the focus on a named field or button need the name too: a dialog's name is also said when the focus comes into it from outside.

How: one shared place, as TASK-1271 did for where the focus starts. The popup's own content item gets the role Dialog and a name from a property the dialog sets: its title, and its question where it asks one. The name is best the whole of it: with the text as the description Orca said the text twice. TASK-1271's lint in tools/lint/qml_keyboard.py asks for the name too, with a baseline that only shrinks; no second lint. It comes after TASK-0857's round h and TASK-1271 are on main, and after TASK-1288 (its file comes with that work), which extends the same lint and touches FluentSurface and PopupStart first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured first, with Orca in a session of its own: for each kind of dialog (focus on the dialog itself, on a named field, on a named button) what is said as it opens, and which of the 122 files belong to which kind; the list is in the notes
- [ ] #2 Each modal dialog's name is its title, and its question where it asks one, set through one shared place; it follows a title or text that changes while the dialog is open
- [ ] #3 Orca says the name once as a dialog of each kind opens, also when it is opened again
- [ ] #4 The keyboard lint is red for a modal popup without a name; files not done yet are in a baseline that can only shrink; the lint's own test shows both
- [ ] #5 A QML test opens a dialog of each kind and checks its role and name, red before
<!-- AC:END -->
