---
id: TASK-1432
title: >-
  Tests: the check that no test asks the network accepts a build without
  function names
status: Done
assignee:
  - '@tests-agent'
created_date: '2026-12-31T12:23:00Z'
updated_date: '2026-12-31T15:15:00Z'
labels:
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
a_request_no_test_server_answers_fails_its_test (TASK-1250) failed three times out of three on a build machine that keeps only line tables as debug info, to save disk. The message of a refused request names the function that asked, read from the backtrace; there it says "?". The test takes the missing name for a fault.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shown by one build with line tables only and one with full debug info where the missing name comes from
- [x] #2 The test passes in a build whose backtraces don't name our functions, and says so
- [x] #3 In a build that names them it still fails when the message doesn't name the function that asked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The test in two builds of one commit: full debug info and line tables only, with the backtrace.
2. Let the function that asks tell whether the build names it; want the name only then.
3. The test as it was and with the name taken out, in both builds.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests only, 31 December 2026.
- #1: the same commit built twice on one machine with Rust 1.93.1. With full debug info the message names a_request_no_test_server_answers_fails_its_test::ask_teams. With line tables only it says "?": the function that asks stands in the backtrace as "{async_fn#0}", without its name.
- #2: the function that asks looks first whether this build's backtrace names it. With line tables only the test passes and prints that there is no name. The test as it was fails there.
- #3: in the build with full debug info, with the name taken out of the message, the test fails.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The check that no unit test asks the network passes on a build machine that keeps only line tables as debug info. In a usual build a refused request's message still has to name the function that asked.
<!-- SECTION:FINAL_SUMMARY:END -->
