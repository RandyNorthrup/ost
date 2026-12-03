---
id: TASK-0489
title: >-
  Review fixes Q16: GUI-thread call_slot (no block_on on the Qt thread), shorter
  lock scopes, callTag parsed once
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T11:50:00Z'
updated_date: '2026-12-03T11:57:00Z'
labels:
  - perf
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review findings perf B2 and L4 (C-1) plus Q5's leftover. B2: the GUI thread took the global call_slot() tokio Mutex with runtime().block_on at 11 sites (backend.rs, content_share.rs, other_device.rs), freezing the UI while an in-flight HTTP request held the lock. L4: background tasks hold call_slot() across network awaits at ~50 scopes. Q5 (#176): on_call_event parses callTag six times.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No GUI-thread code path takes call_slot(): call ids, thread and preheat/ringing facts the QML needs are mirrored on BackendRust via qt.queue
- [ ] #2 Taking call_slot() on the Qt thread logs a warning (harness check), with a unit test
- [ ] #3 Lock scopes no longer await work that doesn't need the call (CallAuth::load, TeamsClient::new, chat creation, consult/kept hang-ups); the rest is listed in a follow-up task
- [ ] #4 on_call_event parses callTag once
- [ ] #5 Live 1:1 call and test meeting on linuxlt: share start/stop, hold/resume, roster, lobby, other-device banner; GUI stall measured before/after
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Wrap call_slot() in CallSlotLock: lock() warns/counts when taken on the Qt thread (#[track_caller]); its guard publishes a CallIds snapshot (placed id/thread/participant/endpoint, answered id, held main id, ringing group thread) on drop, queued to BackendRust.call_ids only when it changed.
2. Replace the 11 GUI-thread block_on sites: other_device own_calls and content_share (current_call_id, board frame URL, PPT config) read call_ids; accept_call decides the group branch from the mirror and spawns the slot mutation; cancel_placing moves to its own std mutex (never held across an await); the pre-join Join now / as attendee pick the preheat in a task and continue on the Qt thread (prejoin_picking guards double clicks).
3. L4 within backend.rs: CallAuth (token refresh) loaded before locking for hold, park, transfer, consult transfer, invite and renegotiation answers; the merge's config/TeamsClient before the lock. Call-method HTTP needs outgoing.rs/incoming.rs (owned by TASK-0478/0480): follow-up TASK-0490.
4. on_call_event: callTag parsed once (event_call_tag), also in own_server_mute.
5. Harness: OST_GUI_STALL_WATCH=1 logs Qt-thread queue latency (stalls > 50 ms, 10 s summaries, slot locks on the GUI thread).
6. Unit tests; live 1:1 call + meeting on linuxlt with the stall watch, before (main + watch) and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main (e888df51): all 11 GUI-thread block_on(call_slot().lock()) sites present (other_device.rs own_calls; content_share.rs current_call_id, content_board_frame_url, content_ppt_config; backend.rs accept_call, cancel_placing x3 in place_and_show / start_group_call_as / start_meeting_join, join_prejoin_as_attendee, join_meeting_from_prejoin x2). sign_out's 5 s presence block_on and the app-language download don't take the slot (out of scope).
- L4: every remaining lock scope that awaits HTTP awaits a method of OutgoingCall/ActiveCall (outgoing.rs/incoming.rs, owned by TASK-0478/0480 now); a prepare/send split there is filed as TASK-0490. Here: CallAuth (token refresh, config, client) loaded before the lock for hold, park, transfer, consult transfer, invite and renegotiation answers; the merge's config and TeamsClient before the lock. The seed_roster awaits stay under the lock on purpose: they hold events for a call that isn't stored yet.
<!-- SECTION:NOTES:END -->
