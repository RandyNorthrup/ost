---
id: TASK-1293
title: >-
  teams-cli logout removes the profile's account folder and state files as the
  desktop's sign-out does
status: To Do
assignee: []
created_date: '2026-12-27T07:20:00Z'
labels:
  - privacy
  - cli
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The desktop's sign-out removes the profile's account folder in the cache (<cache>/ost/accounts/<profile>: pasted pictures, clip recordings, caches) and its state files. `teams-cli logout` leaves that folder behind on the device. Both sign-outs should leave the same: one shared function, not a second list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 teams-cli logout removes the same account folder and the same state files as the desktop's sign-out, through one function both call (no second list)
- [ ] #2 Logout refuses, or says so, when a running OST uses the profile
- [ ] #3 A test signs out one profile and a second profile's folder and files stay untouched
<!-- AC:END -->
