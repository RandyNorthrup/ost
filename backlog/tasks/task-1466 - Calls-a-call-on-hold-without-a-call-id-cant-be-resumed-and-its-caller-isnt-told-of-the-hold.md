---
id: TASK-1466
title: >-
  Calls: a call on hold without a call id can't be resumed, and its caller isn't
  told of the hold
status: To Do
assignee:
  - '@calls-agent'
created_date: '2027-01-01T04:08:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A call on hold is looked up by the service's call id (debugContent.callId of its invitation). That id is the service's debug information, so nothing promises that it's there; OST's queue for the call's requests is always there and is its own.

For an answered 1:1 call without an id, read from the code (call_waiting.rs on main at d1c55af455, not seen live):

1. It can't be resumed by hand. The bar of calls on hold hands over an empty id, and resume_held_call finds no such call ("that call isn't held" in the log). It comes back only when the other call ends.
2. Taking a waiting call over it doesn't ask the service to hold it (holds_first wants the id). Our own side is held all the same: mic, camera and share stop. The other side isn't told, and hears silence instead of being shown on hold.

How often it happens: never in the logs we have. All 24 incoming calls whose invitation is in the kept logs (2026-12-25 to 2026-12-27, calls between our test accounts) had an id. Calls from a phone number, from personal accounts and the older form of the invitation aren't among them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Resume, Merge and Leave of a call on hold find it by its queue, and a call without an id is resumed from the bar of calls on hold
- [ ] #2 A waiting call taken over an answered 1:1 call without an id asks the service to hold that call first, as for one with an id
- [ ] #3 Two calls on hold that both have no id are told apart in the bar and by each action
- [ ] #4 Tests for each of these with calls without an id; each red on the old code
<!-- AC:END -->
