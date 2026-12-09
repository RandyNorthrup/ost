---
id: TASK-0640
title: >-
  Store and compose apps as Teams: Request for blocked apps, apps pinned to the
  compose bar, private-channel apps
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
labels:
  - parity
  - desktop
  - apps
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Store (docs/parity/files-apps.md §20; docs/spec/store.md): a blocked app (Requires approval) offers Request, which sends Teams' app request to the admin; apps can be pinned to the compose bar from Actions and apps; private channels manage their own apps.
Gap items: docs/parity/gaps-shell-calendar-files.md §19 (2 items).
Built so far: Store tabs Home / Featured / Categories / Devices and the Ready to add / Requires approval filter (TASK-0076, TASK-0077, StoreView.qml:145, 534); Add installs (AppDetailsDialog.qml:68-73); Actions and apps in the compose box (TASK-0085, ComposeBox.qml:2163); the team Apps tab (ManageTeam.qml:41).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A blocked app's details show Teams' Request button and flow, and the request reaches the tenant's admin center as Teams' does
- [ ] #2 Apps can be pinned to and unpinned from the compose bar as in Teams, and the pins persist where Teams keeps them
- [ ] #3 Private channels show and manage their apps as Teams does
- [ ] #4 Checked side by side with Teams desktop on winpc
<!-- AC:END -->
