---
id: TASK-1287
title: >-
  Calls: a closed pre-join's late events reach nobody, from the moment it's
  closed
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T06:02:00Z'
updated_date: '2026-12-28T01:28:00Z'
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
- [x] #1 The tag of a preheat that is let go is in left_tags before the slot's lock is given back, at every place that lets one go
- [x] #2 A unit test: right after the preheat is let go, with the clean-up task not run yet, its roster update and its end are told as a left call's; red without the change
- [x] #3 Join now with the preheated call still takes that call's events as ours
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (finisher)
- #1: dispose_preheat takes the slot the preheat was taken out of and notes its tag there, so none of the seven places can give the lock back first (it doesn't compile otherwise). The task it starts only leaves the call.
- #2: a_preheat_let_go_is_a_left_call_at_once: a roster update and the end are a left call's right after the preheat is let go, with nothing else run. Red with the tag noted in the task, as before.
- #3: a_preheat_joined_is_no_left_call: waited for while it's placed, and taken as the call shown. For that, what Join now does with the preheat is a plain function over the slot (pick_preheat).
- Cloud run on Ubuntu 26.04, 27 December 2026, on main b27a89d8f with this branch and two others that touch other files: 1605 desktop, 156 ost-vfx, 5051 engine and 10 command line tests passed; clippy both ways, the QML lint and the keyboard check clean. QML tests: 252 of 254 files; the two red ones (tst_nested_taps_joins, tst_nested_taps_touch_and_list) went red on main as well when the date turned to 28 December.
- Still open, not part of this: Join now takes the preheated call out of the slot and stores it a moment later on the Qt thread; its events in between have no owner, as before.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A pre-join's call that is let go counts as a left call in the same step, under the slot's lock, at all seven places that let one go; the compiler makes sure of it. Its late events no longer reach the call shown. Unit tests for a let-go and for a joined one.
<!-- SECTION:FINAL_SUMMARY:END -->
