---
id: TASK-0955
title: >-
  Calls: Call and share (Ctrl+Shift+E) shares only in the call it started, never
  the next call that connects
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-22T01:09:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Main.qml callAndShare() sets shareWhenConnected and calls startCall(); it is cleared only when the call state goes to ended or empty. When start_call_with refuses (a call already ringing or connecting), the flag stays set and the next call that connects starts screen sharing (the system picker still asks). v0.6.0 and main; main only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The share is bound to the call callAndShare started; a refused start clears it
- [ ] #2 Test with a refused start and a later call; red drill: the old flag starts sharing in the later call
<!-- AC:END -->
