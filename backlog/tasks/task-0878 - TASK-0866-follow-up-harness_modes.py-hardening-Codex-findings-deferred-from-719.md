---
id: TASK-0878
title: >-
  TASK-0866 follow-up: harness_modes.py hardening (Codex findings deferred from
  #719)
status: To Do
assignee: []
created_date: '2026-12-17T18:49:00Z'
labels:
  - harness
  - ci
  - tools
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/harness/harness_modes.py (TASK-0866, #719) splits the harness's modes into HarnessMode_<flag>.qml files and brings changes made before the split over (resolve, port). Six rounds of Codex review on #719 found cases where later edits could go wrong: a missing import on append, ids shared across mode files, flags after a port, an emptied mode file, imports the split dropped, names inside template literals. All are fixed there with tests.

From 2026-12-17 (coordinator), a further Codex finding on #719 lands here instead, with a 'tracked in' reply on its thread, unless it (a) changes the split of the current tree or (b) breaks resolve on a known open pull request (#703, #425, checked by test-rebasing them). Those two kinds are still fixed in #719.

Built so far: the generator, its checks and 21 tests (tools/harness/test_harness_modes.py); the deferred findings are listed in this task's notes as they come.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every Codex finding deferred from #719 (listed in this task's notes with its thread) is fixed in harness_modes.py, with a test that reproduces the finding's own example
- [ ] #2 harness_modes.py check still passes on the tree and split still changes nothing there, after each fix
- [ ] #3 tools/harness/test_harness_modes.py passes in CI's Lint (lint.sh qml), as now
<!-- AC:END -->
