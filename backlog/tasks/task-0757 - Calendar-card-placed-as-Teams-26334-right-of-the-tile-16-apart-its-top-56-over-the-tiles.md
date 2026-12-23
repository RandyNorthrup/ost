---
id: TASK-0757
title: >-
  Calendar card placed as Teams 26334: right of the tile, 16 apart, its top 56
  over the tile's
status: In Progress
assignee: []
created_date: '2026-12-12T08:17:00Z'
updated_date: '2026-12-23T05:56:00Z'
labels:
  - calendar
  - card
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 opens an event's card to the right of its tile, 16 px from the tile's right edge, and to its left (16 px) only when it doesn't fit; the card's top is 56 above the tile's, kept 28 clear of the calendar's foot (tiles at frame x 637, 813, 989, 1165: cards at 882, 990 right of them, at 652 and 760 left of the Thursday and Friday tiles; a 292 tall card for a tile at y 612 moved up to 484). OST puts it on the left first, 8 px from the tile, its top 8 above the tile's. Measured 2026-12-12 07:59-08:13 UTC (2026-12-12 23:59-00:13 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852 (the calendar frame 1532 x 804 at 68, 48; x and y below in the frame unless marked), with OST Test 3's invitations "OST audit invite ..." on Dec 15-18; OST fix build 8bf3472d in testpc2 WSL as ost-test2. Screenshots t2_* (Teams) kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card opens right of its tile, 16 apart, or left when it doesn't fit, as Teams
- [ ] #2 Its top is 56 over the tile's, kept 28 clear of the calendar's foot (check the top too)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (26c4df618, 1edb08a74): the card opens right of its tile, 16 apart, or left when it doesn't fit; its top 56 over the tile's, kept 28 clear of the calendar's foot; --cal-peek-tile opens it as a tap on the tile and logs both places. Live, Light (2026-12-14 04:43 UTC / 2026-12-13 20:43 PT, cal16 as OST Test 2, 1600 x 852): tile [286,459,235,35], card [537,403,389,104]: 16 right of the tile (521 + 16 = 537) and 56 over its top (459 - 56 = 403). Left: AC #2's clamps (a tile near the calendar's foot and its top), AC #3 (Dark and High contrast by a tile; the card's own colours are a task of their own (#575)). Screenshots are kept by the calendar agent.

Built so far: the card opens right of its tile, 16 apart, or left when it doesn't fit (AC #1); its top 56 over the tile's, kept 28 clear of the calendar's foot (calendar_layout.js; a low tile's card stays inside the window: 2026-12-15 14:49 UTC, cal16). Open: AC #2's top-edge check measured beside Teams, and AC #3's side-by-side.

Audit (calendar agent, 2026-12-23, against main 2b0b7cbe9): on main the card opens right of its tile, 16 apart, or left when it doesn't fit, and its top is 56 over the tile's, kept 28 clear of the calendar's foot (CalendarView: y = max(8, min(height - card - 28, tile.y - 56))). AC #1 stays ticked; the bottom clamp was seen live in cal16.
Left (live, Teams and OST, OST Test 2, test events):
- AC #2's top edge: a tile in the grid's first visible hour, whose card would rise above the calendar. Measure where Teams puts the card's top (OST clamps it 8 down) and the bottom clamp beside Teams.
- AC #3: the card by a tile in Dark and High contrast in both apps.
- Code: the top clamp's 8, if Teams differs.
<!-- SECTION:NOTES:END -->
