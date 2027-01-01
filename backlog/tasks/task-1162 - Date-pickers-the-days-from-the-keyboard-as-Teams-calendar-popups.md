---
id: TASK-1162
title: 'Date pickers: the days from the keyboard, as Teams'' calendar popups'
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T17:01:00Z'
updated_date: '2026-12-31T16:33:00Z'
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
- [x] #3 After a pick or Escape the focus is back on the field or button that opened the popup, or where Teams puts it
- [x] #4 A QML test with real key input per popup type, red with each key's handling taken out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 (calendar): files that use DatePickerField, the date popups to cover (grep on task-1154-repeat-row): CalendarView, ChannelMeetingsPane, ComposeBox, CustomReminderDialog, EventsView, FindPane, MeetingForm, OneDriveShare, OofPage, PauseNotificationsDialog, PersonalEventPage, SearchView, TitleBar. Teams' keys go with a later Teams slot, not tl1.

2026-12-25 (calendar), open point for the same Teams slot: Teams 26334's Edit form for a sent meeting that has no channel, its channel field: shown, disabled or hidden. Not measured. Until then OST locks it (the event form's Add channel is disabled for a sent meeting, on task-1038-mt-words), the safe side: adding a channel there moved the update to a team's calendar the event isn't in.

2026-12-31 (calendar): Fluent's Calendar, which Teams' date fields open, read in Teams 26334's scripts (three chunks with the older version, two with the newer one, the same keys in all) and tried with real keys on Fluent's own DatePicker page; not yet in Teams itself. Opened, the focus is on the chosen day, today when none is chosen (that one shows as chosen too). Arrows: a day or a week among the weeks shown, the days of the months beside it included; the month turns only when an arrow leaves them. Home and End: the week's ends. Page Up and Page Down on a day: the same weekday in the first and the last week shown, not a month. Elsewhere in the popup (the buttons) Page Up turns a month ON and Page Down a month BACK; with Ctrl a year, from a day too. Enter picks, Space on a day does nothing. Escape and a pick give the focus back to the field. Tab from the day: change year, previous and next year, the month, Go to today, previous and next month, the day again. In the months and the years the arrows stop at the row's ends, Home and End go to them, Page Up and Page Down to the column's; a month picked puts the focus on its day.

OST now does the same in DatePickerField (CalendarView, ChannelMeetingsPane, ComposeBox, CustomReminderDialog, EventsView, FindPane, MeetingForm, OneDriveShare, OofPage, PauseNotificationsDialog, PersonalEventPage, SearchView, SharedLinkPage, TitleBar) and on the days of the Outlook email reminder's date popup, whose own scripts hold the same two calendars (date_grid.mjs). On purpose not as Fluent: Space picks a day as well, as it did in OST; after Ctrl+Page Up the focus stays on the day (Fluent loses it); Page Up on the first day shown stays there (Fluent turns the month on). Until now OST's Page Up went a month back and Page Down a month on.

Open: the same keys in Teams itself (#1), with a slot that opens an event form; #2 says "Page Up/Down by month", written before this reading, and is ticked or reworded then. Fluent also puts the focus on the day when a click opens the calendar, OST leaves it where it was (TASK-1095). OutlookAcceptableTimes' days still go a month by Page Up and Page Down.
<!-- SECTION:NOTES:END -->
