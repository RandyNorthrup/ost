---
id: TASK-0489
title: >-
  Review fixes Q16: GUI-thread call_slot (no block_on on the Qt thread), shorter
  lock scopes, callTag parsed once
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T11:50:00Z'
updated_date: '2026-12-03T16:20:00Z'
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
- [x] #1 No GUI-thread code path takes call_slot(): call ids, thread and preheat/ringing facts the QML needs are mirrored on BackendRust via qt.queue
- [x] #2 Taking call_slot() on the Qt thread logs a warning (harness check), with a unit test
- [x] #3 Lock scopes no longer await work that doesn't need the call (CallAuth::load, TeamsClient::new, chat creation, consult/kept hang-ups); the rest is listed in a follow-up task
- [x] #4 on_call_event parses callTag once
- [x] #5 Live 1:1 call and test meeting on linuxlt: share start/stop, hold/resume, roster, lobby, other-device banner; GUI stall measured before/after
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

- Live, linuxlt (2026-12-03, harness builds of this branch = after, origin/main + the same OST_GUI_STALL_WATCH logger = before; test2/test3/default were busy with other agents, so ost-test1 = spatest profile and ost-test3 = a temporary profile q16t3, signed out and removed afterwards):
  - 1:1 call test3 -> ost-test1 (--call-person / --call-test): connected; --share-cycle share/stop/share/stop all took (sharing true/false/true); --hold-test held and resumed, dial-pad tones sent. Sharing right after a hold/resume ended the call with OfferContentTypeNotConsistent: that is TASK-0480's known bug (same on main), not this change.
  - Other-device banner (q16t3 while test3 was in a call elsewhere): "You're in a call with OST Test 2 on another device", in the main window and the Calls pop-out; dismissed cleanly.
  - Test meeting (meeting_options create, lobby OrganizerOnly): test3 waited in the lobby, the organizer's lobby poll listed it and --join-admit let it in; --join-more ran Mute-all/attendee mic, lower hands, lock/unlock, roles. Both Join nows promoted the preheated call (one through the "waiting for the preheated call" path).
  - Qt thread slot locks (after): 0 in every run (slot_locks_on_gui=0; no "Qt thread took the call slot" line).
  - GUI stalls during calls (queue-latency sampler, 10 ms): before and after are within noise on this machine (100% CPU from other agents' runs; e.g. 1:1 hold call max 159-319 ms after vs 528 ms-2.5 s before, meetings 0.5-6 s spikes in both at window creation). The 11 sites only stall when the Qt thread hits the lock while a request holds it, which these runs rarely line up; the structural guarantee is the zero count.
  - A stray click: while picking a window in the share picker for the before run, another agent's (q17, test2) window came forward and the click landed on its chat list (Drafts). Later clicks went through a KWin keep-above + window-under-pointer check.

- Codex review on 6e70db4c (3 findings, fixed in 3d432b19): the window-close cancel_prejoin now respects a pending preheat pick; hang_up takes the placing call's cancel when Leave is pressed (a call placed while it waits keeps its own; a finished placement falls through to hanging up); seed_roster publishes the joining call's ids before its roster, so content already shared builds its frame from the new call.

- Codex review on e88a3b42 (2 more, fixed in 08e60685): each placement registers its cancel with a number and clears only its own when it finishes (place_and_show, group call / Meet now, meeting join and its retry); a picked preheat is not promoted when another call started while the pick ran (it is left instead). Clippy (with and without test-harness) and call_slot_tests pass on testpc1.

- Rebased onto TASK-0478/0480/0481 (197c890b): CallSlot::busy and its test read the moved cancel_placing() (the tests that set it run one at a time). TASK-0490 is unblocked now that outgoing.rs/incoming.rs are no longer owned by in-flight work.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Qt thread no longer waits on the global call_slot() lock (review perf B2), lock scopes stop holding it while they load auth (part of L4), and on_call_event parses callTag once (Q5 leftover).

Changes (desktop/src/backend.rs, content_share.rs, other_device.rs):
- CallSlotLock wraps the slot. lock() (#[track_caller]) warns and counts when it is taken on the Qt thread. The guard's Drop publishes a CallIds snapshot (the placed call's id/thread/participant/endpoint, the answered id, the held main id, the ringing group chat) to BackendRust.call_ids through qt.queue, only when it changed.
- All 11 GUI-thread block_on(call_slot().lock()) sites are gone:
  - the banner's own_calls, current_call_id, the board frame URL and PowerPoint Live's config read the mirror;
  - accept_call decides the group branch from it;
  - cancel_placing has its own std mutex;
  - Join now / Preview as attendee pick the preheat in a task and continue on the Qt thread (with a prejoin_picking guard).
- L4 within these files: an answered call's CallAuth (and any token refresh) is loaded before the lock for hold, park, transfer, consult transfer, invite and renegotiation answers; the merge's config and TeamsClient are loaded before the lock too.
- The remaining network awaits under the lock are methods of OutgoingCall/ActiveCall in outgoing.rs/incoming.rs, which TASK-0478/0480 own. They are left to TASK-0490 (a prepare/send split plus a per-call operation queue).
- event_call_tag: callTag is parsed once in on_call_event (and in own_server_mute).
- Harness: OST_GUI_STALL_WATCH=1 logs the Qt thread's queue latency (stalls over 50 ms, 10 s summaries, slot locks taken on the GUI thread).

Tests:
- call_slot_tests: a GUI-thread lock is counted (and others aren't); letting go publishes the ids; the placed call's id/thread; cancel_placing is independent of the slot; event_call_tag. CI's cargo test -p ost-desktop passed.
- Live on linuxlt (after vs. a main build with the same stall logger):
  - 1:1 call: share start/stop x2, hold/resume, tones.
  - Test meeting: lobby wait, lobby poll and admit, Mute all / lower hands / lock / roles, preheated Join now (both paths).
  - Other-device banner.
  - The Qt thread took the slot 0 times in every after-run.
  - GUI stall numbers were within noise on a machine at 100% CPU from other agents.

Risks / follow-ups:
- TASK-0490 (L4 remainder).
- Sharing after hold/resume still ends a 1:1 call (OfferContentTypeNotConsistent, TASK-0480, same on main).
<!-- SECTION:FINAL_SUMMARY:END -->
