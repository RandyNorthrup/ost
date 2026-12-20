---
id: TASK-0919
title: Picture cache timing tests assert scaling, not a tight wall time
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-20T16:24:00Z'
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
- [ ] #1 The sweep and forgetting tests compare 5,000 pictures' time with 500's (best of a few runs) and allow at most 15x, with an absolute bound of a few seconds
- [ ] #2 Red-drilled: a quadratic sweep and the old quadratic forgetting scan each fail their test
<!-- AC:END -->
