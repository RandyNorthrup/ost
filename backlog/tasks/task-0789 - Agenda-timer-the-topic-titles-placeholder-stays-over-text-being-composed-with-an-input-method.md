---
id: TASK-0789
title: >-
  Agenda timer: the topic title's placeholder stays over text being composed
  with an input method
status: To Do
assignee: []
created_date: '2026-12-13T22:23:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/AgendaTimerRow.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
AgendaTimerRow.qml hides the topic title's Enter a title placeholder when !titleInput.text && !titleInput.preedit, but TextInput has no preedit property (it is preeditText): the read is undefined, so while an input method composes text (before it is committed) the placeholder still shows over it. Found by qmllint (missing-property) during TASK-0782.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While an input method composes text in the topic title, the placeholder is hidden, as in Teams desktop (checked against Teams)
- [ ] #2 A test covers the placeholder with empty text, typed text and composed (preedit) text
<!-- AC:END -->
