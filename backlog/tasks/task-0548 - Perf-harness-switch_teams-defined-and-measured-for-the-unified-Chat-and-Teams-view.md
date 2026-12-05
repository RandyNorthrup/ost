---
id: TASK-0548
title: >-
  Perf harness: switch_teams defined and measured for the unified Chat and Teams
  view
status: In Progress
assignee:
  - '@recv-agent'
created_date: '2026-12-05T06:26:00Z'
updated_date: '2026-12-05T06:26:00Z'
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
- [ ] #1 benchmarks.md defines switch_teams for the unified view, with the same start and stop for OST and Teams desktop
- [ ] #2 OST's harness and teams_cdp.mjs both implement that definition
- [ ] #3 Both clients measured the same day (5+ runs each, load recorded) and the scoreboard row filled, or the doc says why no fair number exists
<!-- AC:END -->
