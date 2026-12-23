---
id: TASK-1016
title: 'New event: a Teams meeting only when Teams'' form would add one'
status: To Do
assignee: []
created_date: '2026-12-23T02:28:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334's own New event form (the Outlook form in Teams' calendar) saves an event with nobody invited without a Teams meeting: cal53 (2026-12-23, test2, a weekly series with no attendees) read back isOnlineMeeting false, and the form's Teams meeting switch says it will be turned on automatically once an attendee is added. OST's meeting form turns the Teams meeting on by default, so an event OST makes with nobody invited gets a join link and an online meeting Teams wouldn't have made (cal51 and cal52's events read back isOnlineMeeting true). Not changed yet: what decides Teams' switch isn't known.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured in Teams' own form: the Teams meeting switch with nobody invited, after one attendee is added, and after they are removed again; and whether it follows the mailbox's add-online-meeting-to-all-meetings setting (Outlook's calendar settings) or only whether anyone is invited. The Teams version is recorded.
- [ ] #2 OST's New event does the same: its Teams meeting switch starts and changes as Teams' does, for your own calendar and another of yours.
- [ ] #3 Tests pin the switch's starting state and its change on adding and removing people. A red drill fails on today's always-on default.
<!-- AC:END -->
