---
id: TASK-0538
title: >-
  1:1 call: a share running when the call moves to Teams' mixer (hold) stops
  reaching the other side
status: To Do
assignee: []
created_date: '2026-12-04T19:40:00Z'
labels:
  - calling
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found live on Teams desktop 26334 (testpc1), TASK-0523 work, 2026-12-04: OST places the call, shares its screen (Teams offers Take control), holds and resumes. The hold moves the call to Teams' mixer (incoming.rs answers the move as a meeting with a fresh WebRtcAudioSession). The camera is handed to the new session (set_camera), but the share isn't: the fresh session starts with share None, the old session's sender is dropped with it, and OST's UI still says sharing=true. Teams shows nothing of the share after the resume; starting the share again works (TASK-0504 run C/E: a share started after the hold reaches Teams). A re-described UpdateMediaDescriptions after the resume doesn't help: is_sharing() is false on the new session.

Built so far: the move, the mixer's description link and the 406/491 retry (TASK-0504); the camera handover in handle_reoffer (incoming.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A share that is on when a 1:1 call moves to Teams' mixer keeps reaching the other side after the move (live on Teams desktop 26334 and 26304)
- [ ] #2 If it can't be carried over, the share ends visibly in OST's UI (no sharing=true with nothing sent)
<!-- AC:END -->
