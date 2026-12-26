---
id: TASK-1172
title: A call acts only with the account it came in on or was placed with
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-25T22:04:00Z'
labels:
  - calls
  - bug
  - security
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When another account signs in while a call rings or runs, OST's requests about that call can go with the new sign-in's token. Accepting or declining a call that rang for the first account loads the call auth from the stored sign-in (`CallAuth::load` in src/calling/incoming.rs, used by accept_call and decline_call in desktop/src/backend_calling.rs and by call_waiting.rs). A running call's keep-alives and in-call requests take the stored token while it is valid too (`current_skype_token` and `live_skype_token` in src/calling/incoming.rs, the placed call's and the kept conversation's `skype_token` in src/calling/outgoing.rs). It is main's: a build that restarts when another account signs in isn't affected.

MUST BE IN before the next feature release from main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every request about an existing call (accept, decline, the waiting call, hang-up, hold and resume, mute, add people, transfer, keep-alive, roster), placed or answered, is listed with what it sends and whose token it goes with when another account has signed in while the call rings or runs
- [ ] #2 A call notes its account when its invitation arrives or it is placed, and its requests go only with that account's sign-in
- [ ] #3 When that sign-in is gone, a ringing call can't be accepted and a running call ends locally; nothing about it goes out with another account's token, and hang-up always cleans up locally
- [ ] #4 What the user sees then uses Teams' own wording, or OST's existing call-failed text when Teams has none that fits
- [ ] #5 Tests with two accounts on the stand-in server show that no request about the first account's call carries the second account's token (accept, decline, mute, hang-up), red-drilled
<!-- AC:END -->
