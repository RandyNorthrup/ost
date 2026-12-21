---
id: TASK-0671
title: >-
  Search results page as Teams: centered 816 column, All tab sections and
  carousels, Copilot button
status: In Progress
assignee:
  - '@test-infra'
created_date: '2026-12-11T23:54:00Z'
updated_date: '2026-12-21T06:19:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-21 (test-infra): re-measured against Teams desktop 26334 on testpc1 (ost-test1, query "ost", the page held at 984 x 780 over CDP; testinfra/search671). Teams now: the column is 816 at most, centred left of the 14 px scrollbar gutter, padding 30 left, 60 right of the tab row and 8 right of the results. The tabs and results start at 141. All's sections are 778 wide; the other tabs' cards are 760 (Files at 143). All lists People, Messages, Group chats, Channels, Files and Meetings in that order, although the service sent meetings, people, messages, group chats, channels, files. People, Group chats and Channels are carousels with Previous/Next at the heading's right end: People 246 x 80 cards 10 apart (8 of them), the others 294 x 80, 8 apart (3). "Send feedback" has a row of its own above the first section. Meetings is now a main tab (+2: Images, Communities). There is no Open Copilot button at the tab row's end for ost-test1 (only the app bar's Copilot app), so OST showing none matches (AC #3, as Teams decides).
<!-- SECTION:NOTES:END -->
