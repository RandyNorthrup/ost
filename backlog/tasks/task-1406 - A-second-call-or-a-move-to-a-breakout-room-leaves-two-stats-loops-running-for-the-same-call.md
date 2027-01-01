---
id: TASK-1406
title: >-
  A second call or a move to a breakout room leaves two stats loops running for
  the same call
status: To Do
assignee: []
created_date: '2026-12-28T12:00:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code, not seen in a run. spawn_call_stats_logger is started in five places of backend_calling.rs, each time a call connects or its media is set up anew. The loop ends only when its look once a second finds no call at all. When a call follows another within that second, or you move from a meeting to a breakout room, the old loop finds the new call and goes on: two loops then run for one call, each with its own state. Possible effects: the bars of the network strength and "speaking while muted" set by both, a meeting told of the network strength twice, and the audio counters logged twice.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One stats loop runs per call: a new call or a breakout room ends the loop of the one before, or takes it over (test, red without the fix)
- [ ] #2 Looked at in a run with two calls in a row and a move to a breakout room: one line of counters per interval in the log
<!-- AC:END -->
