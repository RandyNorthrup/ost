---
id: TASK-0850
title: >-
  App rail count badge where Teams draws it (14 px right of the icon's left
  edge, 4 px above its top)
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-17T00:39:00Z'
updated_date: '2026-12-17T01:48:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26304.1215.5447.8183 on winpc (OST Test 1, 2026-12-15): the Chat count is a fui-CounterBadge 16x16 at 36,97 on a 68x44 button at 0,92 whose 24 px icon is at 22,101, so the badge sits at the icon's x+14, y-4. OST drew it at the icon's x+16, y-2 (parent.width / 2 + 4, 6): 2 px right and 2 px low, and a two-digit count reached further into the icon.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Chat, Activity and Teams count badges sit at the 24 px icon's x+14, y-4, with app names shown or not, as Teams 26304 draws them
- [x] #2 The app bar's count badges are filled as Teams fills them (rgb(218,59,1)), and the badges Teams fills otherwise keep their own colour
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AppRail.qml: the count badge sits at the rail icon's x+14, y-4 (was parent.width / 2 + 4, 6: the icon's x+16, y-2).
- desktop/tests/tst_app_rail_badge.qml: Chat (3) and Activity (25) badges, names off and on; red drill: with the old position both cases fail (16 vs 14).

Badge fills, read in Teams 26304.1215.5447.8183 on winpc as OST Test 1 (2026-12-17 01:45 UTC, light theme, every visible fui-Badge on Chat, Activity and a chat):
- App bar Chat count (fui-CounterBadge, 16x16, 10px/600): rgb(218,59,1), Fluent's colorPaletteDarkOrangeBackground3 (#DA3B01 in its light and dark palettes). OST's rail badge now uses it (theme.railBadge); it was theme.badge #C4314B.
- The chat list's own count (a 16 px "1") and its 8 px unread dots, and the title bar's 10 px More options dot: brand rgb(91,95,199), not the red. Not changed here.
- Not seen in the survey: an Activity count (none was pending), a tab count (none), and the title bar's collapsed app bar count (the bar wasn't collapsed); OST's collapsed-bar badge in TitleBar.qml keeps theme.badge until it is measured.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The app rail's Chat, Activity and Teams count badges sit where Teams 26304 draws them: 14 px right of the 24 px icon's left edge and 4 px above its top, with app names shown or not (OST had them 2 px right and 2 px low).

Tests: desktop/tests/tst_app_rail_badge.qml (qmltestrunner, offscreen), failing on the old position.

The rail's count badge is filled rgb(218,59,1), as Teams' app bar count is (theme.railBadge); the test checks it too.
<!-- SECTION:FINAL_SUMMARY:END -->
