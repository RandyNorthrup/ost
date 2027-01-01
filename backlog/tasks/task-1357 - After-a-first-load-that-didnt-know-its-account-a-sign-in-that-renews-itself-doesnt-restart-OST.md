---
id: TASK-1357
title: >-
  After a first load that didn't know its account, a sign-in that renews itself
  doesn't restart OST
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T21:43:00Z'
updated_date: '2026-12-28T01:52:00Z'
labels:
  - accounts
  - desktop
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code (2793d63ed) on 2026-12-27, not seen. The window's first load can't read the config for a moment and doesn't know its account. If the browser sign-in then renews itself (about once a day) before another load has told whose window it is, OST restarts once, with "Restarting to sign in as another account…", though it is the same account. A call that is on is ended by it.

Two places decide that (desktop/src/account_restart.rs):
- after_sign_in, when the renewal completes: an unknown account counts as another one. This is the usual way.
- load_begins, for a load between the renewal's save and its completion: it compares auth::session(), which a renewal moves on.

auth::sign_in() (TASK-1069) stays the same through a renewal and moves on with any other sign-in or a sign-out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After an unknown first load, neither the renewal's completion nor a load after it restarts OST; a test renews the sign-in in between, red without the fix
- [x] #2 Another sign-in or a sign-out in between still restarts OST, at the completion and at the next load (TASK-1322)
- [x] #3 The known cases stay as they are: the older tests pass, changed only by the new argument
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Compare the sign-in's number, which a renewal leaves as it is, at both places; a test that renews in between; one drill for each rule.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Window side (desktop/src), 27 December 2026. Read in the code, not seen in the running app.
- after_sign_in(now, sign_in): an unknown account at the first load no longer counts as another one if the sign-in's number is still the one OST started with. load_begins(now, sign_in) compares auth::sign_in() instead of auth::session(). Both callers in backend_qobject.rs pass it, read after the account.
- #1: new test a_renewal_after_an_unknown_first_load_is_no_other_sign_in, with a completion and with a load after the renewal.
- #2: the same test and an_unknown_first_load_never_becomes_another_sign_ins_account.
- #3: the older tests differ in the new argument only, but for the one that reads the source: it also asks that the completion takes the sign-in after its account.
- Cloud run at 7f84f8adc, the same change before its rebase: 6,798 tests passed (1,583 + 156 + 5,049 + 10), ten repeats of the account_restart tests green, both clippy runs clean. Eight changes that each break one rule were red at the asserts written down before the run.
- Left as it was: an account still unknown at the completion restarts OST, and a sign-in by another process in the same profile after an unknown first load is taken for the first account's.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a first load that couldn't tell its account, the daily silent renewal of the browser sign-in no longer restarts OST. Another sign-in or a sign-out still does.
<!-- SECTION:FINAL_SUMMARY:END -->
