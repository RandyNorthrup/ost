---
id: TASK-1114
title: >-
  teams_desktop.sh: the Teams PC is named, never assumed, and cdp-off reads back
  that the debugging port is off
status: To Do
assignee: []
created_date: '2026-12-24T17:37:00Z'
labels:
  - testing
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/perf/teams_desktop.sh drives Teams desktop on a test PC over ssh. Its host was fixed (testpc1) in some places and the build lock and the records named testpc1 even when a caller pointed it elsewhere, so a run on testpc2 could take testpc1's lock and label its records testpc1. And cdp-off only printed a status: on 2026-12-24 a runner's own read-back of the debugging port failed silently (a quoting error read as off) and Teams on testpc1 kept --remote-debugging-port until another agent's run found it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Teams PC comes from TDHOST, which is required: without it the script refuses to run and names the variable; the ssh target, the build lock, the load note, the records' host and teams_cdp.mjs' --host all follow it
- [ ] #2 cdp-off reads back, with a fixed marker, both the user environment variable and the command lines of the running ms-teams and msedgewebview2 processes; it prints off, on or NOT READ BACK and exits non-zero unless off
- [ ] #3 The docs' examples set TDHOST
<!-- AC:END -->
