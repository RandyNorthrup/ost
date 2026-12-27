---
id: TASK-0870
title: >-
  Keyboard lint hardening: unusual QML constructions the pointer-only-button
  check still misreads
status: Done
assignee:
  - '@claude'
created_date: '2026-12-17T13:15:00Z'
updated_date: '2026-12-27T01:49:00Z'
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
- [x] #1 Every #693 review thread marked as tracked here is listed in this task's notes with a reproduction
- [x] #2 Each listed case is fixed in tools/lint/qml_keyboard.py with a unit test, or recorded here with why it stays out of scope
- [x] #3 The tree's count does not rise from these fixes without each new finding being a real pointer-only button
- [x] #4 A focus ring bound to focusReason or visualFocus on an object that isn't a Control (a plain Item or Rectangle) is flagged: those properties are undefined there, so the ring never shows (PreJoin.qml's Cancel button is a live case, with the meeting extras agent)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read strings, comments and regular expressions in one place. 2. Take bindings from an object's own declarations only. 3. Resolve inherited actions through the whole component chain. 4. A rule for focus rings bound to what only a Control has. 5. Tests for each; the tree's count compared.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tracked from #693's reviews: (1) an exemption marker inside a string (property string help: "// keyboard: sample help text") is read as an exemption, so the item's TapHandler isn't checked; exemptions should come from real comment tokens only.

Tracked from #693's reviews: (2) binding lookup reads JavaScript bodies too: function metadata() { return { activeFocusOnTab: true } } counts as the item's focus; limit it to object-level QML declarations. (3) a reusable TapHandler wrapped in another component (Tapper.qml TapHandler { onTapped }, Wrapped.qml Tapper {}, Rectangle { Wrapped {} }) escapes the check; resolve inherited actions through the whole component chain.

The three review threads of #693 that name this task are (1) to (3) above; each is a test now (UnusualConstructions).

(4) FocusRings: visualFocus or focusReason read from an object that has none is a finding, where the object read is known (an id of the file, parent, no qualifier). The list of Controls was compared with Qt 6.11's own type descriptions. PreJoin.qml's Cancel button is a Control by now (PreJoinCancelButton.qml, an AbstractButton), so the tree has no such finding.

Red: 24 of the new tests' cases fail on the check as it was; those that guard against false findings pass on both. The tree: 1847 findings before and after, so the baseline stays. The check takes 34 s of processor time for the tree, 50 s before.

Not found by the ring rule: a ring read through a property that holds an item, and an id used twice where one of the two is a Control. A type the check doesn't know counts as no Control.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The keyboard lint takes exemptions from real // comments only, bindings from an object's own declarations only, and follows a TapHandler wrapped in several components. A focus ring bound to visualFocus or focusReason of an object that isn't a Control is a new finding. The tree's findings are unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
