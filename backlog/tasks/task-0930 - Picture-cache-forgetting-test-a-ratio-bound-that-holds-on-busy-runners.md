---
id: TASK-0930
title: 'Picture cache forgetting test: a ratio bound that holds on busy runners'
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-20T22:40:00Z'
updated_date: '2026-12-20T23:29:00Z'
labels:
  - tests
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0919's photo_cache_forgetting_time_grows_with_the_cache_not_its_square failed on CI (#817, run 50685451089): 500 pictures in 736 us, 5,000 in 11.5 ms, 15.6x against its 15x bound. At those sizes cache and allocation effects push linear work past 10x. The test must keep catching a quadratic forgetting scan (measured 52x) without failing linear work on a busy runner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The forgetting test compares sizes where linear work stays well under its bound and a quadratic scan well over it, best of several runs, and passes on CI's runners
- [x] #2 Red-drilled: the old quadratic forgetting scan still fails the test
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The forgetting test now times 1,000 and 10,000 pictures (best of 7 each) against a 30x bound; the sweep test keeps 500/5,000 with its bound raised from 15x to 25x. On a GitHub runner, 12 samples each: forgetting 11.3-11.5x, sweep 11.0-12.6x (run 50692215867). The old quadratic forgetting scan fails at 95.7x (run 50690024974); the sweep's quadratic drill measured 42x. Fix build passed (run 50690017844); clippy clean (run 50692224614).
<!-- SECTION:FINAL_SUMMARY:END -->
