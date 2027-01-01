---
id: TASK-1002
title: Scheduling a message waits out a 429 as sending does
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-22T16:42:00Z'
updated_date: '2026-12-28T13:50:00Z'
labels:
  - compose
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A message sent now goes through the outbox, which waits out Teams' throttling (429 with Retry-After) and retries. Scheduling one (Teams' drafts) posts once and fails at the first 429.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Scheduling a message, and editing a scheduled one, wait out a 429 (its Retry-After) and retry as the outbox does, within the same limits
- [x] #2 Failing for good only after that, as a send does
- [x] #3 A test answers 429 then 200 and finds the message scheduled once
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Wait by the outbox's own rule (transport_retry) around the scheduling request, only after a 429; an edit reads the drafts list again before each try; stop when the account changes or the time has come. A message on its way shows in its chat, and a quit puts it into its chat's draft.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: not on main or release/0.6.4: api::scheduled::schedule and edit (src/api/scheduled.rs:50, 89) post once, no Retry-After wait; no 429-then-200 test.

Teams 26334 also tries again after a lost answer or a server error; OST doesn't, as that try may have been taken and a second draft is a second message. Teams writes the scheduled message into the chat before its request goes and never says that it waits; OST says so after five seconds. Checked in the cloud on Ubuntu 26.04: 6,980 tests of the engine and the desktop, both Clippy runs, the QML lint, every QML test file. An older test expected a scheduled message with files to give up at its first 429; it now gets one that asks for 301 s, more than OST waits out, and passes in half a second. 25 single changes to the waiting, the row and the quit each turned the expected test red, 5 more to the line and the row's actions too. Not tried against Teams itself.

Each try, of a schedule or an edit, goes with the account's sign-in as it is then, as a cancel's does (cancel_client): the waits can add up to longer than the Skype token OST began with lasts, and the try after them failed with 'Skype token expired' though the sign-in had been renewed. Signed out, another account's sign-in or the time come while it is renewed: nothing goes, and the message is back in its box.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Scheduling a message and changing a scheduled one wait out Teams' throttling as a send does: at most four more tries, by the wait asked for. A message without files shows in its chat at once and says 'Not scheduled yet' after five seconds; closing OST meanwhile puts it into its chat's draft. Not covered: a message with files (no row while it waits, and lost at a quit), and an edit, lost at a quit.
<!-- SECTION:FINAL_SUMMARY:END -->
