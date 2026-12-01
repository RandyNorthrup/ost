---
id: TASK-0414
title: >-
  OneDrive narrow Activity in Name cell, colour Agent icon, Calendar Open in new
  window as Teams
status: Done
assignee:
  - '@t414'
created_date: '2026-12-01T09:55:00Z'
updated_date: '2026-12-01T11:11:00Z'
labels:
  - onedrive
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three gaps found while delivering TASK-0402 (PR #117; docs/spec/onedrive-rows.md, desktop/qml/onedrive_layout.mjs).

1. At narrow widths Teams' OneDrive folds the columns it drops into the Name cell (OneDrive's NameMetaDataCell): Home and Shared show the Activity (or the person, or the date and person) as a third line with the activity glyph, in taller rows; My files shows the size line and the activity and sharing glyphs. OST only drops the columns.
2. Teams' Agent entry in OneDrive's type menus (Home's and Shared's More ▾ and the narrow All ▾ menu) uses the colour Copilot mark (OneDrive's copilot_v2 colour picture) in light, dark and high contrast. OST draws the plain copilot-16 glyph.
3. Teams' app bar menu offers Open in new window for Calendar (Calendar's own action, not one of the core pop-outs). OST's Calendar has none. The window must hold the whole calendar and keep its own range and replies apart from the main window's, as onedrive_place.mjs does for OneDrive's two views.

Built so far: OneDrive's responsive column widths and drops (OneDriveView.qml responsiveWidths / spartanWidths), the Details pane's narrow files table (Modified by … · size, rows 63), CoreAppWindow with the core pop-outs and OneDrive (TASK-0241, TASK-0402), CalendarView's narrow toolbar (TASK-0407). None of the three gaps.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 At narrow widths OST's OneDrive folds dropped columns into the Name cell at Teams' breakpoints and with Teams' layout: Home and Shared show the activity, the person, or the date and person under the place line with the activity glyph in 74 px rows (no header when only Name is left); My files shows the size or Modified by line and the activity and sharing glyphs in 63 px rows; checked side by side with Teams desktop on winpc
- [x] #2 The Agent entry of OneDrive's type menus (Home's and Shared's More, the narrow All menu) shows Teams' colour Copilot mark in light, dark and high contrast, checked side by side with Teams desktop
- [x] #3 Calendar's app bar menu offers Open in new window; Calendar opens in a window of its own (Teams' 946 x 593 child window titled Calendar) that works fully there (navigation, views, the event card and pages, New event, Meet now), keeps its own range and replies apart from the main window's calendar, and is checked side by side with Teams desktop
- [x] #4 Tests cover the fold rules, the Agent icon and the two calendars' separate state (node tests, cargo tests, harness), and docs/spec is updated
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research in Teams on winpc (done: OneDrive pop-out swept 520-1300 wide over CDP, OneDrive's recentList / SharedWithMeListRowRenderer / getListFieldsHandlerOverride code; Agent pill icon in default, dark and contrast frames; Calendar pop-out).
2. onedrive_layout.mjs: fold rules (which line, glyph map, row heights, header) with node tests; Rust keeps OneDrive's RecentlyOpen/Frequently/Weekly activities with their type, Home's column hiding them as before.
3. OneDriveView: Spartan rows extended (74) with the metadata line and glyph; files table extended (63) with size / Modified by line and glyphs when columns drop.
4. Agent: copilot_v2 20 colour picture in the pill menus.
5. Calendar window: CoreAppWindow app "calendar" hosting CalendarView; backend loadCalendarWindow / calendarWindowsJson keyed by window; calendar_place.mjs routes calendarActionDone to the view that asked; app bar menu Open in new window.
6. Harness checks, live side by side on a test PC beside winpc Teams, spec, PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-01 research on winpc (Teams 26304, ost-test1) over CDP, my own pop-outs only (OneDrive and Calendar windows, opened from the main window's app bar menu without changing its view): OneDrive's frame narrowed with Emulation from 1300 to 520 in Home, Shared and My files; its frame reloaded with theme=dark and theme=contrast for the Agent icon; OneDrive's code read from its bundles (odsp-web-prod_2026-11-13.013: recentListKey, SharedWithMeListRowRenderer, NameMetaDataCellRenderer, getListFieldsHandlerOverride, filter pivots, brand icon map).
- Built: onedrive_layout.mjs takes OneDrive's layout and the fold rules (node tests); Rust keeps RecentlyOpen and the other open activities with their type (Home's column still leaves them out); Spartan rows 74 with the line and glyph, header hidden with Name alone; files table icon column and size / Modified by line in 63 rows, Activity 110 once a column drops; Home's grid less 7, Shared's less 22.33, the files gutter 15.36 (Teams' widths exact at every measured width); dates wrap to two lines as OneDrive's. Agent: odsp-media copilot_v2 20 colour picture in every theme. Calendar: CoreAppWindow app "calendar", backend load_calendar_window / calendar_windows_json, calendar_place.mjs routes calendarActionDone; toolbar items edge to edge with 16 px dividers (toggle 9, Today 57, range 153 as Teams').
- Live on testpc2 (WSLg, ost-test1 = same data as winpc Teams), harness --onedrive-fold-test / --calendar-window-test / --fold-hold-test: Home 946/800/782/780/700/670/660/540/520, Shared 946/800/700/600/520, My files 946/916/908/800/700 all match Teams' header widths, lines, glyphs and positions; Agent colour mark in light, dark and high contrast; Calendar menu Open in new window, window 946 x 593 "Calendar", Filter in "…", the window on last week while the main calendar kept this week (11 events), New event form and an event card in the window, its range dropped on close.

- Codex round 1 (PR #134): answers now carry their calendar (_from / calendarActionFrom) instead of an op queue; meeting tab settings reload the calendar they came from (619b3185). Re-checked live on testpc2 with the CI-built harness: the window's prefs and calendars came back to it, the window on last week (3 events) while the main calendar kept this week (11), form and card in the window, range dropped on close.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive's narrow Name cell, the colour Agent icon and Calendar in a window of its own, all as Teams desktop has them (PR #134).

- OneDrive at narrow widths: once a column drops, Home and Shared draw OneDrive's NameMetaDataCell. A line under the place line gives the activity, then the person, then the date and person, with the activity glyph, in 74 px rows (no header with Name alone). My files gets the icon column (People, the activity glyph) and a size or "Modified by …" line in 63 px rows, with Activity drawn 110 wide. The layout and rules live in onedrive_layout.mjs (node tests). Home's and Shared's grids and the files gutter now give Teams' exact column widths and breakpoints. Rust keeps OneDrive's open activities with their type, and Home's column still leaves them out. Dates wrap to two lines as OneDrive's do.
- Agent in OneDrive's type menus (More, All ▾) shows the colour Copilot mark (odsp-media copilot_v2 20) in light, dark and high contrast.
- Calendar's app bar menu offers Open in new window. CoreAppWindow hosts a CalendarView whose range lives in the backend's calendar_windows_json and whose actions carry their origin (_from → calendarActionFrom), so answers reach the calendar that asked. A meeting's tabs reload the calendar they came from. The toolbar items sit edge to edge as Teams'.

Tests: node --test desktop/tests/*.test.mjs; cargo test --lib -- files::; harness --onedrive-fold-test, --calendar-window-test and --fold-hold-test live on testpc2 as ost-test1 beside winpc Teams.
Specs: docs/spec/onedrive-rows.md, docs/spec/calendar.md.
Not verified: My files at 600 wide (Teams moves its card 4 px there); the favourite and offline icons in the narrow icon column (no favourites on the test accounts); joining from the Calendar window (not done live).
<!-- SECTION:FINAL_SUMMARY:END -->
