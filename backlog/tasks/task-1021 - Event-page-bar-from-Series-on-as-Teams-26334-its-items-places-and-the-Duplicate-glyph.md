---
id: TASK-1021
title: >-
  Event page bar from Series on, as Teams 26334: its items' places and the
  Duplicate glyph
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-23T05:57:00Z'
updated_date: '2026-12-31T17:38:00Z'
labels:
  - calendar
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0812's side by side (cal33, 2026-12-18) left two small differences on an organizer's event page bar. From Series on, Teams 26334's items sit 3 to 5 px further right than OST's, because Teams' Event toggle is a little wider. And Teams' Duplicate glyph differs slightly from OST's. Everything else on the bar matched in Light, Dark and High contrast.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Event toggle's width and the places of the items after it match Teams 26334's at 1600 px, measured side by side
- [x] #2 The Duplicate button's glyph is Teams' own
- [x] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Every item's place and width read from Teams 26334's page in slot s1021 (2026-12-31, OST Test 5's own Teams meeting, 1516 x 796 at 100 %, the same in Light, Dark and High contrast). The difference was not the text widths (OST Sans gives Event 33.75, Teams 33.78): a label stands 6 after its icon, not 4, and the buttons have a 1 px edge and 6 (or 12) in, where OST had numbers taken at 150 %. With them every item is within 0.3 px of Teams' (tst_outlook_bar_places). Duplicate's glyph: the task before for the same finding.
Seen there too: Teams has Delete (a bin alone) for a meeting nobody is invited to, OST Cancel; filed on its own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The event page's command bar has its items where Teams 26334 has them, and Duplicate has Teams' icon.
<!-- SECTION:FINAL_SUMMARY:END -->
