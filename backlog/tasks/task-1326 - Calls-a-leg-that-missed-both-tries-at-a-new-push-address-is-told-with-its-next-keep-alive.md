---
id: TASK-1326
title: >-
  Calls: a leg that missed both tries at a new push address is told with its
  next keep-alive
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T17:12:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When OST's push address changes, a call's leg is told with one request and one retry 3 s later (TASK-1042). If both fail, the leg keeps sending the call's own updates (its end, a hold, a re-offer) to the old address until the address changes again: its keep-alive is empty. Teams 26334 does the same. OST can do better at no cost: while the leg hasn't taken the newest address, its keep-alive carries the callbacks there instead of nothing. (A conversation's keep-alive is the whole request already, so it makes up for a missed move by itself, TASK-1043.) Found while reading TASK-1042's code; how often it happens isn't measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While a leg hasn't taken the newest push address it was asked for, its next keep-alive sends the callbacks at that address; once that is answered, the keep-alives are empty again
- [ ] #2 An address that changed again meanwhile is never sent, and nothing goes once the call ended
- [ ] #3 Tests on a paused clock and against the mock server, each red in its drill
<!-- AC:END -->
