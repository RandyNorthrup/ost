---
id: TASK-1086
title: Bounds for per-stream call state
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-24T09:35:00Z'
updated_date: '2026-12-25T22:31:00Z'
labels:
  - calls
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Some state a call keeps per media stream or per data channel peer has no fixed upper size. Give each a bound, so a call holds a known amount of it however its media arrives.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each kind of per-stream or per-peer call state has a stated upper bound
- [ ] #2 Unit tests count each bound and use no wall-clock waits
- [ ] #3 The fuzz targets that reach this state assert the bounds, not only the absence of a crash
<!-- AC:END -->
