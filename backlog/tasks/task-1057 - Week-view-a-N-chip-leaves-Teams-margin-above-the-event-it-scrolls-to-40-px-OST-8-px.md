---
id: TASK-1057
title: >-
  Week view: a +N chip leaves Teams' margin above the event it scrolls to (40
  px, OST 8 px)
status: To Do
assignee: []
created_date: '2026-12-24T03:52:00Z'
labels:
  - calendar
  - week-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured in cal59 (2026-12-24 03:35 UTC, Teams desktop 26334.1708.5530.6563, test2, window 1584 wide, hour height 80 px). Clicking the week grid's top '+1' chip scrolls the grid (scrollTop 1241 to 120), so the hidden 02:00 event sits about 40 px (half an hour) below the grid's top. OST's +N chip (CalendarView.qml, moreChips' TapHandler) also scrolls to the nearest hidden event, but leaves 8 px above it. A bottom chip wasn't measured, because the late event was already in view.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's top +N chip scrolls so the nearest hidden event sits as far below the grid's top as Teams 26334 puts it (about half an hour)
- [ ] #2 A bottom +N chip measured in Teams and matched
- [ ] #3 A test pins the scroll target for both kinds of chip
<!-- AC:END -->
