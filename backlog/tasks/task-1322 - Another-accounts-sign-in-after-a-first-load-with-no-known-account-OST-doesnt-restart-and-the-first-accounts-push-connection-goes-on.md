---
id: TASK-1322
title: >-
  Another account's sign-in after a first load with no known account: OST
  doesn't restart, and the first account's push connection goes on
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T16:44:00Z'
updated_date: '2026-12-27T21:31:00Z'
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
- [x] #1 After a first load with an unknown account, another sign-in in OST restarts it: at the next load that knows an account, or when that sign-in completes. Only a load in the same sign-in as the first one records the account and goes on
- [x] #2 A test covers "unknown, then known" through load_begins and the sign-in's completion, red without the fix
- [x] #3 The known cases stay as they are: the same account signing in again after a known load doesn't restart, and an unknown moment never overwrites a known account
- [x] #4 The fix is on main before the next feature release branch
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (finisher), branch task-1322-unknown-first-load:
- load_begins now gets the sign-in's number (teams_cli::auth::session(), read after the account). An unknown first load notes it. A later load's account counts as the first one's only while that number is the same; after another sign-in OST restarts at that load, before anything of the new account is read (an_unknown_first_load_never_becomes_another_sign_ins_account).
- As before: after a known first load the same account signing in again doesn't restart, and a moment when the account can't be read never replaces a known one (the older tests, unchanged but for the new argument).
- The accepted price is smaller than in 0.6.9: a reload in the same sign-in notes the account, so the same person signing in again later causes no restart. Without such a reload it restarts once.
- Cloud run on Ubuntu 26.04, 2026-12-27, with TASK-1083's second part in one tree: 1433 desktop tests passed. Drill (the arm that asks for the sign-in taken out): red exactly the new test, "a reload after another sign-in", left Go, right Restart, as predicted. The commit after it changes a comment only.
- Known limit, in load_begins' comment: a sign-in by another process in the same profile (teams-cli login) doesn't change the number, so after an unknown first load its account is taken for the first one's. After a known one it is noticed.
- #1's wording changed: it asked for a restart at any load that knows an account after an unknown first one, as 0.6.9 did. A load in the same sign-in only learns whose window it is, so it records the account and goes on; every other one restarts. The coordinator read and approved the code that way (2026-12-27).
- #4 is met by this change's merge: it is ticked after it.
- Built so far: #1 to #3 whole; #4 with the merge.

#4: on main with #1173 (merge 6fe94e266, 2026-12-27 19:42 UTC). No branch or tag of a feature release existed then.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a first load that didn't know its account, OST restarts once another sign-in's account is known, so the first account's push connection never goes on under the second one. A load in the same sign-in only records the account. Tested through load_begins and the sign-in's completion, red without the fix (#1173).
<!-- SECTION:FINAL_SUMMARY:END -->
