---
id: TASK-1264
title: Presence and the Premium trial stay with the sign-in they were asked for
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T03:42:00Z'
updated_date: '2026-12-27T19:01:00Z'
labels:
  - accounts
dependencies:
  - TASK-1069
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while TASK-1069 was built (2026-12-27), from reading: two loops of the kind it fixed for urgent reminders.
- start_presence (desktop/src/backend_chat.rs): the minute's poll applies its answer to whoever is signed in when it arrives, also when the account was switched while it was on its way. The priority and Notify when available lists read beside it (load_presence_lists) do the same.
- start_premium_trial (desktop/src/backend_qobject.rs:6176): after the trial is asked for it asks for its state for up to 90 seconds, then renews the licence and fills the Premium dialog, each time for whoever is signed in then.
auth::sign_in() (TASK-1069) tells whether it is still the same sign-in; the daily silent renewal doesn't change it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A presence or list answer asked for before a sign-out or a switch isn't applied after it
- [x] #2 After a sign-out or a switch the trial's loop asks nothing more, renews no licence and leaves the Premium dialog alone
- [x] #3 The silent renewal of the same account's sign-in stops neither
- [x] #4 Tests for each, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: presence_round and presence_lists (desktop/src/backend_chat.rs) drop an answer whose sign-in has ended.

AC #2: start_trial (desktop/src/backend.rs) asks right before it requests the trial, after each wait, before it renews the licence and before it fills the dialog.

AC #3: all of them are bound to auth::sign_in(), which the silent renewal doesn't change.

AC #4: a_presence_answer_stays_with_the_sign_in_it_was_asked_in, the_presence_lists_stay_with_the_sign_in_they_were_asked_in and a_premium_trial_is_waited_for_in_its_own_sign_in_only (desktop/src/backend_net_tests.rs) end or renew the sign-in while a request is on its way. Two cloud runs of 2026-12-27: nine broken-on-purpose changes, each red there.

Left as it is: load_premium and cancel_premium_trial are single requests, and a late answer of theirs can still reach the next account's dialog. No test shows from outside that nobody is followed after a sign-out.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Presence, the priority and Notify when available lists and a Premium trial being started carry the sign-in they began in. Once it has ended nothing more is asked and nothing is applied.
<!-- SECTION:FINAL_SUMMARY:END -->
