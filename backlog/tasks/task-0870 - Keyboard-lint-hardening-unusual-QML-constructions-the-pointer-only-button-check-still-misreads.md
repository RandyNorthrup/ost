---
id: TASK-0870
title: >-
  Keyboard lint hardening: unusual QML constructions the pointer-only-button
  check still misreads
status: To Do
assignee: []
created_date: '2026-12-17T13:15:00Z'
updated_date: '2026-12-17T13:58:00Z'
labels:
  - lint
  - qml
  - keyboard
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0857's check (tools/lint/qml_keyboard.py) reads QML with a light scanner, not a full parser. Codex's reviews of #693 found many valid edge cases; those likely in OST's QML or flagging correct code were fixed there. Further findings that need an unusual construction (constructs OST's QML doesn't use) are collected here instead of holding the check open, so they are fixed together with tests rather than one review round at a time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every #693 review thread marked as tracked here is listed in this task's notes with a reproduction
- [ ] #2 Each listed case is fixed in tools/lint/qml_keyboard.py with a unit test, or recorded here with why it stays out of scope
- [ ] #3 The tree's count does not rise from these fixes without each new finding being a real pointer-only button
- [ ] #4 A focus ring bound to focusReason or visualFocus on an object that isn't a Control (a plain Item or Rectangle) is flagged: those properties are undefined there, so the ring never shows (PreJoin.qml's Cancel button is a live case, with the meeting extras agent)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tracked from #693's reviews: (1) an exemption marker inside a string (property string help: "// keyboard: sample help text") is read as an exemption, so the item's TapHandler isn't checked; exemptions should come from real comment tokens only.

Tracked from #693's reviews: (2) binding lookup reads JavaScript bodies too: function metadata() { return { activeFocusOnTab: true } } counts as the item's focus; limit it to object-level QML declarations. (3) a reusable TapHandler wrapped in another component (Tapper.qml TapHandler { onTapped }, Wrapped.qml Tapper {}, Rectangle { Wrapped {} }) escapes the check; resolve inherited actions through the whole component chain.
<!-- SECTION:NOTES:END -->
