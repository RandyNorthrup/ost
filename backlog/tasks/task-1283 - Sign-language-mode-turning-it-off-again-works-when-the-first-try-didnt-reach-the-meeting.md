---
id: TASK-1283
title: >-
  Sign language mode: turning it off again works when the first try didn't reach
  the meeting
status: To Do
assignee: []
created_date: '2026-12-27T05:39:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
sign_language_state_op (src/calling/outgoing.rs) forgets the published state's id before its removal is answered. When the removal fails (no network, refused, no link for it), the meeting goes on showing you as signer or interpreter; turning the mode off again sends nothing, and turning it on again publishes a second state beside the first. The window isn't told either: set_sign_language_state (desktop/src/backend_calling.rs) only writes a log line. Found by reading while TASK-0657.07's tests were written; not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The state's id is kept until its removal is answered: after a failed removal, turning the mode off again sends the removal of that state, and turning it on again or changing the role removes it first
- [ ] #2 A state the service says is already gone counts as removed
- [ ] #3 When the change didn't reach the meeting, the person sees it the way Teams tells it (read in its code, named in the notes); the mode is never shown as off while the meeting still has the state
- [ ] #4 Tests against the mock service for a refused, an unanswered and a repeated removal, each with a red drill
<!-- AC:END -->
