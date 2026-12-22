---
id: TASK-1013
title: >-
  A failed chat action keeps its text or says so: rename, schedule, Forward's
  note, the busy notice, read receipts, read and unread, hide, a notification's
  reaction
status: To Do
assignee:
  - '@claude-coverage'
created_date: '2026-12-22T23:25:00Z'
labels:
  - messaging
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The closed-gate audit (2026-12-22) found actions that, when their request fails (a throttled chat service, no network), drop what the person typed or show a change the server never got, with no word or only a generic one. TASK-1012 fixes the worst for 0.6.3; these are the rest, for main.

- Renaming a chat: the header shows the new name and the popup closes; a failure leaves the wrong name and drops the typed one.
- Scheduling a send, editing a scheduled message, Forward with a note: the failure is named, but the text is gone.
- The busy notice ("The service is busy (too many requests) …") never says which action failed.
- Read receipts: the toggle keeps the new value when saving fails.
- Marking a chat read or unread, a message unread, and hiding a chat: shown done, only logged on failure.
- Reacting from a notification: the overlay plays; a failure is only logged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rename, schedule, edit-scheduled and Forward keep the typed text after a failure, for the person to send again
- [ ] #2 The busy notice names the action it refused
- [ ] #3 Read receipts, read/unread and hide are rolled back or shown as failed when the request fails
- [ ] #4 A reaction from a notification that fails is reported
- [ ] #5 Each change has a test that fails without it, with the service answering 429 and with no network
<!-- AC:END -->
