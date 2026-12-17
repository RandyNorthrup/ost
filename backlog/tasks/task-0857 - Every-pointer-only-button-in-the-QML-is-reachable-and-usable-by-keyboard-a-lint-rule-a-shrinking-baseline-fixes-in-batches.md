---
id: TASK-0857
title: >-
  Every pointer-only button in the QML is reachable and usable by keyboard: a
  lint rule, a shrinking baseline, fixes in batches
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-17T02:42:00Z'
updated_date: '2026-12-17T02:48:00Z'
labels:
  - qml
  - lint
  - accessibility
  - keyboard
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's chat header call button (Conversation.qml's HeaderAction, a Rectangle plus a TapHandler) takes no keyboard focus: Tab never reaches it and Enter or Space does nothing, while Teams' equivalents are reachable by keyboard (found by the calls agent; TASK-0856 fixes the header itself). The pattern is likely widespread: any Item made into a button with a TapHandler or a MouseArea, instead of a Control. A static check finds them all, a baseline keeps the count from growing, and the fixes land in batches, shared components first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint has a check, with unit tests, that flags any QML object acting as a button (a TapHandler with a tap handler, or a MouseArea with onClicked/onPressed/onReleased) that is not a Control and lacks any of: activeFocusOnTab (or a FocusScope owner that forwards focus), Keys handling for Enter/Return/Space, Accessible.role (Button, MenuItem and the like) and Accessible.name
- [x] #2 A decorative or pointer-only object is exempt with a short justification comment the check reads; the exemption without a reason is itself a finding
- [x] #3 CI runs the check (tools/lint/lint.sh) against a per-file baseline that may only shrink, as qmllint's does
- [ ] #4 The count by file is reported, and the findings are fixed in batches, shared components first (icon buttons, menu rows), each batch with a QML test that tabs to the control and activates it with Enter and Space; the look and the mouse behaviour don't change
- [ ] #5 HeaderAction (Conversation.qml) is fixed here: TASK-0856 dropped its keyboard part; its hover tooltip stays TASK-0856's, coordinated with the calls agent (whoever lands second rebases)
<!-- AC:END -->
