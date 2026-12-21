---
id: TASK-0933
title: Perf comparisons control for build-to-build variance (benchmarks method)
status: To Do
assignee: []
created_date: '2026-12-21T03:24:00Z'
labels:
  - perf
  - docs
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two release test-harness builds of one commit, built by separate GitHub runs, differ by about 50 ms cold start to the chat list, the faster one lower in all 8 rounds (2026-12-21, TASK-0666). The bytes differ and cold start reads a 355 MB binary, so where start-up's code and data land in the file moves the result. Comparisons of two builds have attributed differences of that size to code changes. docs/perf/benchmarks.md should say how to compare two builds so that only differences beyond the builds' own spread count.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/perf/benchmarks.md's method says how to compare two builds: warm as well as cold, at least two builds per arm with the A/A spread from the same set, a CPU-side count (perf stat instructions) next to wall time, and only differences beyond the spread counted
- [ ] #2 It records the 2026-12-21 A/A numbers and the machines and builds they came from
<!-- AC:END -->
