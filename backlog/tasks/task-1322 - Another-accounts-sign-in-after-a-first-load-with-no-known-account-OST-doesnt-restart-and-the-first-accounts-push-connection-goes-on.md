---
id: TASK-1322
title: >-
  Another account's sign-in after a first load with no known account: OST
  doesn't restart, and the first account's push connection goes on
status: To Do
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T16:44:00Z'
labels:
  - accounts
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code (5f06a6dae) on 2026-12-27, not run. Only on main: 0.6.9 restarts here. It blocks the next feature release.

Three things have to happen in this order:
1. The window's first load doesn't know its account, because the config can't be read at that moment.
2. Another account's sign-in is stored.
3. The window reloads before that sign-in's completion is handled.

load_begins (desktop/src/account_restart.rs) then records the new account in the place of the unknown one and goes on. When the sign-in completes, both accounts are the same, so nothing restarts, and the first account's push connection goes on under the second account. fb21cdf8a (0.6.8) prevented this; 53bfbe6f7 and 94d7614cc moved the record from the push connection's start to the load.

Decided (coordinator, 2026-12-27): it's accepted that after an unknown first load the same person signing in again restarts OST once.

Related: TASK-1218 (merge-backs keep every fix), TASK-1188 (the restart after a refused sign-in).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a first load with an unknown account, a load or a sign-in with a known account restarts OST, as in 0.6.9
- [ ] #2 A test covers "unknown, then known" through load_begins and the sign-in's completion, red without the fix
- [ ] #3 The known cases stay as they are: the same account signing in again after a known load doesn't restart, and an unknown moment never overwrites a known account
- [ ] #4 The fix is on main before the next feature release branch
<!-- AC:END -->
