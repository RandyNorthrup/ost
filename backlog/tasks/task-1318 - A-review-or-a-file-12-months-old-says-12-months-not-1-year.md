---
id: TASK-1318
title: A review or a file 12 months old says 12 months, not 1 year
status: To Do
assignee: []
created_date: '2026-12-27T16:11:00Z'
labels:
  - core
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Between day 345 and day 365 the reviews of an app and OneDrive's suggested files say 12 months, where Teams says 1 year: date-fns' formatDistanceStrict turns twelve rounded months into a year (relative_time in src/api/app_details.rs, distance_strict in src/api/cloud_attach.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From 11 and a half months on both say 1 year
- [ ] #2 A test of each fails without the change
<!-- AC:END -->
