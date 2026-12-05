---
id: TASK-0555
title: >-
  Shifts' app-bar icon as Teams desktop: its colour tile, not a calendar-clock
  glyph
status: Done
assignee:
  - '@claude-t555'
created_date: '2026-12-05T10:26:00Z'
updated_date: '2026-12-05T13:52:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0554 against Teams desktop on testpc1 (2026-12-05, ost-test1). Teams desktop draws Shifts in the app bar as its own colour icon: a filled purple rounded square with a white clock hand. It looks the same selected or not, apart from the selection bar. OST draws the Fluent calendar-clock-20 glyph (filled when selected, since TASK-0554). Reference crop: the teamsref551 scratch folder (shifts-rail-crop-3x.png).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shifts' app-bar button shows the same icon as Teams desktop, selected and not, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find how Teams desktop draws Shifts' app-bar tile (its bundles on testpc1 and the live app bar).
2. Make OST draw the same from the app's definition at run time; no Microsoft artwork in the repo.
3. A test that fails without the fix.
4. Live: OST on linuxlt against Teams desktop on testpc1, Shifts selected and not.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
How Teams desktop draws Shifts (Teams 26334 on testpc1, its bundles and the live bar, 2026-12-05):
- Not the colour icon. Shifts isn't a core app (its definition in aggregatedEntitlements has isCoreApp false), so the apps platform gives it an outlineIcon, its definition's smallImageUrl (worker modules 95354 and 53044: `outlineIcon: !isCoreApp && !copilot ? smallImageUrl`). The bar's LaunchTile draws that outline icon as a mask in the tile's colour. Shifts' 32 px smallimage is a filled rounded square with the clock hand cut out, which is why it reads as a colour tile.
- The tile's colour (module 45234 `P`): colorNeutralForeground3, and colorNeutralForeground3BrandSelected when selected. Measured: #606060/#616161 not selected, #5C5FC7 selected, the hand is the rail's #EBEBEB showing through. Teams' own glyphs (Activity, Chat, Calls, Store, More) are #616161 too.
- The reference crop's "same selected or not" was wrong. Teams drops an app opened from View more apps from the bar as soon as you pick another app, so there was no unselected Shifts tile to compare. Pinned for a moment (ost-test1, restored afterwards), Teams shows it grey when not selected.

What OST did: with your apps loaded it already drew Shifts from its outline icon at run time (entryFor: iconUrl = outline). The calendar-clock glyph only shows before your apps load. Two differences remained: every rail glyph and outline icon was #424242 when not selected (Teams: #616161), and MultiEffect's default mask threshold made any non-zero alpha opaque, so the cut-out hand was thin and the corners hard.

Fix (no Microsoft artwork in the repo; the images come from the app's definition at run time, as before):
- desktop/qml/app_tile.mjs: Teams' rules, read from its code. The tile colour is NeutralForeground3 (theme.textSecondary), brand when selected. A non-core app gets its outline icon. A core app OST has no glyph for gets its colour icon as it is, 20 px, which covers any such app. View more apps shows the colour icon unless OST draws a glyph.
- AppRail.qml uses them; the outline mask keeps the icon's alpha (maskThresholdMin 0.5, maskSpreadAtMin 1.0, a smoothstep from 0 to 1).
- Harness: --app-bar-test ops open:<app>, go:<key>, rail:<app> (what a tile draws, plus a shot).

Test: desktop/tests/app_tile.test.mjs. Red check: against the old AppRail.qml, "the rail draws its tiles with app_tile.mjs" fails.

Live (linuxlt, harness build of this branch, ost-test1 = spatest, load ~3): Shifts from View more apps, then Calendar. Side by side with Teams on testpc1 (Shifts pinned there for the unselected state): both 16x16 tiles centred 33 px in, fill #616161 (Teams #606060) not selected and #5B5FC7 (Teams #5C5FC7) selected, with soft edges and the same hand. Loop still draws its brand outline. No "icon failed" in the log.

Follow-up filed: TASK-0556 (Teams drops the View more apps app from the bar when you switch away; OST keeps it).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Shifts' app-bar button now looks as it does in Teams desktop, selected and not.

Cause: Teams doesn't draw Shifts' colour icon. Shifts isn't a core app, so Teams draws its outline icon (the definition's smallImageUrl, a filled square with the clock hand cut out) as a mask in the tile's colour: colorNeutralForeground3 (#616161), brand when selected (Teams 26334's code, measured on testpc1). OST already used that outline icon once your apps had loaded. But it tinted every rail icon #424242 when not selected, and its mask turned any partly transparent pixel opaque, so the hand was thin and the edges hard.

Changes:
- desktop/qml/app_tile.mjs: Teams' tile rules. The colour is NeutralForeground3, brand when selected. A non-core app shows its outline icon; a core app without a glyph shows its colour icon as it is. View more apps shows colour icons.
- AppRail.qml uses them, and the outline mask keeps the icon's alpha (soft edges).
- Harness --app-bar-test: open:<app>, go:<key>, rail:<app>.
- No Microsoft artwork in the repo: the icons still come from the app's definition at run time.

Tests: desktop/tests/app_tile.test.mjs (fails against the old AppRail.qml); all 136 desktop node tests pass; ESLint and qmllint (0 above baseline) are clean.

Live: linuxlt (ost-test1) against Teams desktop on testpc1. Both show a 16x16 tile 33 px in, #616161 not selected and #5B5FC7 selected, with the same cut-out hand.

Follow-up: TASK-0556. Teams drops an app opened from View more apps from the bar when you switch away; OST keeps it.
<!-- SECTION:FINAL_SUMMARY:END -->
