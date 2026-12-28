---
id: TASK-1125
title: 'Calls: a new call starts with an empty roster, not the last meeting''s'
status: Done
assignee:
  - '@calls'
created_date: '2026-12-24T23:37:00Z'
updated_date: '2026-12-26T12:35:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After a meeting ends, the next call (a 1:1 placed right after) still has the meeting's roster in rust().roster and call_roster_json: place_and_show never clears them (the same since v0.6.0).

What it does now:
- Give control looks the person up by MRI in that roster first (presenting_logic.rs control_roster), so give names the person's number from the meeting, not the 1:1's: the dry run of 2026-12-24 (23:19:56 UTC, test accounts) sent control to the meeting's source 1704 instead of the 1:1 peer's 60967; the peer still took it, and OST ended it 10 s later (reason 4). It fails closed.
- invite_checked (backend_calling.rs) refuses to add someone who was active in the last meeting.
- The window shows the roster only in meetings, and nothing is sent from it.

The change: clear the roster and call_roster_json when a call is placed or shown (place_and_show), so each call starts from its own roster. Do it after the call-links work (#949) lands, which touches the same backend files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A 1:1 placed right after a meeting gives control to the 1:1 peer's own source, not to that person's source in the meeting
- [x] #2 Inviting someone who was in the last meeting into the next call isn't refused for that reason
- [x] #3 A test places a call after a meeting's roster was set and finds the roster and call_roster_json empty until the new call's own roster comes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Clear the roster, its JSON and the raised hand when a call is placed (place_and_show) or answered (answer_rung), after the meeting policy reset.
2. Move the clear and the invite check into calling_logic so they are unit-tested.
3. Tests: meeting then 1:1 give names the 1:1 source; invite of someone from the last meeting not refused; a held meeting roster comes back.
4. Red drill on a box; merge-tree with #949 head.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Clear moved from the answer to the ring: a room ringing into a meeting hears who is there before it is answered, and answer_rung reads that back. Group calls clear at their join as before; call waiting clears at the second call answer as before.

- 2026-12-25: the fix is on branch task-1125-roster (6c8693e64), with the give-control fix after it (619325954); not on main yet. Its PR comes after #996 (0.6.7 into main), before the answered-call mute stack.

Built so far (#1002): d9dfd2683 on task-1125-roster (rebased onto main 7659cc572; was 6c8693e64). start_call_roster empties the roster, call_roster_json and the raised hand when a call is placed (after the meeting policy reset), when it rings (incoming and a room's ring) and for a transfer's replacement before its answer; not at the answer. The invite check is calling_logic's invite_adds_nothing. Tests: a_rung_calls_roster_starts_when_it_rings_and_outlives_the_answer, inviting_someone_from_the_last_meeting_isnt_refused (backend_calling_logic.rs), the_next_one_to_one_gives_control_to_its_own_source (presenting_logic_tests.rs), a_held_meetings_roster_comes_back_after_a_call_that_started_empty (call_waiting_logic_tests.rs).

State check 2026-12-26 (main e61ddf69b): the code is on main through #1002 (9a28d99f9). Each test passed in #1002's Build and test (run 51865806114, job 160351419943):
- #1: backend::presenting::logic::tests::the_next_one_to_one_gives_control_to_its_own_source.
- #2: backend::calling_logic::tests::inviting_someone_from_the_last_meeting_isnt_refused.
- #3: the same test (after a meeting's roster: fresh_call_roster gives "[]" and the roster is empty, an invite isn't refused), backend::calling_logic::tests::a_rung_calls_roster_starts_when_it_rings_and_outlives_the_answer and backend::call_waiting::logic::tests::a_held_meetings_roster_comes_back_after_a_call_that_started_empty.
Nothing is open.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A new call starts with an empty roster instead of the last meeting's: a 1:1 placed after a meeting gives control to its own peer's source, and inviting someone who was in the last meeting isn't refused. On main through #1002 (9a28d99f9), with tests for each criterion.
<!-- SECTION:FINAL_SUMMARY:END -->
