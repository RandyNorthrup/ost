---
id: TASK-1285
title: >-
  Audio and sharing views: a dropdown with no name on its stop, two mouse-only
  radios, and the Share tray's recent files over a heading
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T05:59:00Z'
labels:
  - bug
  - accessibility
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by TASK-0857 round i (2026-12-27), each checked on main 8680250ee+ by reading the code: (1) OutlineDropdown.qml: the keyboard stop is the dropdown itself (activeFocusOnTab), but its role and name (ComboBox, the label and the choice) are on the box inside, so a screen reader names nothing at the stop. (2) NoiseSuppressionChoice.qml: its two radios are a TapHandler only (no Tab stop, no keys). (3) The Share tray: two recent PowerPoint files lie over the Excel Live heading, and the pictures' view scrolls 22 px short of its end (round i's pictures at f2ef51737; round i didn't change that layout). Not a fault: SettingsParts.Toggle takes Space and not Enter, as a Fluent switch (a checkbox) does in Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OutlineDropdown's stop has the combo box's role and name, read by a test
- [ ] #2 NoiseSuppressionChoice's radios are one Tab stop, arrows move, Space or Enter chooses, tested (red without the change)
- [ ] #3 In the Share tray the recent files sit under the Excel Live heading and the pictures scroll to their end, by a picture or a measured test
<!-- AC:END -->
