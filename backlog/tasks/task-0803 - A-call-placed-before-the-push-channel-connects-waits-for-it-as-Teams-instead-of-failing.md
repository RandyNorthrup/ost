---
id: TASK-0803
title: >-
  A call placed before the push channel connects waits for it, as Teams, instead
  of failing
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-14T03:43:00Z'
updated_date: '2026-12-14T04:08:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call placed in the first seconds after OST starts, before the Trouter push channel has connected, ends at once with "group call ended: Push channel is not connected" (found by the TASK-0492 agent). Teams lets you call straight away. OST should wait for the push channel (the window showing Calling… / connecting) or connect it on demand, then place the call, and never fail it outright.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A call (1:1 or group) placed before Trouter has connected waits for the push channel and is then placed, with the call window showing its calling state meanwhile
- [ ] #2 If the push channel cannot connect within a bounded wait, the call fails with a clear message, not at once
- [ ] #3 A test places a call before Trouter connects and shows it goes through once the endpoint appears; answering an incoming call and the live roster use the same wait
- [ ] #4 Live check: OST starts and places a call at once, as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. trouter: ENDPOINT_WAIT const + wait_for_endpoint(timeout) on a Notify signalled where CURRENT_ENDPOINT is published (and by test_endpoint::set); endpoint_for_call() for call signalling (tests may shorten its wait per thread)
2. Call sites: start_tagged (all placed calls and joins, Leave stops the wait), resolve_meeting_id, keep_conversation, incoming answer (endpoint passed into the sync local_participant builders), live roster subscribe
3. Desktop: check the call window keeps its calling/connecting state while the call waits (state is set before the spawn; nothing ends it early)
4. Tests: wait unit tests, a call placed before the endpoint goes through once it appears, bounded failure, Leave stops the wait; existing immediate-failure tests updated
5. Remote test run via wslbuild, PR, CI, Codex
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams (~/teams-26304, calling-pluginless): each call request's dispatcher runs a `[waitForTrouter]` step, `signalingSession.ensureMessageChannelReady` → `getTrouterUrlAsync()`. That is a deferred promise settled only when Trouter connects (or rejected when it stops or resets), with no limit of its own. Trouter's connect attempts time out at 20 s (`trouterConnectTimeoutInMs: 2e4`). `trouterReadyTimeoutInMs: 6e4` is in the config defaults, but nothing reads it.
- OST: `trouter::wait_for_endpoint(timeout)` on a Notify signalled where CURRENT_ENDPOINT is published (and by `test_endpoint::set`). `endpoint_for_call()` waits up to `ENDPOINT_WAIT` = 30 s: one hung 20 s connect attempt plus the retry. After that the call fails with "Push channel didn't connect in time".
- Wired into start_tagged (every placed call and join; Leave stops the wait as "Call cancelled"), resolve_meeting_id, keep_conversation, incoming answer (the endpoint is passed into the sync local_participant builders; the ringing probe stays immediate) and LiveRoster::subscribe_as.
- Desktop unchanged: the call state (calling / connecting) is set before the spawned placement, so the window shows it during the wait, and nothing ends a call still calling or connecting.
- Known edge: hanging up while an answer waits doesn't stop it (answer() takes no cancel, as before). That only matters if the socket drops just as the call rings.
- Tests: cargo test --lib -- calling:: trouter:: on testpc1, 994 passed, including the 11 new or updated ones.
<!-- SECTION:NOTES:END -->
