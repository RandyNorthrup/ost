---
id: TASK-0637
title: >-
  Calendar grid interaction as Teams: drag to reschedule, quick create, event
  keyboard, calendar shortcuts, F6 regions
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar (docs/parity/calendar.md §6, §7, §23, §31; Outlook's hosted calendar): dragging an event moves it (with an availability check for meetings); clicking an empty slot opens the quick-create card with Expand to the full form (verify on Teams 26304); on a focused event Enter opens, Delete deletes, Ctrl+J joins, Tab moves between events; shortcuts Alt+Shift+1-5 views, Ctrl+Alt+Left/Right period, Alt+Up/Down week, Alt+PageUp/PageDown month, Alt+Shift+Y or Home today, Alt+F1 pane, Ctrl+N new event, Alt+1..7 days; F6 / Ctrl+Shift+Tab move between regions.
Gap items: docs/parity/gaps-shell-calendar-files.md §12.5 (3 items), §12.9 (1 item), §12.12 (1 item).
Built so far: tile right-click menu (CalendarView.qml:2905-2929, TASK-0220); a slot click opens the full form (CalendarView.qml:2146); Alt+N only (Main.qml:532); no Keys handlers in CalendarView.qml; series edits through Teams' update request (TASK-0050).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dragging an event to another slot or day reschedules it as Teams does (series scope prompt where Teams asks), and the change shows in Teams
- [ ] #2 Clicking an empty slot behaves exactly as Teams 26304 does (quick create or full form), checked side by side
- [ ] #3 Events take keyboard focus; Enter, Delete, Ctrl+J and Tab do what they do in Teams
- [ ] #4 Teams' calendar shortcuts and F6 region navigation work in OST's calendar
- [ ] #5 Harness or node tests cover the drag maths and the key bindings
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: no agenda pane in Month view, and Alt+Shift+5 isn't bound (CalendarView.qml handles only Escape, :1128); Alt+1..7 isn't bound in Calendar (Main.qml:529 uses Alt+n for conversation tabs); Ctrl+Enter send and Esc discard aren't bound (only Ctrl+S, MeetingForm.qml:821); Alt+Shift+S isn't bound; the Ctrl+Alt+F shortcut (Forward is menu-only, CalendarView.qml:2908); the Ctrl+P shortcut (Print is menu-only, CalendarView.qml:2901, 3032)
<!-- AC:END -->
