---
id: TASK-1287
title: >-
  Calls: a closed pre-join's late events reach nobody, from the moment it's
  closed
status: To Do
assignee: []
created_date: '2026-12-27T06:02:00Z'
updated_date: '2026-12-27T06:02:00Z'
labels: []
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While the pre-join window is open, OST already places the call (the preheat). When it's closed or withdrawn, slot.preheat.take() lets go of it under the call slot's lock, but its tag is put into left_tags only by a task that dispose_preheat (desktop/src/backend.rs) starts, under the lock once more. An event of that call handled in between has no owner: is_left_call_event says no, and on_call_event goes on to the handlers for the call shown, as if it were that call's (its roster, its end). The gap is short and nothing was seen in a real call; found by reading while on_call_event's decisions were moved into tested functions (TASK-0943). Seven places let go of one this way: backend.rs (two), backend_calling.rs (four) and prejoin_request.rs (one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The tag of a preheat that is let go is in left_tags before the slot's lock is given back, at every place that lets one go
- [ ] #2 A unit test: right after the preheat is let go, with the clean-up task not run yet, its roster update and its end are told as a left call's; red without the change
- [ ] #3 Join now with the preheated call still takes that call's events as ours
<!-- AC:END -->
