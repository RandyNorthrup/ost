---
id: TASK-1031
title: >-
  A first sign-in waits minutes because OST counts each refused read as a new
  backoff step (0.6.4)
status: In Progress
assignee: []
created_date: '2026-12-23T14:14:00Z'
labels:
  - 0.6.4
  - chat-service
  - throttle
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
0.6.3, fresh sign-in as OST Test 3 (2026-12-23 13:21 UTC): the chat list names its group chats by reading their members, four at a time. The chat service refused four reads at once (Retry-After 9 s). The chat gate counted each refusal as a new step of the backoff, so when the names retry 0.1 s after the 9 s refused again without a Retry-After, the gate held every chat-service call for 136-144 s (steps 5-8). The 113 thread requests in the log were mostly calls the gate refused locally (51 were sent). The names left unread stayed Unknown for the whole session: nothing read the list again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One backoff step per hold: refusals answering calls sent before or during a running hold keep that hold step; a longer Retry-After during a hold still extends it
- [ ] #2 The names reads stop while the gate holds longer than it waits out (2 s); names read so far are kept and the list is returned without waiting
- [ ] #3 After such a hold the list is read once more a few seconds after the hold ends (once per hold, same sign-in), its names read one chunk of four a second
- [ ] #4 Tests and red drills for both commits; CHANGELOG line
- [ ] #5 Live on testpc1 (test3 fresh sign-in): no hold longer than the service asked or one step; the first chat loads within seconds
<!-- AC:END -->
