---
id: TASK-0789
title: >-
  Agenda timer: the topic title's placeholder stays over text being composed
  with an input method
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T22:23:00Z'
updated_date: '2026-12-13T22:58:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Hide the placeholder on titleInput.preeditText, the property TextInput has (as OST's other placeholders do).
2. Check against Teams: a Fluent input's placeholder while an input method composes.
3. Tests: a Qt Quick Test with real keys for the empty, typed and emptied states; a node test for the composed state's binding (Qt Quick Test has no way to send input method events), red against the old read.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams (web, Chrome 159, OST Test 6, 2026-12-13): with "にほん" composing (CDP Input.imeSetComposition) in a Fluent input, the input is not :placeholder-shown; cancelled, the placeholder shows again. The agenda timer itself needs a Facilitator meeting, which Teams web as OST Test 6 can't start, so the check is on Teams' shared Fluent input.
- Qt Quick Test can't send QInputMethodEvent (no API; the offscreen platform has no preedit-capable input context), so the composed state is covered by text_placeholder.test.mjs, which also guards every QML file against reading a preedit property other than preeditText.
<!-- SECTION:NOTES:END -->
