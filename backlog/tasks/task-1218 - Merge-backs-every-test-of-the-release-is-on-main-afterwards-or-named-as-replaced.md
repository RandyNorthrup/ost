---
id: TASK-1218
title: >-
  Merge-backs: every test and fix of the release is on main afterwards, or named
  as replaced
status: To Do
assignee:
  - '@ci'
created_date: '2026-12-26T13:12:00Z'
updated_date: '2026-12-26T13:14:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Merge 6c23abc61 (0.6.4 into main) kept main's older chat_names_left over TASK-1031's, and the coordinator's scan of the 0.6 line found 13 tests v0.6.8 has and main hasn't. A merge-back resolved for main's side can drop a release's fix and its test without anything failing. A check after each merge-back that every test name of the release exists on main, or is in a short list naming the commit on main that replaced it, makes such a loss visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A script in tools/ci lists every test name of a release ref (Rust #[test] and #[tokio::test] functions, QML test_ functions, node test() titles) missing on a main ref, and fails unless each is in a replaced list naming a commit that is on main
- [ ] #2 Its unit test runs in the lint and is red without the check
- [ ] #3 Per release commit, the app-code lines still in the release but nowhere on main are counted; from 5 up the commit needs a line in the list (what replaced it, or lost); red test: 6c23abc61's parents against its result name 13248eda9 and 7d7c4ebf2
- [ ] #4 The merge-back steps run it after merge-dup-scan, over the commits since the last merged release, with the list for v0.6.0..v0.6.8 as its first entries
<!-- AC:END -->
