---
id: TASK-0897
title: >-
  A held main meeting takes the meeting's capability updates (a breakout room
  visit)
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-19T04:35:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex on #425 (TASK-0642), triaged as a follow-up: if a meeting capability such as Allow reactions changes in the main meeting while its organizer is in a breakout room, the held main call keeps only recorder information (backend.rs held-main path returns before apply_capability). On return, leave_room() builds JoinedView from the held call's stale capability and show_joined() republishes it without fetching the current meeting options, so React stays available after reactions were disabled (or unavailable after they were enabled) until another capability update arrives. call_waiting::held_event() already applies capability updates to its held calls; the held main meeting should do the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A capability update (reactions, chat, cameras, mics...) that arrives while the main meeting is held for a breakout room is applied to the held main call
- [ ] #2 Returning from the room shows the main meeting's current capabilities (React available or not as the meeting allows now)
- [ ] #3 A test covers an update while held, then the return
<!-- AC:END -->
