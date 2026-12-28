---
id: TASK-1270
title: >-
  Loop's formatting toolbar: Left and Right go as drawn in a right-to-left
  language
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-27T04:06:00Z'
updated_date: '2026-12-27T04:07:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
LoopCommandingSurface.qml's top bar takes Right as the next button and Left as the one before, and a submenu opens on Right and goes back on Left, whatever the language. Right to left the window is drawn mirrored (src/i18n.cpp), so the next button is on the left there and submenus open leftwards: the arrows go against what is drawn. Found while reading TASK-0857's keyboard round d (2026-12-27), which left these keys as they were. RovingRow already swaps them right to left, and in round d, not on main yet, so do CaptionsSettingsMenu and ChatNotifyFlyout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Right to left, Left goes to the top bar's next button and Right to the one before, Left opens a row's submenu and Right goes back from it; left to right nothing changes; a test with the direction set, with a red drill
<!-- AC:END -->
