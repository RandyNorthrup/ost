---
id: TASK-0731
title: >-
  Lines thinner than a device pixel vanish at 100 % scale (Settings, search
  cards and elsewhere)
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-12T04:40:00Z'
updated_date: '2026-12-24T05:46:00Z'
labels:
  - parity
  - desktop
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
OST draws most hairlines as filled Rectangles 0.67 tall (194 in desktop/qml on main), measured on winpc at 150 % where 0.67 is one device pixel. At 1x a 0.67 rectangle at a y whose fraction lies between .5 and .83 covers no pixel centre and is not drawn: on Settings ▸ App permissions only one of the fifteen row dividers showed, and the divider under each search message card's header was missing. Teams at 100 % draws these as 1 px lines (#F0F0F0 between app rows, #E0E0E0 at 0.67 coverage, 235, under a message card's header).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every 0.67 line (filled Rectangle, not a border) is at least one device pixel tall or wide at any scale (one shared hairline value, e.g. Theme's tableBorder), and none is skipped at 1x
- [ ] #2 Checked at 100 % and 150 % on Settings, search results and the chat list
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Real pixels under WSLg, 2026-12-23 20:42–20:43 UTC (testpc2, slot s0945a; a qmltestrunner scene of replicas, no account: a Settings list of 15 rows 42.7 tall from a 23.7 gap, search results' header line and three cards' dividers at fractional y, ten 0.67-wide toolbar separators at fractional x), main's 0.67 beside Theme's tableBorder (max(0.67, 1/dpr)), at QT_SCALE_FACTOR 1, 1.25 and 1.5:
- Settings dividers drawn: 0.67 gives 10/15 at 100 %, 13/15 at 125 %, 15/15 at 150 %; tableBorder 15/15 at each.
- Search results lines: 0.67 gives 8, 9 and 10 of 10; tableBorder 10 at each.
- Toolbar separators: 0.67 gives 10, 9 and 10 of 10; tableBorder 10 at each.
- So 0.67 skips lines at 100 % and 125 % and tableBorder draws every one at all three scales, each one device pixel (#E0E0E0, no faint half-covered rows). This is the replica scene; AC #2 still wants OST's own Settings, search results and chat list at 100 % and 150 %. Pictures: ~/.cache/ost-agents/shell-logs/s0945a-hl/.

- 2026-12-24, AC #1 code (branch task-0731-hairline-lint, built on the qmllint chain ql-round3e2 so no qmllint count rises; it lands after that chain):
  - tools/lint/qml_hairlines.py also counts a sub-pixel branch of a choice in a size (an input's line at rest, height: field.activeFocus ? 2 : 0.67); its --fix moved 275 lines to Theme's tableBorder, five more by hand. Four sub-pixel sizes that aren't lines are exempt with their reason (a folded section, a spacer twice, a glyph bar).
  - Twelve lines stay 0.67 as the lint's baseline (PostThread 6, SearchSuggest 4, ChatList 1, MeetingForm 1): delegates that still read the theme unqualified, where a tableBorder read would add a qmllint finding; each file's qmllint round moves them. So AC #1 is not met until those rounds land.
  - tableBorder is one device pixel on the lowest-scale screen (hairlineFor), not the first screen's.
  - tst_hairlines.qml (9 passed): the value at 100/125/150/200 % and mixed screens, and fifteen lines at Settings' fractional rows drawn one pixel thick. Red drills: the first screen only (mixed screens fail); a plain 0.67 (5 fail). The software renderer used by qmltestrunner rounds a 0.67 line to a row, so the skipping itself is only seen on a GPU (the WSLg scene above).
  - Lint tests 10 pass; red without the choice form (2 fail). Full QML suite on the chain: 91 files pass. qmllint on every changed file: none above the baseline.
- AC #2 needs OST's own Settings, search results and chat list at 100 % and 150 % on a box (a harness build; no account).
<!-- SECTION:NOTES:END -->
