---
id: TASK-1312
title: 'Log check: a parenthesis in a message no longer ends the call it reads'
status: To Do
assignee: []
created_date: '2026-12-27T15:29:00Z'
labels:
  - testing
  - privacy
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/src/log_lint_tests.rs reads every tracing::info!, warn! and error! call in both crates and fails on one that logs account content (TASK-0995). It found a call's end by counting parentheses in the raw source, so a closing one in the message ("a :) b") ended the call early, and what it logs after the message was not checked; an opening one carried it on into the next call. No call on main does this today: read over main aa1caf8cd (a Python copy of both), both ways of counting find the same marks (47). TASK-1188's scan (account_restart_tests.rs) already reads the code alone. Tests only, nothing in OST changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Where a log call starts and ends is read from the code alone (strings, characters and comments left out), by the same function as the restart scan, and its text is still the source's own
- [ ] #2 A test with a closing and an opening parenthesis in messages and comments, and a call that only stands in a string or a comment, each red with the old way of counting
- [ ] #3 The reviewed counts in log_lint_tests.rs are the same before and after
<!-- AC:END -->
