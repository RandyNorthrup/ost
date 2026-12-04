---
id: TASK-0490
title: >-
  Calls: request handles so call_slot() isn't held across the call service's
  HTTP (review L4 remainder)
status: In Progress
assignee:
  - '@perf-callslot'
created_date: '2026-12-03T11:56:00Z'
updated_date: '2026-12-04T22:45:00Z'
labels:
  - perf
  - calling
dependencies:
  - TASK-0489
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review finding perf L4 (C-1): background tasks hold the global call_slot() lock across network awaits at ~50 scopes, so call events (rosters, renegotiations, ends) and user actions queue behind any in-flight request (lobby poll, describe_media, answer_renegotiation, publish_captions_pref, roster actions, hold, consult/merge, content join_content/update_content_state, recorder, timers, notes, rooms). TASK-0489 took the Qt thread off the lock and moved the work that doesn't need the call (CallAuth/token loads, the merge's chat client) out of it. The rest are methods of OutgoingCall/ActiveCall (src/calling/outgoing.rs, incoming.rs), which other in-flight work (TASK-0478/0480) owned at the time: they need a prepare/send split (clone the link, token, body and http client under the lock; await without it; apply the reply under the lock again), with a per-call operation queue where order matters (hold/resume, offer_media, answer_renegotiation, update_content_state).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OutgoingCall/ActiveCall expose request handles (prepare under the lock, send without it) for the pure-HTTP methods: lobby, describe_media, publish_captions_pref, mute/spotlight/role/remove, park, transfer, recorder, timers, notes, rooms, join_content
- [ ] #2 Stateful operations (hold/resume, offer_media, answer_renegotiation, update_content_state, remove_state) keep their order through a per-call operation queue, not the global lock
- [ ] #3 No call_slot() scope in desktop awaits the network; a scan of lock scopes shows only local awaits
- [ ] #4 Live: a lobby poll or share start on a slow network doesn't delay roster or renegotiation handling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Library (src/calling/call_request.rs): Request<T> (an owned, boxed request future: link, token, body and client cloned out of the call), OpQueue (a per-call FIFO turn) and Op<C, T> (a stateful operation: its request resolves to what applies the reply to the call).
2. OutgoingCall/ActiveCall: the pure-HTTP methods return Request<T> (prepared under the caller's lock, sent without it); the stateful ones (hold/resume, offer_media, answer_renegotiation, update_content_state, remove_state and the other published states, content sharing, invites, Call me, rooms) get *_op variants returning Op; the old async methods stay as thin wrappers for the CLI and the net tests. State an event may look for (a pending Call me, room, invite, content session, share) is set when the request is prepared and rolled back on failure.
3. Desktop: a queued() helper takes the call's turn, locks the slot to prepare, sends unlocked and locks again to apply (the call found again by its queue); every lock scope that awaited a call request is rewritten to take the request out of the scope.
4. A unit test (desktop) scans desktop/src for call_slot() lock scopes and fails on any .await in them but an allow-list of local ones; the lock logs how long a holder made others wait (harness).
5. A dev-hooks delay for named call requests (OST_SLOW_CALL_REQUESTS) to check live on linuxlt that a slow lobby poll and share start don't hold up roster and renegotiation handling.
6. Tests on a build box, clippy, PR, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03: TASK-0478/0480/0481 merged (197c890b), so outgoing.rs/incoming.rs are free to change now. TASK-0489 moved cancel_placing out of CallSlot (CallSlot::busy reads cancel_placing()).

- 2026-12-04 (perf-callslot): library: src/calling/call_request.rs (Request<T>, Op<C,T> with Applied::Then steps, OpQueue, the OST_SLOW_CALL_REQUESTS dev hook); OutgoingCall/ActiveCall *_request and *_op handles, the old async names kept as wrappers for the net tests; answer_renegotiation split into prepare (the re-answer made from the session), send (LocalAudio::prepare + the POST), apply (the old session lets the camera go), then the new session connects without the call and is installed. State an event may look for (Call me, a room, invitees, our content session, a share waiting for its answer) is set when the request is prepared and taken back if it fails.
- Desktop: queued_op / outgoing_op / active_op / media_op (the call's turn, prepare under the slot lock, send unlocked, apply under it, the call found again by its queue) and outgoing_request; every lock scope that awaited a call request rewritten (backend.rs, content_share.rs, presenting.rs, call_waiting.rs); a forked call's early attach (probe_video) sent without the slot, Accept waiting on a small ringing_probe lock instead; consult_ended no longer resumes under the lock (resume_first after letting go). CallSlotLock logs waits and holds of 200 ms or more with where.
- call_slot_scopes test (desktop/src/call_slot_scopes.rs) reads desktop/src/*.rs for lock scopes and fails on any await in them but lock/stats/seed_roster (seed_roster: TASK-0497 takes its participants request out).
<!-- SECTION:NOTES:END -->
