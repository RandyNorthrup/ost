---
id: TASK-0396
title: 'Channel meeting tabs: Move left and Move right as Teams'
status: Done
assignee:
  - '@t396'
created_date: '2026-11-30T01:29:00Z'
updated_date: '2026-11-30T03:51:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-0395. On a channel meeting's page, Teams' chevron menu on the open added (app) tab has Move left and Move right (off when last), placing the tab among the meeting's own tabs (on "Design review", Move left put the SharePoint tab "Home" before Meeting Whiteboard; Move right put it back). OST's added tabs live on the meeting's channel post (api::tab_add::meeting_post) and its menus leave Move out (chat_tabs filters moveLeft/moveRight for a post home). Built so far: the chevron menu (Reload tab, Open in browser, Rename, Settings, About this tab, Remove) and the overflow submenu as Teams (TASK-0395). Research first how Teams stores the order (the post's tab property kept order 110000 after Move left then Move right) and how it orders the built-in meeting tabs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Move left and Move right show on the open added tab's chevron menu as Teams (Move right off when last) and move it among the meeting's tabs as Teams does, stored as Teams stores it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams on winpc (CDP, read the tab list's React props, capture the network) and its bundles (454179 tab list, 937313 usePlatformTabReorder, worker FEt): which tabs can move, where they go, what is stored.
2. api::tab_add::meeting_tab_moves (pure, tested with Teams' observed cases); keep Move left/right in a channel meeting tab's menus; backend.meetingTabMoves.
3. MeetingForm: session tab order (reset when the added tabs change), Move in the chevron and row right-click menus (not under +N), enabled as Teams.
4. Harness --move-meeting-tab=<name>:<L|R...> with --move-open.
5. Live: OST on linuxlt (spatest = ost-test1) beside Teams on winpc, moves both ways, order after reopen in each; tabs added for the test removed.
6. Spec docs/spec/add-a-tab.md; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams research (winpc as ost-test1, Teams 26304, "Design review"; tab list React props read, every request of the page and its workers captured): added SharePoint "Home" (order 110000) and later "News" (120000) in Teams. The meeting's own tabs have no isNotDraggable/additionalData; added tabs carry {order}. Move shows in the open tab's chevron and a row tab's right-click menu (also on the open tab, which shows its chevron menu), not under +N. Move left off for the first tab and the first shown after it (Home walked to after Chat, then off); Move right off when last, for an open tab pulled in from +N, and from the open tab on for the last shown before +N. Target = place in the row -/+ 1 in the whole list (module 454179 Ht, dnd-kit arrayMove): Home pulled in after Meeting Whiteboard went before it.
- Nothing is stored: usePlatformTabReorder (937313) asks updatePlatformTab {threadId, tab:{id, order}} without the post; the worker (FEt) looks in the channel's own thread, doesn't find the tab, sends nothing. No request on any move (also Home moved after News, computed order 130000); reopening the page showed Home, News after Q&A again.

- Built: api::tab_add::meeting_tab_moves (tests from the cases above), backend.meetingTabMoves, MeetingForm session tab order (reset when the added tabs change), Move in the chevron and row right-click menus (left out under +N; a right click on the open tab shows its chevron menu, as Teams), harness --move-meeting-tab=<name>:<L|R...> with --move-open. 17 tab_add tests passed (GitHub agent build).
- Live (linuxlt spatest = ost-test1, beside Teams on winpc; "Design review" with the Teams-added SharePoint tabs Home 110000 and News 120000): OST opened Home pulled in after Breakout rooms (Q&A and News under +2): chevron Move left on, Move right off; under +N no Move. Six Move lefts walked Home to after Chat, then Move left was off; right-click with Details open: Move left off, Move right on. News: left, left, right placed as Teams. Read again: Home, News after Q&A, orders 110000/120000.
- Both ways: Teams' session moves (Home before Q&A; later News before Home) didn't show in OST (stored order); after OST's moves Teams, reopened, showed the stored order. No chat service write was captured from Teams for any move.
- Cleanup: Home and News removed in Teams (PUT on the post's property with ""); OST reads no added tab on the post (as found).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Move left / Move right on a channel meeting's added tabs, as Teams.

Cause:
- OST left Move out of a channel meeting tab's menus (chat_tabs filtered it for every post home). Teams' tab list (module 454179) offers Move on the open tab's chevron and on a row tab's right-click menu (not under +N). Move left is off for the first tab and the first shown after it; Move right is off when last, for an open tab pulled in from +N, and, from the open tab on, for the last tab shown before +N; the tab goes to its place in the row -/+ 1, counted in the whole list.
- Teams stores nothing: its reorder asks the worker to update the tab on the channel's own thread (without the post), which doesn't hold it, so no request is sent and reopening shows the stored order.

Fix:
- api::tab_add::meeting_tab_moves (pure) and backend.meetingTabMoves; chat_tabs keeps Move for a channel meeting's tabs.
- MeetingForm: the page's session tab order (dropped when the added tabs change, as Teams' list takes them afresh); Move on/off and placed as Teams in the chevron and row menus, left out under +N; a right click on the open tab shows its chevron menu.
- Harness --move-meeting-tab=<name>:<L|R...> with --move-open.
- Spec docs/spec/add-a-tab.md.

Tests: tab_add unit tests (meeting_tabs_move_as_teams, Teams' observed cases); 17 passed.

Live: OST (linuxlt, ost-test1) beside Teams (winpc, ost-test1) on "Design review" with two SharePoint tabs: menus, on/off states and placements as Teams; a move in either client never reaches the other, and both show the stored order when the page opens again; Teams sent no request for any move. The tabs added for the test were removed; the post has no tab left.
<!-- SECTION:FINAL_SUMMARY:END -->
