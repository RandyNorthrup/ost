---
id: TASK-1257
title: A recording question from the last call stays open in the next one
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T03:02:00Z'
updated_date: '2026-12-27T03:06:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a call ends, or another call takes its place, OST's recording consent question ("Do you agree to the use of your audio and video?") and what waited on its answer stay open. Its Yes and No answer the call that is current when pressed, so a question left over from the last meeting, answered with Yes in the next one, agrees to a recording there that nobody asked about. Teams asks again in the call that needs it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The question, the starter's question and what waited on them close when the call ends or another call takes its place, and closing sends no answer
- [x] #2 A question left over from call A can't be answered for call B: no answer reaches the backend, whichever of the call's state and its thread changes first
- [x] #3 A test fails without the change (red drill: the thread change not handled)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (on main 4e2f85e8f): RecordingConsent.qml closes the question and the starter's question and drops what waited on them (pendingAction, afterContinue) when callState becomes "" or "ended", or when callThreadId moves off the thread the question was asked in; closing sends no answer (dropQuestions only closes; recordingConsent runs from onConfirmed/onCancelled only); answerForTest presses only an open question. The same call going from connecting to connected keeps it.
#1: tst_recording_consent_call_end.qml test_the_call_ends_the_question_closes, test_no_call_left_the_question_closes, test_another_call_takes_its_place_the_question_closes, test_the_starters_question_closes_and_nothing_starts (the starter's continuation not run after the end); test_the_same_call_connecting_then_connected_keeps_it. 9/9 PASS (tools/ci/qml-tests.sh, Qt 6.11 laptop, 2026-12-27).
#2: test_a_question_from_call_a_cant_answer_for_call_b, rows "state first" and "thread first": a press in call A is counted first (recordingConsent once on the stand-in), then with B in A's place Enter (Yes had the focus), a click where Yes was and answerForTest(true) give 0 recordingConsent calls.
#3: red drill, dropQuestions taken out of onCallThreadIdChanged: 3 FAIL (both rows and the thread test); without the change at all: 4 FAIL of the first five.
Seen live 2026-12-27 01:28 UTC (0.6.9 candidate): at a new call's connect the question was already open from the call before.
<!-- SECTION:NOTES:END -->
