---
id: TASK-1311
title: 'A call when another account signs in in its window: ended, or on to its end?'
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T15:27:00Z'
labels:
  - calling
  - accounts
dependencies:
  - TASK-1153
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When another account signs in in a window that has a call, OST restarts for the new account at once and the call ends with it (TASK-1153; every call ends as OST quits). The call has its own account's token (TASK-1172), so it could also go on to its end, with the restart after it, as a refused sign-in's restart waits for a call (TASK-1188). Which is right is one question for every place that restarts for another account: the sign-in's completion, a load that finds another account stored, and a request refused because of it (TASK-1205).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams does with a call when another account signs in in the same window is measured or read in its bundle, and written here with its source
- [ ] #2 Every restart for another account does the same as Teams: the sign-in's completion, a load that finds another account stored, and the restart after a refused request
- [ ] #3 Tests for each of the three, red without the rule
<!-- AC:END -->
