---
id: TASK-0675
title: >-
  Settings > General: Opening content in Teams windows as Teams 26334 (preview
  tiles and content table)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:56:00Z'
updated_date: '2026-12-12T05:14:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams 26304: two cards. 'Opening content in Teams windows' (Open incoming notifications and links in the main window or a new window. This will only apply to this account.) and 'Starting chats' (Create new chats in the main window or a new window. This will only apply to this account.), each with two 169 x 133 image radio tiles (Main window, New window) 14 apart.
OST: one card 'Opening content in OST windows' with two pictures and a Content / Main window / New window radio table (Notifications and links to chats, channels, and messages; New chats).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Keyboard and screen-reader names match Teams
- [ ] #2 Checked side by side with Teams desktop in Light, Dark and High contrast
- [ ] #3 General shows Teams 26334's one card: the two preview tiles (164 x 130, framed) and the Content / Main window / New window table, each row choosing that content's window as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 on testpc1 (ost-test1) showed two tile cards; Teams 26334 on testpc2 (ost-test2), the build to match, shows one card that absorbed Starting chats: preview tiles then a radio table (CDP measurements 2026-12-12).
2. Keep the one card; tiles 164 x 130 with Teams' frame, the table at 26334's widths (324 / 108 / 108), rows as tall as their text, radios centred; each row a keyboard radio group.
3. Keep the image radio tiles' radio-group keys (Chats page tiles).
4. qmllint; live check in Light, Dark and High contrast.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-12, Teams 26334 on testpc2 (ost-test2), at 984: "Opening content in Teams windows" is one card. Subtitle "Choose to open the following content in either the main window or a new window. This will only apply to this account."; two preview tiles 164 x 130 (1 px #E0E0E0 frame, radius 4, padding 8, picture 148 x 88, label 4 under it) 12 apart, 16 under the subtitle; the table 16 under them: Content 324 wide, Main window and New window 108 each, header 29, rows 48 (two lines) and 32, radios centred. That is the newer form (it absorbed Starting chats, as winpc's 26304 already showed on 2026-11-20); ost-test1 on testpc1's 26304 still shows the older two tile cards. OST follows 26334.
<!-- SECTION:NOTES:END -->
