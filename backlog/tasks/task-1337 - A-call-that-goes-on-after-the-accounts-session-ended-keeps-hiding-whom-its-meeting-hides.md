---
id: TASK-1337
title: >-
  A call that goes on after the account's session ended keeps hiding whom its
  meeting hides
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T18:54:00Z'
updated_date: '2027-01-01T05:20:00Z'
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
- [x] #1 With a call on or held, the meeting's hidden names stay hidden when the account's views go, with and without a new roster
- [x] #2 With no call on, the masking goes with the account's views, as before
- [x] #3 After another account's sign-in nothing of the last account's masking is written to disk again
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
forget_with_the_views keeps the call's masking while a call is placed, answered or held (CallIds::any_on), and lets it go with the views when none is. AC #1 to #3: a_call_keeps_its_masking_when_the_accounts_views_go, for a refused sign-in and another account's, with and without a new roster; a_ringing_call_alone_isnt_on. Both red in cloud run cov1222m's drill. Not checked live.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A call that goes on after its account's views went (a refused sign-in, or another account signed in) keeps hiding whom its meeting hides until it ends; with no call on, the masking goes with the views as before.
<!-- SECTION:FINAL_SUMMARY:END -->
