---
id: TASK-1134
title: >-
  The call's Meeting options answer is shown only for the meeting it was asked
  for
status: To Do
assignee: []
created_date: '2026-12-25T04:28:00Z'
updated_date: '2026-12-25T10:47:00Z'
labels:
  - calling
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a meeting, Controls ▸ Meeting options reads the meeting's options (and an Apply saves them) in the background; the answer is set on the call (load_controls → set_call_controls_json) whatever the call is when it arrives. After a move to another meeting (a breakout room, back to the main meeting, a new call) a late answer for the meeting left shows its options in the new meeting's dialog, and an Apply from there starts from another meeting's values. Found in the third review of #954 (TASK-1091); on main since the dialog was added.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The call's options answer (a read or an Apply, success or failure) names its meeting and is shown only while that meeting is the call's; another meeting's is dropped and logged
- [ ] #2 A test: an answer for meeting A arriving while the call is in meeting B leaves B's dialog as it was; B's own answer is shown; red by a drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch task-1134-options-answer-meeting (af52f3048, 7fec92927; local until the release is out). Untested on purpose, said here: the clearing of call_controls_json in reset_meeting_view (every join and move, a failed move's return and a held call brought back go through it) needs the call's Qt object, so no unit test reaches it; the answer's choice (shown, dropped, dropped and told) is a pure function in backend_calling_logic.rs with a test for each case and drills. A failed Apply dropped because the call has left its meeting shows the call window's notice in Teams' words ("Some of the meeting options failed to save. Try again later.") with the meeting's title when known; a dropped read or success stays silent.
<!-- SECTION:NOTES:END -->
