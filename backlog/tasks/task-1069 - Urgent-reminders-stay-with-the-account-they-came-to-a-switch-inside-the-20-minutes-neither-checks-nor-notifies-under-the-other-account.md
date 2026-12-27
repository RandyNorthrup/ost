---
id: TASK-1069
title: >-
  Urgent reminders stay with the account they came to: a switch inside the 20
  minutes neither checks nor notifies under the other account
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-24T06:13:00Z'
updated_date: '2026-12-27T19:01:00Z'
labels:
  - notifications
  - accounts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the closing sweep of TASK-0811 (2026-12-24). schedule_urgent_repeats (desktop/src/backend_chat.rs:14797-14843 on main 3de05e601) runs for 20 minutes after an urgent message arrives. Each round it makes a new TeamsClient::new(), which is whoever is signed in now, and reads the read horizon and the message with it. Then, through maybe_notify, it notifies against the window's current chat and unread set. After an account switch inside those 20 minutes, the check reads the other account's chat (it fails, so read is None) and the reminder can be shown under the new account, naming a message that isn't theirs. Only notifications are affected; nothing is sent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reminder round checks and notifies only under the sign-in that received the message; after a sign-out or a switch the repeats stop
- [x] #2 A test: an urgent message for account A, a switch to B before the next round, no read under B and no notification
- [x] #3 The test is red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: a round carries auth::sign_in(), the sign-in its message came to, and asks before each of its requests and before it notifies whether that still holds. A sign-out, a switch, a refused refresh token and a renewal the policy or Microsoft refuses end the reminders; the silent renewal of the same account's sign-in doesn't. The same account signed in again after a sign-out is a new sign-in, and the old reminders stay ended.

AC #2: urgent_reminders_end_with_the_sign_in_they_came_to and a_switch_during_an_urgent_round_ends_it (desktop/src/backend_net_tests.rs): two accounts on the mock server, the switch between two rounds and at each request of a round; nothing is read or shown under the second account.

AC #3: with the old behaviour put back both are red, at "a read after it" and "a reminder after it". Two cloud runs of 2026-12-27 broke 20 places of this task on purpose, each red in its own test at the words written down before; the second ran on main 0618496a9 with 6,326 tests passed, 0 failed, and ten repeats.

Left as it is: a reminder already given to the desktop just before the silent renewal stays there. That the queued closures on the Qt thread ask before they notify is read from the source by a test, not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An urgent message's reminders belong to the sign-in it came to: after a sign-out, a switch or a refusal nothing more is asked or shown. auth::sign_in() is the number they carry; whatever ends the session ends it, in one place, and only a stored renewal of the same account keeps it.
<!-- SECTION:FINAL_SUMMARY:END -->
