---
id: TASK-1319
title: >-
  OneDrive's share dialog: the people of a link and Block download on the link's
  own page
status: To Do
assignee: []
created_date: '2026-12-27T16:11:00Z'
labels:
  - desktop
  - onedrive
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The page behind a link's gear in Manage Access (TASK-1298) shows the link, its role, expiration date and password. OneDrive's also lists the people under it (This link works for, for a link of specific people; Shared with, for the others), each with a Remove button, takes more people into a link of specific people, and has the Block download switch. OST shows none of it, so taking one person out of a link isn't possible there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The people of a link are listed with Remove; removing one changes that link (inviteesToRemove)
- [ ] #2 People can be added to a link of specific people
- [ ] #3 Block download shows and changes where OneDrive has it
- [ ] #4 Everything on the page works by keyboard, with QML tests
<!-- AC:END -->
