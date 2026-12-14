---
id: TASK-0809
title: >-
  Calendar: cancelling a meeting from its event page doesn't cancel it (Outlook
  answers CancelCalendarEvent with 204)
status: To Do
assignee: []
created_date: '2026-12-14T06:56:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during #425's AC #6 runs, 2026-12-14, as ost-test4 on testpc2 (the chokepoint build of #425, Ubuntu 26.04 WSL).

The flow: the harness ran `--cal-test --cal-cancel=OST~calendar~test:~created~from~OST` on a Teams meeting that OST had just created.

What happened:
- OST logged `calendar action failed: CancelCalendarEvent: Outlook gave no answer (204)` and showed it as an error.
- The meeting was still in the calendar afterwards, not cancelled: a later listing found both test meetings of the night.
- They were then removed with Delete (api::calendar::delete_event), which worked.

In the same session, GetCalendarEvent (the event page's outlookEvent action) also got 204 with no body, for the meeting just created.

So it's not a success misreported: Outlook answers 204 and nothing is cancelled. The request is probably not the one Outlook's own cancel sends (wrong id form or missing fields). Compare it with Outlook on the web's CancelCalendarEvent request for the same meeting.

Also: check every Outlook/Graph call OST treats as failed on 202/204. Some are success with no body (Graph event cancel answers 202 Accepted), and others mean "nothing" (204 on a read).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cancelling a meeting you organize from its event page cancels it (attendees get the cancellation), verified live
- [ ] #2 A 204/202 from Outlook or Graph is treated as success or failure as that endpoint defines it, with tests for each call that can return one
- [ ] #3 GetCalendarEvent's 204 for a just-created meeting is handled (retried or explained), not shown as an error
<!-- AC:END -->
