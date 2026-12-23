---
id: TASK-1029
title: >-
  A chat opened while the chat service holds calls loads when the hold ends
  (0.6.x)
status: To Do
assignee: []
created_date: '2026-12-23T13:51:00Z'
labels:
  - compose
  - 0.6.4
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On 0.6.3 a chat opened while the chat service throttles (a 429 seconds into a first sign-in, the gate holding calls up to 144 s) stays empty until another chat is opened: the open chat's page is refused during the hold, and its load's error only sets the status line. Seen live 2026-12-23 13:23 UTC on testpc1 (OST Test 3). Main asks again by itself since issue #671; this is a small part of that for 0.6.4, its names and behaviour kept close so the merge-back takes main's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open chat's failed load is asked for again by itself: after a throttle when the hold ends (Retry-After, a little spread), after an error that may pass 5, 15, 30 and 60 s on, then no more
- [ ] #2 Never for a chat no longer open, never two loads of one chat at once, never after a sign-out or under another sign-in, never for an error waiting won't change (403, 404)
- [ ] #3 The status line clears once the load works
- [ ] #4 Tests: throttled then fine, chat left while waiting, signed out while waiting, 403 not asked again; a red drill
<!-- AC:END -->
