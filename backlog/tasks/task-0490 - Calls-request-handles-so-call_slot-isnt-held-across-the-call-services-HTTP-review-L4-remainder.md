---
id: TASK-0490
title: >-
  Calls: request handles so call_slot() isn't held across the call service's
  HTTP (review L4 remainder)
status: To Do
assignee: []
created_date: '2026-12-03T11:56:00Z'
updated_date: '2026-12-03T16:20:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03: TASK-0478/0480/0481 merged (197c890b), so outgoing.rs/incoming.rs are free to change now. TASK-0489 moved cancel_placing out of CallSlot (CallSlot::busy reads cancel_placing()).
<!-- SECTION:NOTES:END -->
