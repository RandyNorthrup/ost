---
id: TASK-0414
title: >-
  OneDrive narrow Activity in Name cell, colour Agent icon, Calendar Open in new
  window as Teams
status: In Progress
assignee:
  - '@t414'
created_date: '2026-12-01T09:55:00Z'
updated_date: '2026-12-01T09:56:00Z'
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
- [ ] #1 At narrow widths OST's OneDrive folds dropped columns into the Name cell at Teams' breakpoints and with Teams' layout: Home and Shared show the activity, the person, or the date and person under the place line with the activity glyph in 74 px rows (no header when only Name is left); My files shows the size or Modified by line and the activity and sharing glyphs in 63 px rows; checked side by side with Teams desktop on winpc
- [ ] #2 The Agent entry of OneDrive's type menus (Home's and Shared's More, the narrow All menu) shows Teams' colour Copilot mark in light, dark and high contrast, checked side by side with Teams desktop
- [ ] #3 Calendar's app bar menu offers Open in new window; Calendar opens in a window of its own (Teams' 946 x 593 child window titled Calendar) that works fully there (navigation, views, the event card and pages, New event, Meet now), keeps its own range and replies apart from the main window's calendar, and is checked side by side with Teams desktop
- [ ] #4 Tests cover the fold rules, the Agent icon and the two calendars' separate state (node tests, cargo tests, harness), and docs/spec is updated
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
