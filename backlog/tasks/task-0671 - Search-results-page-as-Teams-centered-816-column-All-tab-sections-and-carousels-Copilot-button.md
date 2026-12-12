---
id: TASK-0671
title: >-
  Search results page as Teams: centered 816 column, All tab sections and
  carousels, Copilot button
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:54:00Z'
updated_date: '2026-12-12T03:05:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: the results column has max-width 81.6rem (816) centered (margin auto) with padding-left 30 / right 8, so at 984 the tabs and sections start at x 141 and run to 919; 'Open Copilot' (100 x 32, outline, Copilot icon) at the end of the tab row (x 854). The All tab lists People, Messages, Group chats, Channels, Files, Meetings; People (and Group chats, Channels) are horizontal carousels of 246 x 80 cards 10 apart (photo with presence, bold match, alias/email) with Previous/Next (24 px) at the header's end and a 'More people' link under them.
OST: the column starts at x 180 and is about 690 wide; no Copilot button; All shows Meetings, People, Messages with People as a vertical list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The results column is positioned and sized as Teams (816 max, centered, 141 at 984) on every tab
- [ ] #2 All shows Teams' sections in Teams' order with People, Group chats and Channels as carousels (Previous/Next, More ... links) and opens each as Teams
- [ ] #3 The Open Copilot button sits at the tab row's end as Teams (opens Copilot with the query, or is hidden when Copilot isn't available, as Teams decides)
- [ ] #4 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 over CDP (testpc1): the SERP column at 984/1280/1600/1920 (emulated), the All order (MainLine ranking, People in the ContextRegion, the meetings answer), the carousels (sizes, paging, names, More cards), Open Copilot (size, behaviour, Alt+C).
2. Rust: the All order from the reply (people first, MainLine without Answer/People cards, meetings last), test.
3. QML: the column geometry, SearchCarousel.qml for People/Group chats/Channels, Send feedback row, Open Copilot.
4. qmllint; live check in Light, Dark and High contrast.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 (testpc1 2026-12-12): column 816 max centred past the 14 px scrollbar, content 30 in (All 778, others 760, Files 32 in); from 1280 the column is the title box's width (624/664/760) centred 3 left of the window's middle, tabs 2 further in. Next moves three cards; the last page ends at the strip's end. Chevrons are brand (#BDBDBD inactive) with no hover fill and a tooltip. More cards: 44 px round BrandBackground2 tile with a 16 px NeutralForeground3 icon (people / people team). Open Copilot opens Copilot beside the results with the query (aria-keyshortcuts Alt+C), 100 x 32, radius 8 outline, transparent at rest.
<!-- SECTION:NOTES:END -->
