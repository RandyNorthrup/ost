---
id: TASK-0857
title: >-
  Every pointer-only button in the QML is reachable and usable by keyboard: a
  lint rule, a shrinking baseline, fixes in batches
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-17T02:42:00Z'
updated_date: '2026-12-17T02:56:00Z'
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
- [ ] #4 HeaderAction (Conversation.qml) is fixed here: TASK-0856 dropped its keyboard part; its hover tooltip stays TASK-0856's, coordinated with the calls agent (whoever lands second rebases)
- [ ] #5 Teams' keyboard model is measured first on a test PC (Tab stop order in the main window, chat header, hover bar, compose toolbar, chat list and calendar; which groups use the arrow keys, F6, Home/End) and written in the task
- [ ] #6 A shared RovingGroup gives a group one Tab stop with Teams' arrow-key behaviour; the check accepts items inside it (or inside an enclosing object with roving focus) without a Tab stop of their own, still requiring their role and name
- [ ] #7 The count by file is reported, and the findings are fixed in batches, shared components first, each with a QML test asserting Teams' model for its region (the number of Tab stops through it, arrows within its groups, Enter and Space activating); the look and the mouse behaviour don't change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' keyboard model: the walk (UI Automation, focus keys only: Tab, Shift+Tab, F6, arrows, Home, End, Esc; no Enter, Space or typing) is booked on testpc1 (teams-testpc1 + acct-ost-test1) 2026-12-17 06:55-07:25 UTC (22:55 Pacific). testpc1's Teams auto-updated to 26334.1703 tonight, so this walk measures 26334, not the 26304 reference; the log records the version it read.
<!-- SECTION:NOTES:END -->
