---
id: TASK-1134
title: >-
  The call's Meeting options answer is shown only for the meeting it was asked
  for
status: Done
assignee:
  - '@claude-callbar'
created_date: '2026-12-25T04:28:00Z'
updated_date: '2026-12-25T21:16:00Z'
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
- [x] #1 The call's options answer (a read or an Apply, success or failure) names its meeting and is shown only while that meeting is the call's; another meeting's is dropped and logged
- [x] #2 A test: an answer for meeting A arriving while the call is in meeting B leaves B's dialog as it was; B's own answer is shown; red by a drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch task-1134-options-answer-meeting (af52f3048, 7fec92927; local until the release is out). Untested on purpose, said here: the clearing of call_controls_json in reset_meeting_view (every join and move, a failed move's return and a held call brought back go through it) needs the call's Qt object, so no unit test reaches it; the answer's choice (shown, dropped, dropped and told) is a pure function in backend_calling_logic.rs with a test for each case and drills. A failed Apply dropped because the call has left its meeting shows the call window's notice in Teams' words ("Some of the meeting options failed to save. Try again later.") with the meeting's title when known; a dropped read or success stays silent.

Built so far (#999): PR #999, branch task-1134-on-main at 569e021cd (four commits on main; the earlier local branch task-1134-options-answer-meeting is superseded by it).
- #1: the answer names its meeting by main's meeting_key and is set only while still_that_meeting (backend_calling_logic.rs) says that meeting is the call's; another meeting's is dropped and logged. options_answer(still, apply, failed) chooses shown / dropped / dropped and told; in_call makes "still that meeting" false once the call has ended. A dropped failed Apply is told in Teams' words, in the call window's notice while it is visible, else in the main window's error toast (options_not_saved.mjs place()).
- #2: calling_logic::tests a_meeting_options_answer_is_shown_only_in_its_own_meeting (A's answer while in B leaves B's dialog, B's own is shown), a_failed_apply_for_a_meeting_left_is_told_and_nothing_else_is, after_the_call_has_ended_a_failed_apply_is_told; tst_options_not_saved.qml and options_not_saved.test.mjs for the place.
- Checks at 569e021cd on GitHub: harness-tests base run 51833489253 BASE OK (5656 run, 0 failed); drill d1134a (run 51833529465: the meeting check removed and DropAndTell made Drop) RED in a_meeting_options_answer_is_shown_only_in_its_own_meeting and a_failed_apply_for_a_meeting_left_is_told_and_nothing_else_is (and after_the_call_has_ended_a_failed_apply_is_told, its tell gone too); drill d1134b (run 51833631187: in_call removed) RED in after_the_call_has_ended_a_failed_apply_is_told only; qml-tests run 51838352819 2 of 2; qmllint run 51841181994 0 above the baseline; clippy run 51842715162 clean; quick-check green.
- Not tried live: no breakout room or meeting move was driven against Teams; the tests stand in for an answer arriving late. Still untested on purpose (as above): the clearing of call_controls_json in reset_meeting_view needs the call's Qt object.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The call's Meeting options answer now names its meeting (main's meeting_key) and is shown only while that meeting is the call's; another meeting's answer is dropped and logged, and a failed save for a meeting you have moved on from, or after the call ended, is told where you are, in Teams' words. Both criteria are met by PR #999 (569e021cd): unit tests for every case of options_answer and still_that_meeting, a QML test and its Node twin for where the notice goes, red by drills d1134a and d1134b against a green base (runs 51833529465, 51833631187, 51833489253). Nothing of the task is left. Not tried live against Teams (no breakout room or meeting move driven); the clearing in reset_meeting_view has no unit test because it needs the call's Qt object.
<!-- SECTION:FINAL_SUMMARY:END -->
