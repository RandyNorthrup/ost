---
id: TASK-1407
title: >-
  Calendar: a Save after one with no clear answer looks for the meeting first
  and offers to open it
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-28T12:10:00Z'
labels:
  - calendar
  - reliability
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A new meeting's Save that got no clear answer (a timeout, a cut connection, a server error) may have made the meeting. Since TASK-1213 the form says so ("This meeting may already have been scheduled. Check your calendar before you try again."), but the next Save still makes another one: the service neither keeps the TransactionId nor refuses a repeat (read live 2026-12-28, slot s1213k).

On the next Save of that form OST looks in the calendar for an event of the person's own with the subject and the times that were sent, created since that first try. Found: the form says so and offers to open it, and nothing is created until the person says so. Not found: the warning stays; an event isn't always in the calendar's read right after it was made (one made 2 s before was missing in slot s1213k), so "not found" is no proof.

Never an update without asking: the same subject and times can be another meeting of the person's own, and an update would overwrite it. Teams 26334 has nothing like this: it is OST's own addition.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a create with no clear answer, the next Save of that form first reads the person's calendar for an event of their own with the subject, start and end that were sent, created since that try; an event made before it, by somebody else or with another subject or time isn't taken for it
- [ ] #2 Found: the form says that the meeting is there and offers to open it, nothing is created or changed, and the person can still say that a second one is to be made
- [ ] #3 Not found, or the read failed: the form says again that the meeting may exist before it creates anything, and the person decides
- [ ] #4 The same for a meeting in another of the person's calendars and for a channel meeting (the team's calendar), or the form says that it can't look there
<!-- AC:END -->
