---
id: TASK-0560
title: 'Perf: 0.5.0 release scoreboard, every metric against Teams desktop on one day'
status: In Progress
assignee:
  - '@scoreboard'
created_date: '2026-12-05T18:04:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy's 0.5.0 gate: every metric in docs/perf/benchmarks.md's Scoreboard measured again on one day, OST (main, release + test-harness, linuxlt) against Teams desktop 26334 (testpc1), at load-checked medians. RAM reported as working set and committed memory side by side (and OST's PSS). Any speed metric OST loses gets its own fix PR and a rerun.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every Scoreboard metric has an OST and a Teams desktop cell from the same day, with date, n, median, p90, load and build commit
- [ ] #2 RAM rows give working set, private working set and committed memory for both clients, and OST's PSS, each with its unit
- [ ] #3 Download size gives the .deb and the AppImage against Teams' installer
- [ ] #4 Raw runs in docs/perf/results/2026-12-05-release/
- [ ] #5 Where OST wins and Where OST loses and why are updated from the new table
<!-- AC:END -->
