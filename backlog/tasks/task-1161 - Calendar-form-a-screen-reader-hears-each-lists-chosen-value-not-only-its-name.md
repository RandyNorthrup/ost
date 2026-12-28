---
id: TASK-1161
title: >-
  Calendar form: a screen reader hears each list's chosen value, not only its
  name
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T16:51:00Z'
updated_date: '2026-12-28T09:41:00Z'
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
- [x] #1 Every list in the event form (each Accessible.ComboBox in MeetingForm and the menu buttons that open a list) gives a screen reader its chosen value as well as its name, the way Teams' form does: the value apart from the name where Qt can expose it (Accessible value or description), the name keeping Teams' words
- [x] #2 The calendar picker's name matches Teams' (its value no longer only inside the name), or a note says why it stays
- [x] #3 A QML test walks the form's lists at both panel widths and fails on any without its value, and on a value that doesn't follow a change made with the keyboard; red drills
- [ ] #4 Checked with Orca or Accessibility Inspector on one platform, or a note why it can't be here
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Give every list in MeetingForm and DatePickerField its shown value as its Accessible.description, apart from its name (#1, #2).
2. A QML test walks the forms' and dialogs' lists and checks the value and that it follows a keyboard change; red drills (#3).
3. Orca on linuxlt in a private session reads each list reached by Tab (#4, slot s1161).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done in #1143 (on main since 2026-12-27):
- Every Accessible.ComboBox in MeetingForm and DatePickerField gives its shown value as its Accessible.description, apart from its name. The lists: Recurrence, the time panel's fields, Interval, Unit of time, the time boxes, the option lists, Set recurrence's Repeat unit, RSVP's Response. Qt 6.11's QML Accessible has no value property (only role, name, description, id, ignored, labelledBy, labelFor), so the value goes in the description, as #1 allows. A response not yet chosen has none; 'Select an option' is its hint.
- #2: the calendar picker keeps its value in its name. No Teams reading of that picker's name exists: Teams' form dumps for the test accounts (one calendar each) have no calendar picker among their comboboxes.
- #3: desktop/tests/tst_meeting_form_list_values.qml walks every list of the new meeting's form and Outlook's form (time panel open), with the options pane open and closed, plus the two dialogs, and checks that Interval and Unit of time follow a change made with the keyboard.
  - Drills written before they ran, all RED as written: I1 (Interval's description out), I2 (the unit's a constant), I3 (DatePickerField's out), I4b (Response's out), I5 (Repeat unit's out).
  - I4b and I5 first spilt into the keyboard test: a failed test left its modal dialog open. cleanup() now closes it, and both were re-run.
  - I4 (Response's out) was GREEN before the dialogs' test existed, which showed the gap that test now closes.
- Seen on the way: Interval's and Unit of time's lists open on their first row, not on the chosen one (Unit of time 'week' opens on 'day'). Not changed here.
- #4 open: needs OST running with Orca or Accessibility Inspector on a booked box; OST doesn't run on the laptop.

Built so far (#1143): #1-#3. #4, Orca's reading, is open: its first run on linuxlt (2026-12-27 06:08 UTC) read no list by Tab (the keys went to the calendar's grid), and a second run with the focus proven before every key is booked for Monday 2026-12-28 07:45 UTC.

2026-12-28 (calendar agent), second run with a real screen reader (Orca, linuxlt, Qt 6.10, 07:53-07:58 UTC): #4 stays open.
- Read by a real Tab: "Unit of time combo box. week.", and after a change by keys "Unit of time combo box. month.".
- In the first run, with the focus given by the test and not by Tab: Start date, End date, Recurrence and Repeat unit, each with its name and value.
- Never read: Start time, End time, Interval, Response.
- Why: the tested build was older than TASK-1110 (the arrow beside New took no keys) and than the fix that lets Tab leave an invitation's page, and the walk began on Interval instead of the title.
- Next: a run on a build of main that also has the keyboard work of TASK-0857.02 and TASK-0857.03, walking from the title, with an invitation in the week shown for Response.
<!-- SECTION:NOTES:END -->
