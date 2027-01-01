---
id: TASK-1337
title: >-
  A call that goes on after the account's session ended keeps hiding whom its
  meeting hides
status: To Do
assignee: []
created_date: '2026-12-27T18:54:00Z'
labels:
  - privacy
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a sign-in is refused or another account signs in while a call is on, OST restarts only once the call has ended. Until then the call's window still shows people, so what the meeting hides must stay hidden as before, and all of it is let go when no call is on. Only on main, in no release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a call on or held, the meeting's hidden names stay hidden when the account's views go, with and without a new roster
- [ ] #2 With no call on, the masking goes with the account's views, as before
- [ ] #3 After another account's sign-in nothing of the last account's masking is written to disk again
<!-- AC:END -->
