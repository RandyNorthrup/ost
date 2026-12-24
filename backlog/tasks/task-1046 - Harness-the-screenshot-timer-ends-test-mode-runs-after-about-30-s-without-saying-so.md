---
id: TASK-1046
title: >-
  Harness: the screenshot timer ends test-mode runs after about 30 s without
  saying so
status: To Do
assignee: []
created_date: '2026-12-24T01:57:00Z'
labels:
  - harness
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A harness run given a picture path (a positional .png) also starts the plain run's screenshot timer (shotTimer, HarnessMode_see_more_test.qml), unless its flag is on the timer's exclusion list. The timer opens a chat about 15 s after sign-in, takes its picture and quits OST about 30 s in. Modes missing from the list (--slash-run-test, --hide-bots-test, --search-box-test, 2026-12-23) were cut off mid-run, and the cut looked like a hang (TASK-0632's 18:35 UTC stall; TASK-0945's 20:30 Back step).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The three modes are on the exclusion list
- [ ] #2 When the timer ends a run that has a test flag, it says so in the log and OST exits with an error status (3), not 0
- [ ] #3 A check that fails when a mode file names a test flag the timer would cut short without saying so
<!-- AC:END -->
