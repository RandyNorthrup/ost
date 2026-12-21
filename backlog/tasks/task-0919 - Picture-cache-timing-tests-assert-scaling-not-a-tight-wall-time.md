---
id: TASK-0919
title: Picture cache timing tests assert scaling, not a tight wall time
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-20T16:24:00Z'
updated_date: '2026-12-20T16:58:00Z'
labels:
  - tests
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0887's photo_cache_sweeps_5000_pictures_in_under_a_second flaked on a busy CI runner (1.0128 s against its 1 s limit, failing #613), and photo_cache_forgetting_5000_pictures_is_quick has a 200 ms bound of the same kind. Assert the algorithm instead: 10x the pictures take no more than about 15x the time (a quadratic regression takes about 100x), with only a generous absolute bound for a busy runner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The sweep and forgetting tests compare 5,000 pictures' time with 500's (best of a few runs) and allow at most 15x, with an absolute bound of a few seconds
- [x] #2 Red-drilled: a quadratic sweep and the old quadratic forgetting scan each fail their test
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ghbuild (CI's container), filter photo_cache_: the fix 8 passed, 0 failed; clippy clean.
- Red drill A (a quadratic step in the sweep: a scan of the pictures so far per file): photo_cache_sweep_time_grows_with_the_cache_not_its_square FAILED, 500 in 61 ms, 5000 in 2.58 s (42x; under the 5 s bound, so only the ratio caught it).
- Red drill B (the old forgetting scan, keys.iter().any per URL): photo_cache_forgetting_time_grows_with_the_cache_not_its_square FAILED, 500 in 2.7 ms, 5000 in 140 ms (52x).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The picture cache's two timing tests now assert how the time grows, not a tight wall time: 5,000 pictures may take at most 15 times what 500 take (best of a few runs), so a quadratic step (about 100x) fails and a busy runner doesn't. Absolute bounds left are generous (5 s sweep, 1 s forgetting). Red-drilled on ghbuild: a quadratic sweep (42x) and the old quadratic forgetting scan (52x) each fail their test; the fix passes 8/8 photo_cache_ tests; clippy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
