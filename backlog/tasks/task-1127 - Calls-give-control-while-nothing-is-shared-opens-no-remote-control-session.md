---
id: TASK-1127
title: 'Calls: give control while nothing is shared opens no remote-control session'
status: In Progress
assignee:
  - '@calls'
created_date: '2026-12-25T00:06:00Z'
updated_date: '2026-12-26T12:35:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a share ends (stopped, or ended by a call's hold), presenting.kind stays set: it's only cleared when the content camera takes over (backend_calling.rs). A give control while nothing is shared then passes control_action's inject check (presenting.rs, if inject && let Some(kind) = kind) and starts the injector: the desktop's RemoteDesktop portal session opens ("remote control allowed ... shared=None"), although nothing is shared and Teams is told nothing. That session stays open and is reused by the next give after a new share, with the area worked out when nothing was shared.

Seen in the dry run of 2026-12-24 (test accounts, linuxlt): after hold, resume, a give at 23:28:03 with no share opened a session; the re-share's give at 23:28:53 reused it. The same code is in 0.6.5 (feaee5fde) and is unchanged in 0.6.6, 0.6.7 and on main (2026-12-25).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 presenting.kind is cleared when OST's share ends, however it ends (stop, hold, call end)
- [x] #2 A give control while nothing is shared starts no injector and opens no portal session
- [ ] #3 After a share ends and a new one starts, the next give starts a fresh injector whose area is the new share's
- [x] #4 A test: after stop_sharing, the controller acked before no longer passes takes_input_from
- [x] #5 A test: give, or a late ACK, while nothing is shared grants nothing and takes no input
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Clear presenting.kind when a share stops and at call end.
2. Start the injector only while the window shares (injector_source), and stop any old session when a new share starts.
3. Tests: stop_sharing clears the kind; injector_source; screen_control refuses give and a late Ack with nothing shared.
4. Red drill on a box, same branch as TASK-1125, its own commit.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-25: the fix is on branch task-1125-roster (619325954), after TASK-1125's; not on main yet. Its PR comes after #996, with TASK-1125.

Built so far (#1002): c4edc56bc on task-1125-roster (rebased onto main 7659cc572; was 619325954). stop_sharing and the call's end clear presenting.kind; the injector starts only while the window shares (injector_source); a new share stops any session left from before. Tests: give_control_has_no_session_while_nothing_is_shared, presenting_shows_and_stops (presenting_logic_tests.rs), nothing_shared_means_nobody_controls_our_screen (screen_control_more_tests.rs).

State check 2026-12-26 (main e61ddf69b): the code is on main through #1002 (05888c460). Each test passed in #1002's Build and test (run 51865806114, job 160351419943):
- #2: backend::presenting::logic::tests::give_control_has_no_session_while_nothing_is_shared (injector_source gives nothing unless we share, and both give paths take their source from it).
- #4 and #5: calling::screen_control::more_tests::nothing_shared_means_nobody_controls_our_screen (after stop_sharing the acked controller no longer passes takes_input_from; a late Ack, and a give or Ack while nothing is shared, grant nothing).
Still open:
- #1: the kind is cleared on a stop (stop_sharing, tested) and at the call's end (backend_calling, the TASK-1127 line), but no test covers the call's end or a hold.
- #3: a new share stops an earlier remote-control session (presenting.rs), with no test yet.
Both need a test (and a drill) before their tick.
<!-- SECTION:NOTES:END -->
