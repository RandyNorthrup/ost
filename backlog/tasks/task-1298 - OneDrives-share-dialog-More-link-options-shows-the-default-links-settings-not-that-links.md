---
id: TASK-1298
title: >-
  OneDrive's share dialog: More link options shows the default link's settings,
  not that link's
status: To Do
assignee: []
created_date: '2026-12-27T14:40:00Z'
labels:
  - desktop
  - onedrive
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Manage Access, Links: the gear on a link sets the pending scope and role to the link's own and then calls openSettings(), which puts the dialog's defaults over them (OneDriveShare.qml). Link settings then shows the wrong choice as set, so it says something wrong about who can open the file, and Apply sends that. Found by reading the code (TASK-0857, round f); not tried on a real file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams shows after More link options, and what Apply changes there (that link or a new one), is read first and written down here
- [ ] #2 Link settings opens with that link's scope, role, expiration date and password state
- [ ] #3 A QML test that fails without the change (red drill)
<!-- AC:END -->
