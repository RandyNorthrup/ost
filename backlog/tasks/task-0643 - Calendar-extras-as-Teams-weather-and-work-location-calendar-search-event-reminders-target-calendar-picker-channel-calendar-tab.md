---
id: TASK-0643
title: >-
  Calendar extras as Teams: weather and work location, calendar search, event
  reminders, target calendar picker, channel calendar tab
status: To Do
assignee: []
created_date: '2026-12-09T01:06:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar (docs/parity/calendar.md §2, §8, §14, §28-§30): the toolbar's weather and work-location indicator and calendar search (Alt+Q); work plans (Add work location per day, day location icons, who's in the building); event reminders as a toast with snooze and dismiss (default 15 minutes; verify Teams 26304 shows them); the form's target calendar picker; the Channel calendar app tab (filtered group calendar, Add to calendar).
Gap items: docs/parity/gaps-shell-calendar-files.md §12.2 (1 item), §12.7 (1 item), §12.11 (3 items).
Built so far: work location in the profile flyout (TASK-0078, TASK-0149); time zone, attachments, agenda and Response options in the form (MeetingForm.qml:2216-4853, TASK-0275); the channel Meetings pane and team-calendar page (TASK-0392, ChannelMeetingsPane.qml); reminder minutes saved on events (CalendarView.qml:4158).

Priority from the gap list: P2 (raised in the 2026-12-08 recheck: it now covers P2 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The calendar toolbar shows Teams' weather, work-location indicator and search, and they work as in Teams desktop
- [ ] #2 Work plans: setting a day's work location and seeing who's in the building work as in Teams
- [ ] #3 Event reminders appear (or are confirmed absent in Teams 26304 and dropped) with Teams' snooze and dismiss
- [ ] #4 The scheduling form offers Teams' target calendar picker
- [ ] #5 A channel's Channel calendar tab draws and adds events as in Teams
- [ ] #6 Each checked side by side with Teams desktop on winpc
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: calendar groups' More options menu (New group / Move to / Delete); groups are only listed and ticked (CalendarView.qml:1076-1088)
<!-- AC:END -->
