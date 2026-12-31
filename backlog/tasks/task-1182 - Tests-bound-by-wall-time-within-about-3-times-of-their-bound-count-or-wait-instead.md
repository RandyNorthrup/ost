---
id: TASK-1182
title: >-
  Tests bound by wall time within about 3 times of their bound count or wait
  instead
status: Done
assignee:
  - '@tests-agent'
created_date: '2026-12-26T02:55:00Z'
updated_date: '2026-12-31T03:20:00Z'
labels:
  - tests
  - rust
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1181 listed the tests that bound wall time (its notes, 2026-12-26). Six of them are within about 3 times of their bound, so a busy or instrumented runner can break them, as it broke the picture cache tests. None has failed yet. Each should count its work, use a paused or simulated clock, or wait for its event with a generous deadline that only matters on failure.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 src/calling/webrtc_audio_tests.rs a_keyframe_leaves_the_forwarder_spread_not_as_one_burst: the spread is checked by the packets' own send times (or the pacer's schedule), not by real UDP arrival within 20-50 ms
- [x] #2 desktop/src/ka_sandbox.rs a_silent_sandbox_is_killed_at_the_deadline: the kill is asserted by its cause (the deadline), with a bound well above the 200 ms limit plus the 5 s grace
- [x] #3 src/calling/turn_tests.rs a_refused_refresh_is_tried_again_before_the_allocation_ends and refreshes_count_from_the_grant_not_from_the_call: the refresh times are read on a paused clock, or from the schedule, not against 4 s and 3.2 s of real time
- [x] #4 src/api/client_net_tests.rs background_work_waits_for_a_closed_gate_then_goes_on: the wait (1 s plus up to 2 s random) is checked with the random part fixed, or against a generous bound
- [x] #5 src/calling/rtx_tests.rs nacks_for_numbers_never_sent_cost_a_few_steps_each: the steps are counted, not timed against 1 s
- [x] #6 Each change red-drilled: the old slow or wrong behaviour put back fails the new check
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27: two have failed under load since, so "None has failed yet" no longer holds.
- a_keyframe_leaves_the_forwarder_spread_not_as_one_burst (#1) went red once under load, as an agent reported; no figures were kept.
- One more test of the same kind, not in the list above: desktop/tests/card_markdown.test.mjs, "deeply nested link-shaped text is read in linear time". It failed with "took 950 ms" on the laptop at load 12 (about 02:05 UTC); alone at load 3.7 all 11 tests of the file pass. It should compare the work for two lengths, or count steps, instead of timing one.
2026-12-31, on main 8efade1903 (d043cda8cf), on a cloud machine with 4 cores: 5,310 engine and 1,910 desktop tests pass, both Clippy runs are clean, and the changed tests passed 25 times over beside three busy loops a core.
- #1: the test runs on Tokio's paused clock and reads the send time each packet carries. For that the video forwarder takes the time from Tokio's clock, which is std's own in a build of the app.
- #2: run_inner gives how the child ended beside its result; the test asserts the reason, the parent's message and SIGKILL. Its 30 s only end a hang.
- #3: both tests run over an in-memory stream on the paused clock and assert the moments of the refreshes.
- #4: the random part is fixed in that test, which waits 1.5 s of paused time. Found on the way: the random part was never over 1,249 ms, and loops woken together got nearly the same. It is random between 250 ms and 2 s now, as meant (waiters_leave_a_gate_spread_over_up_to_two_seconds).
- #5: the lookups' steps are counted, 2 to 20 for each number.
- The card's link reader (card_markdown.test.mjs, noted on 2026-12-27): the test compares the characters read for a text and for one twice as long.
- #6, each red alone: no pacing; one burst; the retry at the usual time instead of early; refreshes counted from the call; the wait without its random part; the old random part; a lookup from the front, counted and with its count hidden; the deadline a minute later; the child not killed. For the card a quadratic and an exponential reader.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The tests that timed themselves against a tight bound count their work or run on a paused clock now, so a busy machine can't turn them red. Each still fails when the behaviour it guards is taken out. One of them hid a fault: background reads that wait while the chat service asks for a pause were meant to start again spread over up to two seconds, but came back nearly together. They are spread now.
<!-- SECTION:FINAL_SUMMARY:END -->
