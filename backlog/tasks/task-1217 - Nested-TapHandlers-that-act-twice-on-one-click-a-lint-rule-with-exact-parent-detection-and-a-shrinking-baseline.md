---
id: TASK-1217
title: >-
  Nested TapHandlers that act twice on one click: a lint rule with exact parent
  detection and a shrinking baseline
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T13:05:00Z'
labels:
  - qml
  - lint
  - input
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One click on a button that sits inside another clickable item runs both items' TapHandlers when the inner one keeps the default gesture policy (DragThreshold): both handlers get the tap. In OST that made a switch in a settings row flip twice (PR #1050), and a read of every nested place (297) found 62 that act twice, among them Join on a calendar or event card that also opens the card, a missed call's Call button in the hub that also opens the entry, and a hero card's button that also runs the card's own action. Those places are fixed in their own PRs; this task keeps new ones from coming back. The review's scan was a regex guess: about 25 of its 297 hits were wrong, where the outer TapHandler belonged to a sibling (TitleBar's rail button, CallsDialPane's device row, PreJoin's speaker button, CreateTeamPage's Back) and not to an ancestor. So the check must read the real QML object tree first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tools/lint has a check, with unit tests, that flags an item with a TapHandler (or a component whose own TapHandler acts) inside an ancestor that has a TapHandler for the same buttons, when the inner handler keeps the default gesture policy; the parent chain is read from the QML object tree, not from indentation or line order
- [ ] #2 Siblings are never counted (fixtures for the four sibling cases the regex scan got wrong), and the search stops at a Popup, Menu, Dialog or Drawer (their own overlay)
- [ ] #3 An outer handler that cannot fire with the inner one is not a finding: different acceptedButtons (a right-click menu), or enabled conditions that exclude each other; each such rule has a fixture
- [ ] #4 CI runs it from tools/lint/lint.sh against a per-file baseline like qml-keyboard-baseline.json: a new finding fails, the baseline may only shrink, and there are no blanket or per-file exceptions (an accepted place is listed singly with its reason)
- [ ] #5 A red drill: re-adding a default-policy inner TapHandler to a fixed place (for example a hero card button) makes the check fail
<!-- AC:END -->
