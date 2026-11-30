---
id: TASK-0407
title: >-
  Calendar and app shell as Teams: weekend work week, event tile organizer and
  all-day location, header at narrow widths, app bar tooltips, profile flyout
  header
status: To Do
assignee: []
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T06:19:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: CalendarView.qml work week / week / day / month views with the mini month and tiles (subject and location), AppRail.qml ToolTipLabel (an item inside the bar), TitleBar.qml profile flyout (header Text DemiBold, width parent - 120).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 C-22: On a Saturday or Sunday, Work week (and the mini month's highlight) open on the coming week as Teams does, checked side by side
- [ ] #2 C-23: Calendar event tiles show the organizer on the line after the location, and all-day bars show the location after the subject, when there is room, as Teams does, checked side by side
- [ ] #3 C-24: App bar tooltips ('Calendar (Ctrl+3)') show in full beside the bar, above the list or pane next to it, as Teams does, checked side by side
- [ ] #4 C-25: The profile flyout's organization line has Teams' style and width (14 px bold, about 144 px, then …), checked side by side
- [ ] #5 C-26: At a 1000 px window the calendar header fits as Teams lays it out (Teams hides the Today and Meet now labels; the date range and the view button never draw over each other), checked side by side
<!-- AC:END -->
