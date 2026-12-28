---
id: TASK-1182
title: >-
  Tests bound by wall time within about 3 times of their bound count or wait
  instead
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T02:55:00Z'
updated_date: '2026-12-27T02:10:00Z'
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
- [ ] #1 src/calling/webrtc_audio_tests.rs a_keyframe_leaves_the_forwarder_spread_not_as_one_burst: the spread is checked by the packets' own send times (or the pacer's schedule), not by real UDP arrival within 20-50 ms
- [ ] #2 desktop/src/ka_sandbox.rs a_silent_sandbox_is_killed_at_the_deadline: the kill is asserted by its cause (the deadline), with a bound well above the 200 ms limit plus the 5 s grace
- [ ] #3 src/calling/turn_tests.rs a_refused_refresh_is_tried_again_before_the_allocation_ends and refreshes_count_from_the_grant_not_from_the_call: the refresh times are read on a paused clock, or from the schedule, not against 4 s and 3.2 s of real time
- [ ] #4 src/api/client_net_tests.rs background_work_waits_for_a_closed_gate_then_goes_on: the wait (1 s plus up to 2 s random) is checked with the random part fixed, or against a generous bound
- [ ] #5 src/calling/rtx_tests.rs nacks_for_numbers_never_sent_cost_a_few_steps_each: the steps are counted, not timed against 1 s
- [ ] #6 Each change red-drilled: the old slow or wrong behaviour put back fails the new check
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27: two have failed under load since, so "None has failed yet" no longer holds.
- a_keyframe_leaves_the_forwarder_spread_not_as_one_burst (#1) went red once under load, as an agent reported; no figures were kept.
- One more test of the same kind, not in the list above: desktop/tests/card_markdown.test.mjs, "deeply nested link-shaped text is read in linear time". It failed with "took 950 ms" on the laptop at load 12 (about 02:05 UTC); alone at load 3.7 all 11 tests of the file pass. It should compare the work for two lengths, or count steps, instead of timing one.
<!-- SECTION:NOTES:END -->
