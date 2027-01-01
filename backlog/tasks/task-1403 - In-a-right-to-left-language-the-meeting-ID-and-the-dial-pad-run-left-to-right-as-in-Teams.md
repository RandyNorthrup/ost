---
id: TASK-1403
title: >-
  In a right-to-left language the meeting ID and the dial pad run left to right,
  as in Teams
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-28T11:30:00Z'
updated_date: '2026-12-31T01:19:00Z'
labels:
  - bug
  - desktop
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (web build 26334) sets dir="ltr" on two things that hold digits, whatever the app's language: the field for a meeting's ID (the code input marks it when its rule is digits only; the passcode takes letters and follows the page), and the whole dial pad, in the Calls app and in a call. OST's right-to-left layout (desktop/src/i18n.cpp, RtlLayout) knows no such exception: the meeting ID starts at the right (MeetView.qml idInput, CalendarView.qml idField), and the keys' places are mirrored with the window, which by the code puts 3 2 1 in the first row (CallsDialPane.qml keypad, CallWindow.qml dialPad). The mirrored keys are read from the code, not seen yet: look at them in the running app first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In Arabic the dial pad's first row reads 1 2 3 from the left, in Calls and in a call
- [ ] #2 In Arabic a meeting ID is written from the left, with its hint there too; the passcode stays as it is
- [ ] #3 The right-to-left test (--rtl-text-test) checks an item that asks to stay left to right
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The dial pad in Calls has been looked at (2026-12-28, a picture drawn offscreen with made-up Arabic texts): its rows read 3 2 1, 6 5 4, 9 8 7 and # 0 * from the left. The one in a call and the meeting ID haven't been looked at yet.
<!-- SECTION:NOTES:END -->
