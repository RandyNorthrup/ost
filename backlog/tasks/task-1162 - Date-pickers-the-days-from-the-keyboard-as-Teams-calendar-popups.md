---
id: TASK-1162
title: 'Date pickers: the days from the keyboard, as Teams'' calendar popups'
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T17:01:00Z'
updated_date: '2026-12-25T17:22:00Z'
labels:
  - calendar
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's date popups (DatePickerField and the other day grids that open from a date field) take only clicks: once open, no key moves among the days, picks one or closes the popup, so a keyboard user can open the calendar but not choose a date (WCAG 2.1.1). Seen in the event form's Until calendar while doing TASK-1154 (2026-12-25): its day cells have a TapHandler and an Accessible name ("30, December, 2026") but no focus or keys. Teams' own calendar popups take keys; which ones, and where the focus starts, is to be measured in Teams 26334 first, in a later Teams slot.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's keys in its date popups measured and written in this task: which day has the focus when the popup opens, arrows, Home/End, Page Up/Down, Enter or Space, Escape, Tab, and where the focus goes after a pick or Escape
- [ ] #2 Every date popup in OST (each one listed in this task) works with those keys: arrows by day and week, Home/End, Page Up/Down by month, Enter picks, Escape closes; the focused day has Fluent's outline and a screen reader hears it by its name
- [ ] #3 After a pick or Escape the focus is back on the field or button that opened the popup, or where Teams puts it
- [ ] #4 A QML test with real key input per popup type, red with each key's handling taken out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 (calendar): files that use DatePickerField, the date popups to cover (grep on task-1154-repeat-row): CalendarView, ChannelMeetingsPane, ComposeBox, CustomReminderDialog, EventsView, FindPane, MeetingForm, OneDriveShare, OofPage, PauseNotificationsDialog, PersonalEventPage, SearchView, TitleBar. Teams' keys go with a later Teams slot, not tl1.

2026-12-25 (calendar), open point for the same Teams slot: Teams 26334's Edit form for a sent meeting that has no channel, its channel field: shown, disabled or hidden. Not measured. Until then OST locks it (the event form's Add channel is disabled for a sent meeting, on task-1038-mt-words), the safe side: adding a channel there moved the update to a team's calendar the event isn't in.
<!-- SECTION:NOTES:END -->
