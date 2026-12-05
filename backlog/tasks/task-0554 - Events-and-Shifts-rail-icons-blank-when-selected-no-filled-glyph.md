---
id: TASK-0554
title: Events and Shifts rail icons blank when selected (no filled glyph)
status: Done
assignee:
  - '@slim550'
created_date: '2026-12-05T10:07:00Z'
updated_date: '2026-12-05T10:44:00Z'
labels:
  - bug
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0550's AppImage smoke tests, and the same in 0.4.2 and on main: the log says `icon failed: ticket-diagonal-20-filled`. The app rail draws a selected app's glyph with its "-filled" twin, as Teams desktop does (AppRail.qml: `modelData.icon + "-filled"`). Events' ticket-diagonal-20 had no filled file, so the selected Events button showed no icon. Shifts (calendar-clock-20) had the same gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test fails when an app rail glyph lacks its regular or filled icon
- [x] #2 Selecting Events in the app rail shows the filled ticket glyph in the brand colour, as Teams desktop does (checked side by side on testpc1)
- [x] #3 No rail app logs 'icon failed' when selected (Shifts' selected glyph loads too)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Root cause: the app rail draws a selected app's glyph as `modelData.icon + "-filled"` (AppRail.qml). Events' glyph is ticket-diagonal-20, and Shifts' is calendar-clock-20. Neither had a -filled file in desktop/assets/icons, so FluentIcon logged `icon failed: ticket-diagonal-20-filled` and the selected button was empty. This happened in 0.4.2 and on main.

Fix: ticket-diagonal-20-filled.svg and calendar-clock-20-filled.svg, byte for byte from Fluent UI System Icons 1.1.347 (pinned commit 6c2c9075), with their fluent-sources.tsv rows and THIRD-PARTY-NOTICES lines. `fluent_icons.py --check` passes.

Test: desktop/tests/rail_icons.test.mjs reads AppRail.qml's glyphs map and extraApps and fails if any rail glyph lacks its regular or filled file. Red check: without the new files it lists both missing.

Teams desktop reference (testpc1, ost-test1, 2026-12-05):
- Events selected: a filled ticket at an angle in brand purple, the app pinned temporarily to the rail.
- Shifts: Teams draws Shifts' own colour tile, a purple rounded square with a white clock hand. It isn't a Fluent glyph, so that difference is filed as TASK-0555.
- Loop: an outline icon in brand colour (OST does the same from the manifest's outline icon).

Live (linuxlt, harness build of this branch, OST Test 3): Events from More apps. The rail button shows the filled brand-coloured ticket (same shape as Teams' crop), and the log has no "icon failed".
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Events (and Shifts) now show their glyph when selected in the app rail.

Cause: the rail draws a selected app with its "-filled" icon, as Teams desktop does. Events' ticket-diagonal-20 and Shifts' calendar-clock-20 had no filled file, so the selected button was blank and the log said `icon failed: ticket-diagonal-20-filled`.

Fix: both filled icons from Fluent UI System Icons 1.1.347 (MIT), listed in fluent-sources.tsv and the third-party notices.

Test: desktop/tests/rail_icons.test.mjs fails whenever a rail glyph lacks its regular or filled icon.

Live: on linuxlt the selected Events button shows the filled brand-coloured ticket, matching Teams desktop on testpc1. Shifts' own colour tile in Teams is a separate parity item, TASK-0555.
<!-- SECTION:FINAL_SUMMARY:END -->
