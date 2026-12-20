---
id: TASK-0897
title: >-
  A held main meeting takes the meeting's capability updates (a breakout room
  visit)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T04:35:00Z'
updated_date: '2026-12-19T10:02:00Z'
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
- [x] #1 A capability update (reactions, chat, cameras, mics...) that arrives while the main meeting is held for a breakout room is applied to the held main call
- [x] #2 Returning from the room shows the main meeting's current capabilities (React available or not as the meeting allows now)
- [x] #3 A test covers an update while held, then the return
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The held main meeting's capability updates (Allow reactions, attendee restrictions, the lock...) are applied to the held call (apply_capability, as call_waiting::held_event does for its held calls), so the way back (leave_room's JoinedView::of(&main), then show_joined) shows the meeting's current capabilities. Tests: outgoing_net_tests a_held_meeting_takes_its_capability_updates_and_comes_back_with_them (an update while held, then the return) and the held-main source guard in a_held_main_meetings_role_change_is_kept_and_never_overwritten. Delivered in the same PR as #425's other Codex follow-ups.
<!-- SECTION:FINAL_SUMMARY:END -->
