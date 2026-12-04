---
id: TASK-0518
title: >-
  Crash after the idle preload of Calendar and the call window ("Model size of
  -2")
status: In Progress
assignee:
  - '@preload-agent'
created_date: '2026-12-04T03:09:00Z'
updated_date: '2026-12-04T03:10:00Z'
labels:
  - crash
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
During a find-harness run on linuxlt (TASK-0515's checks), OST crashed right after the background preload of Calendar, the pre-join and the call window that #203 added 3 s after the chat list shows. The log had MeetingForm errors, then "Model size of -2 is less than 0". The base build crashed the same way once under qmlprofiler, so it may predate #203, but the preload makes it more likely.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crash is reproduced (preload loop and harness runs) and its root cause found with a backtrace
- [ ] #2 The cause is fixed: the preload loop runs 50 rounds without a crash
- [ ] #3 A regression test covers it (--preload-loop harness, and a Rust test where a model is at fault)
- [ ] #4 The calendar, find, open-chat and keyed-update harness checks print the same lines as before
<!-- AC:END -->
