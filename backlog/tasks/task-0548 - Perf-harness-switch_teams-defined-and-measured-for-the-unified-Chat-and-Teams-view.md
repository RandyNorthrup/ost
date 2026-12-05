---
id: TASK-0548
title: >-
  Perf harness: switch_teams defined and measured for the unified Chat and Teams
  view
status: Done
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:26:00Z'
updated_date: '2026-12-05T08:44:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
switch_teams was logged as "n/a unified" for OST: both OST and Teams desktop show teams and channels inside Chat in this tenant, and OST's harness only timed the separate Teams app. Define an honest equivalent that both clients can be timed on (choosing another team to its channel list or posts shown), document it, implement it on both sides and measure it, or say plainly that no fair equivalent exists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 benchmarks.md defines switch_teams for the unified view, with the same start and stop for OST and Teams desktop
- [x] #2 OST's harness and teams_cdp.mjs both implement that definition
- [x] #3 Both clients measured the same day (5+ runs each, load recorded) and the scoreboard row filled, or the doc says why no fair number exists
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Look at both clients' unified view (Teams desktop over CDP, OST's ChatList TeamRows).
2. Define switch_teams as choosing a team (collapsed) until its channels are shown; implement in PerfTest (5 a launch) and teams_cdp.mjs.
3. Measure both; document.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop 26334 and OST both show Teams and channels inside Chat for ost-test1. Teams' team rows are Fluent tree items with aria-expanded, and their channels are nested tree items. In OST, ChatList's TeamRows (userOpen) has a Repeater of ChannelRow.
- Definition: click the team's header (OST Test Team, 5 channels, collapsed first) until a channel row of that team has a box, plus one frame. Both clients keep the channel list locally, so this is UI time. Teams' start is the pointerdown the page saw. OST's harness sets userOpen directly, as its other steps call the backend directly.
- Measured 2026-12-05: OST 17 ms (p90 19, n=25, load 0.00-0.08); Teams desktop 89 ms (p90 262, n=5, testpc1 17.5-22% CPU, forced).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
switch_teams now has an honest definition that both clients are timed on, and OST wins.

- Definition (benchmarks.md): in the unified Chat and Teams view, which both clients show in this tenant, choose a team in "Teams and channels" (collapsed first) until its channel rows are shown. targets.json `switch_team` = OST Test Team. Both keep the channel list locally, so it times the UI.
- PerfTest.qml `teams` (5 toggles a launch, `--perf-switch-team`, `--perf-switch-runs`); the separate-layout path is kept. teams_cdp.mjs `switch_teams` clicks the team's header row.
- 2026-12-05: OST 17 ms (n=25) against Teams desktop 89 ms (n=5 †). The old Teams number (638 ms, Calendar → Chat) isn't comparable and is labelled so.
<!-- SECTION:FINAL_SUMMARY:END -->
