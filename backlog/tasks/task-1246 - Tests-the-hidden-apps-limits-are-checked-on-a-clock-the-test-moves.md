---
id: TASK-1246
title: 'Tests: the hidden app''s limits are checked on a clock the test moves'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T01:54:00Z'
updated_date: '2026-12-27T01:54:00Z'
labels:
  - tests
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/tests/app_host.test.mjs, "a hidden app may make only the calls Teams allows then, and not too many", fails now and then on a busy machine ("one violation"): the nine calls it makes must fall within one of the host's rounds, 200 ms of real time. Seen 2026-12-27 in three local checks of branches that do not touch it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The test's result does not depend on how fast the machine is
- [x] #2 It still fails when the limit, the number of violations or the window is taken out of app_host.js
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The host in the test's sandbox gets a clock that the test moves. 2. The rounds, the window and the limit checked on it. 3. Drills, and a slow machine imitated on the old and the new test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: handClock in app_host.test.mjs stands in for the sandbox's performance and setTimeout, and stands still until the test lets time pass; app_host.js is unchanged. With 60 ms of real time added to every call, main's test fails with "one violation", the same words as in the three checks, and the new one passes.

#2: taken out of app_host.js one at a time, each turns this test red and no other: the limit (no cacheEvict), the number of violations ("one violation"), the window ("never 3 calls in a minute"), the count's new start after a violation (the same).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The hidden app's test runs on a clock of its own, so a busy machine no longer turns it red. It also checks now that calls more than a minute apart don't add up and that the app isn't unloaded before the round.
<!-- SECTION:FINAL_SUMMARY:END -->
