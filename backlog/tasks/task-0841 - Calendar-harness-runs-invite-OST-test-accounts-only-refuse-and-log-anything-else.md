---
id: TASK-0841
title: >-
  Calendar harness runs invite OST test accounts only: refuse and log anything
  else
status: To Do
assignee: []
created_date: '2026-12-15T18:23:00Z'
labels:
  - calendar
  - harness
  - safety
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On 2026-12-15 test1's meeting chat "OST calendar test: created from OST" (the --calendar-test meeting of 2026-11-05) was found to include Randy's real account. --calendar-test never invited anyone (its attendee list has always been empty; test1's events have no attendees and Sent Items no invitation): the real account became a chat member at 2026-11-05 21:41:57 UTC by joining the meeting while meeting join was being built (b17fff008, 21:55 UTC). Nothing stops a harness run from inviting a real person, though: --cal-attendee takes any address, and the calendar actions that send (schedule, update, forward, cancel, propose) and createEvent send to whoever their arguments name. In harness runs only (a test-harness build started with a harness flag), they should refuse any address that isn't an OST test account (ost-*@scnetsolutions.com) and log the refusal; a normal build, and a harness build without harness flags, must keep inviting anyone.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --cal-attendee can only invite an OST test account (the backend refuses anyone else in a harness run and logs it) and --calendar-test invites no one
- [ ] #2 In a harness run, the calendar actions that send to people (schedule, update, forward, cancel, propose) and createEvent refuse an argument naming a non-test address, with a warning in the log and the action's error
- [ ] #3 The check is off in a normal build and in a harness build started without harness flags: a test proves a normal build doesn't refuse
- [ ] #4 Unit tests cover test and non-test addresses, nested attendee shapes and thread ids that look like addresses
<!-- AC:END -->
