---
id: TASK-1161
title: >-
  Calendar form: a screen reader hears each list's chosen value, not only its
  name
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T16:51:00Z'
labels:
  - calendar
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
MeetingForm's lists are Accessible.ComboBox items that give a screen reader only their name: Recurrence, Repeat unit, Response, Interval, Unit of time, the time panel's fields (otpField), the calendar picker and the toolbar's menu buttons (tb, pd) (MeetingForm.qml on task-1154-repeat-row, 2026-12-25). So "Interval" is read without the 1 or 2 chosen in it. Teams 26334's Outlook form gives each combobox its name and its shown text apart (T1's c_form.ui, testpc1, 2026-12-25: combobox "Interval" with text "1", combobox "Unit of time" with "week"), so a screen reader reads both, the value as the control's value. The calendar picker already puts the value into its name ("%1 (%2)"), unlike Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every list in the event form (each Accessible.ComboBox in MeetingForm and the menu buttons that open a list) gives a screen reader its chosen value as well as its name, the way Teams' form does: the value apart from the name where Qt can expose it (Accessible value or description), the name keeping Teams' words
- [ ] #2 The calendar picker's name matches Teams' (its value no longer only inside the name), or a note says why it stays
- [ ] #3 A QML test walks the form's lists at both panel widths and fails on any without its value, and on a value that doesn't follow a change made with the keyboard; red drills
- [ ] #4 Checked with Orca or Accessibility Inspector on one platform, or a note why it can't be here
<!-- AC:END -->
