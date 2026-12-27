---
id: TASK-1301
title: >-
  OneDrive's file picker: +N does nothing, Select all picks the last file where
  one is allowed, and selected isn't translated
status: To Do
assignee: []
created_date: '2026-12-27T14:40:00Z'
labels:
  - desktop
  - onedrive
  - i18n
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CloudPicker.qml, found in TASK-0857, round f, by reading the code. In People the +N after a person's files is a button for a screen reader but nothing is behind it. Where only one file may be picked, Select all picks one after the other, so the last stays. The footer's count adds the fixed English word selected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams' picker does with +N, and whether it has Select all where one file is allowed, is read first and written down here
- [ ] #2 The three behave as Teams', the count in the app's language
- [ ] #3 A QML test for each (red drills)
<!-- AC:END -->
