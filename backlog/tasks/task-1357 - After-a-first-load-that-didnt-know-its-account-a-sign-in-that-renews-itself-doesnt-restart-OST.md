---
id: TASK-1357
title: >-
  After a first load that didn't know its account, a sign-in that renews itself
  doesn't restart OST
status: To Do
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T21:43:00Z'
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
- [ ] #1 After an unknown first load, neither the renewal's completion nor a load after it restarts OST; a test renews the sign-in in between, red without the fix
- [ ] #2 Another sign-in or a sign-out in between still restarts OST, at the completion and at the next load (TASK-1322)
- [ ] #3 The known cases stay as they are: the older tests pass, changed only by the new argument
<!-- AC:END -->
