---
id: TASK-0933
title: Perf comparisons control for build-to-build variance (benchmarks method)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-21T03:24:00Z'
updated_date: '2026-12-21T06:29:00Z'
labels:
  - perf
  - docs
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two release test-harness builds of one commit, built by separate GitHub runs, differ by about 50 ms cold start to the chat list, the faster one lower in all 8 rounds (2026-12-21, TASK-0666). Measured again two hours later in a rotation with two more builds, the same pair was 10 ms apart, so the gap belonged to the session rather than to the bytes; only an A/A spread from the same session shows what a difference is worth. Comparisons of two builds have attributed differences of that size to code changes. docs/perf/benchmarks.md should say how to compare two builds so that only differences beyond the builds' own spread count.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/perf/benchmarks.md's method says how to compare two builds: warm as well as cold, at least two builds per arm with the A/A spread from the same set, a CPU-side count (perf stat instructions) next to wall time, and only differences beyond the spread counted
- [x] #2 It records the 2026-12-21 A/A numbers and the machines and builds they came from
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
docs/perf/benchmarks.md's method now says how to compare two builds so that only differences beyond the builds' own spread count.

Why: two release test-harness builds of one commit, from separate GitHub runs, differ by about 50 ms cold start to the chat list, the faster one lower in all 8 rounds (2026-12-21, main f520efb52, build ids a30f27ca20a0 and 756676b24394). Earlier comparisons had put differences of that size down to code (TASK-0666).

The method:
- Measure warm as well as cold.
- Use at least two builds per arm, with the A/A spread from the same set.
- Add perf stat instructions:u and task-clock to the first frame.
- Count a difference only when it's beyond both arms' spreads and in the same direction for every build.
- Never compare builds from different places.

The A/A table is in the doc.
<!-- SECTION:FINAL_SUMMARY:END -->
