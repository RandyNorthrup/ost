---
id: TASK-1432
title: >-
  Tests: the check that no test asks the network accepts a build without
  function names
status: In Progress
assignee:
  - '@tests-agent'
created_date: '2026-12-31T12:23:00Z'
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
- [ ] #1 Shown by one build with line tables only and one with full debug info where the missing name comes from
- [ ] #2 The test passes in a build whose backtraces don't name our functions, and says so
- [ ] #3 In a build that names them it still fails when the message doesn't name the function that asked
<!-- AC:END -->
