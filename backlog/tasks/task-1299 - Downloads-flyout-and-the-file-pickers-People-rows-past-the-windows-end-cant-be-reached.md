---
id: TASK-1299
title: >-
  Downloads flyout and the file picker's People: rows past the window's end
  can't be reached
status: To Do
assignee: []
created_date: '2026-12-27T14:40:00Z'
labels:
  - desktop
  - keyboard
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Neither list scrolls (DownloadsFlyout.qml, CloudPicker.qml): with more downloads or people than fit, the rest lies outside, for the mouse and the wheel too, and by keyboard the focus goes to rows nobody sees. The flyout's height is also a binding loop when it opens below the window's top, as it does in the app: its height is worked out from its y, which moves with it. Found in TASK-0857, round f.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both lists scroll as Teams' do, by wheel, drag and scroll bar, and to the row the keyboard goes to
- [ ] #2 The flyout opens without a binding loop where the app opens it
- [ ] #3 A QML test with more rows than fit (red drill)
<!-- AC:END -->
