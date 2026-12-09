---
id: TASK-0636
title: >-
  Calendar as Teams: live sync, work week and first day of week from your
  settings, category colours and tile marks, peek Recap and Remove from calendar
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T05:06:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar is Outlook's hosted calendar (docs/spec/calendar.md): changes made elsewhere appear without a reload (Outlook's own sync; Graph /calendarView/delta, CAL §32); Work week shows your mailbox working days and Week starts on your first day of week (mailboxSettings.workingHours, CAL §3, §26); categorized events take their category colour; tiles carry the private lock and webinar / town hall / channel-meeting marks (CAL §6); a past meeting's peek offers Recap beside Chat (CAL §7); an invitee's cancelled meeting offers Remove from calendar (CAL §23).
Gap items: docs/parity/gaps-shell-calendar-files.md §12.1 (1 item), §12.3 (2 items), §12.4 (2 items), §12.6 (1 item), §12.8 (1 item).
Built so far: range-driven loads only (CalendarView.qml:720-727); working hours read (src/api/calendar.rs:2561) and used for shading, but CalLayout.workWeekStart gets no work days (CalendarView.qml:691) and Week starts on Sunday (sundayOf, :680); category presets in Categorize and Filter (CalendarView.qml:240-258, 2913) but fillOf ignores categories (:1003); series and exception icons (:1933); Chat in the peek (:2437) and the Recap tab on the event page (MeetingForm.qml:144); Remove from calendar for personal accounts only (CalendarView.qml:3842-3969).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An event created, moved or deleted in Outlook appears in OST's open calendar as quickly as in Teams desktop, without changing the range
- [ ] #2 Work week and Week follow the mailbox's working days and first day of week, checked with a non-default setting side by side with Teams
- [ ] #3 Categorized events draw in their category colour, and tiles show the private, webinar, town hall and channel-meeting marks as Teams draws them (light, dark, high contrast)
- [ ] #4 A past meeting's peek card and a work account's cancelled invitation show the buttons Teams shows (Recap; Remove from calendar), and they work
- [ ] #5 Measured against Teams desktop on winpc; node/cargo tests cover the week-start and work-day layout
- [ ] #6 The new meeting form has Teams' working Category, Remind me and Private, and sends them with the new event
<!-- AC:END -->
