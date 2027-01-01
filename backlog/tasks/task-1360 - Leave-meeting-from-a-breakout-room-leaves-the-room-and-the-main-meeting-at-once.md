---
id: TASK-1360
title: >-
  Leave meeting from a breakout room leaves the room and the main meeting at
  once
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-27T23:46:00Z'
updated_date: '2026-12-28T00:36:00Z'
labels:
  - calls
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When an organizer joins a breakout room, OST keeps the main meeting on hold behind it. Leave meeting there leaves both. CallBackend::leave_room (desktop/src/backend_calling.rs) hung up the room's call first, waited for the answer, and only then hung up the main meeting's.

If the room's hang-up is slow to answer and OST is quit meanwhile, the main meeting's leave is never sent: you stay in the meeting for the others until the service notices. With TASK-1153 the exit waits for calls still being left, but at most three seconds, so a slow room can still cost it.

Found while fixing the same pattern in TASK-1153's exit (#1170).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Leave meeting sends the main meeting's hang-up without waiting for the answer to the room's, and the window closes once both are answered
- [x] #2 Leave room and Resume work as before: the room is left first, then the main meeting comes back
- [x] #3 A test where the room's hang-up isn't answered, red when the two go one after the other
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The two hang-ups in one function of call_handover_logic.rs, sent together.
2. leave_room calls it for Leave meeting; the way back to the main meeting keeps its order.
3. A test over the local test server, with a drill.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The two hang-ups are in leave_room_and_main (call_handover_logic.rs), sent together; CallBackend::leave_room uses it for Leave meeting. Leave room and Resume keep the old order: that path is unchanged, checked by reading and by the suite, not by a test of its own.

Tested on a cloud build of 15b786dfa: 1842 tests pass, clippy and fmt clean, the new test ten times in a row. Drill, the two one after the other again: only the_main_meetings_leave_waits_for_no_answer_to_the_rooms fails, at "the main meeting's hang-up went out, the room's still unanswered". Not tried in a live meeting.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Leave meeting from a breakout room hangs up the room's call and the main meeting's at the same time, so quitting OST while the room is slow to answer no longer leaves you in the main meeting. The way back to the main meeting has the same gap; it is filed as a task of its own and not changed here.
<!-- SECTION:FINAL_SUMMARY:END -->
