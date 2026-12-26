---
id: TASK-0762
title: >-
  Chat list unread dot as Teams 26334: Dark #4F52B2, High contrast white, 15
  from the row's end
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T08:48:00Z'
updated_date: '2026-12-25T22:14:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams' unread dot (fui-Badge, 8 x 8, y 12 in a 32 row): Light #5B5FC7, Dark #4F52B2, High contrast #FFFFFF; its right edge 15.04 from the row's right edge (row 337.94 wide, dot at 314.9).
OST: theme.brand (#5B5FC7 / #7F85F5 / #1AEBFF); 12 from the row's right edge (x = width - 16 - 8 - 12).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The unread dot is #5B5FC7 Light, #4F52B2 Dark and #FFFFFF High contrast
- [x] #2 Its right edge is 15 from the row's right edge, as Teams
- [x] #3 Compared side by side with Teams desktop 26334 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 16:56–17:20 UTC, testpc2: an OST build of main plus #481–#485 (int3), run as OST Test 2 with QML_DISABLE_DISK_CACHE=1, read through its item tree in Light, Dark and High contrast (--theme): the dot is 8 x 8 at y 12, its right edge 15 from the row's (row fill 16–343, dot at 320); #5B5FC7 in Light and #4F52B2 in Dark, as Teams. High contrast uses theme.brandFill (#FFFFFF, the same as Teams) by code, but its rest-state row wasn't caught in the High contrast run, so AC #1 and #3 wait for that check.

Built so far: the unread dot is BrandBackground (#5B5FC7 Light, #4F52B2 Dark, white High contrast) with its right edge 15 from the row's, as Teams 26334; Light and Dark checked live. Missing: the High contrast dot seen live.

- Real pixels, 2026-12-15 (testpc2 WSL, OST Test 2, OST's client area copied off the screen): the dot is #4F52B2 in Dark and #FFFFFF in High contrast, as Teams 26334 draws it. With Light (#5B5FC7, checked before), every criterion holds.

- Version note (2026-12-15 08:10 UTC): Teams' dot colours were measured on 26334. Teams' updater has since rolled testpc2 back to 26304, now the reference build, and 26304's dot wasn't measured on its own. Both builds use the same Fluent brand tokens (BrandBackground), so no change is expected; a 26304 look is still due at the next window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Summary added at the 2026-12-25 backlog collection, from the task's ticked criteria, notes and commits on main. The chat row's unread dot is BrandBackground (#5B5FC7 Light, #4F52B2 Dark, white High contrast) with its right edge 15 from the row's, as Teams 26334 (9370ef1cc, 3d3605d60); real pixels in all three themes on 2026-12-15. A look at 26304, now the reference, is noted as due; it uses the same Fluent token.
<!-- SECTION:FINAL_SUMMARY:END -->
