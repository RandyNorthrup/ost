---
id: TASK-1056
title: 'OneDrive: Shift+click selects a range of files'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-24T03:47:00Z'
updated_date: '2026-12-27T01:44:00Z'
labels:
  - desktop
  - onedrive
dependencies: []
references:
  - desktop/qml/OneDriveView.qml
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' OneDrive selects every item from the last one picked to the one Shift+clicked, in the lists and on the tiles. OST has no range selection: Shift+click acts as a plain click (found while fixing Ctrl+click, TASK-1053).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shift+click in a folder's list, in Home's or Shared's list, or on the tiles selects every item from the last one clicked to this one, in the order shown
- [x] #2 Ctrl+Shift+click adds that range to the selection already there
- [x] #3 A QML test covers both, red on the code before the change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far on task-1056-onedrive-range: Shift+click and Ctrl+Shift+click select a range in a folder's list, Home, Shared and on the tiles (OneDriveView.qml selectRange, visibleOrder: the order shown, on the tiles the folders first), on the item and on its selection circle (clickCircle). Written with Gemini Neon, read line by line and completed here.

Evidence (Claude cloud machine, Qt 6.10.2, 2026-12-27, before the circles): the 5 tests of tst_onedrive_shift_click.qml green, all 172 QML test files green (merged with TASK-1005's change), QML lint clean. With OneDriveView.qml as before the change all 5 tests are red at their first Shift+click compare. Three single faults put in on purpose are red where expected: the tiles in list order (tiles), the range's start moving with each Shift+click (folder list, back again), Ctrl+Shift replacing the selection (folder list, Home, Shared, tiles).

The circles (2026-12-27, after Codex's remark on #1096; laptop, Qt 6.11): test_selection_circles for the folder list, Home and the tiles red at the first compare before the change, green with it; tst_onedrive_ctrl_click.qml, tst_nested_taps_proof.qml and tst_onedrive_view_rows.qml green.

OneDrive's own list code (public files, builds 2026-11-06.005 and 2026-12-11.004, read, not run): Shift on a selection circle selects a range, from the first selected item, or with none selected from the focused one. It treats Ctrl+Shift like Shift alone, and with nothing selected or focused it selects nothing. The tiles do the same for Shift. The handler for a row's click in Shared by you looks at Ctrl only. OneDrive's own list wasn't read as far as that.

Left: the live comparison with Teams, for a row, a circle and a tile: Shift+click, Ctrl+Shift+click, and Shift+click with nothing clicked before (OST selects only that item).
<!-- SECTION:NOTES:END -->
