---
id: TASK-1241
title: >-
  Search results: Back from an opened chat skips them, and the search box has no
  edge in High contrast
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-27T01:42:00Z'
updated_date: '2026-12-27T06:53:00Z'
labels:
  - search
  - parity
  - a11y
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two faults read in main's code (70a4378c9) while TASK-0945 was reviewed. Neither has been looked at in the running app or beside Teams yet.

- Back's list: opening a chat from a search result first switches to Chat and then selects the chat (Main.qml, the results page's onOpenChat and onOpenChannel). The switch alone records the chat that was open before as a place of its own (navRecord). So Back from the opened chat goes to that old chat, and only a second Back to the results. Other places in Main.qml that switch to Chat and then select a chat (the search suggestions, Calendar, Activity) have the same two steps.
- High contrast: the title bar and its search box are both black, and the box has a border only while the keyboard is in it (TitleBar.qml, the search box's border.color). At rest nothing shows where the box is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Back from a chat opened from a search result returns to the results, and one Back is enough from the other places that open a chat; a test covers it
- [ ] #2 In High contrast the search box's edge at rest looks as Teams' does (Teams read first)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on task-1241-search-back (991d17ae8).

AC #1: the history moved into desktop/qml/NavHistory.qml (Main.qml keeps navStack, navIndex and navApplying as aliases); switching to Chat counts once the turn is over, when whoever switched (a search result, a suggestion, Calendar, Activity and the rest) has selected its chat, as a chat's own change already did; any other app counts at once. tst_nav_history.qml (7 cases: a chat from the results is one place and Back goes to the results, the chat that was open, the app bar's Chat alone, another app at once, nothing while a place is applied) passed on Qt 6.11.2 and 6.10.2; with Chat counted at once it fails with [chat:old, search, chat:old, chat:found]. title_nav.test.mjs holds Main.qml's wiring to it (red with the old onCurrentChanged).

AC #2 open: Teams 26334's bundle doesn't settle it. Its High contrast theme makes colorTransparentStroke #ffffff (OST's transparentStroke the same), but the title-bar search box's own rest border wasn't found in the search chunks read (search-app, search-lazy-chunk: their HighContrast styles are the results page's tabs and filters). It needs Teams in High contrast looked at.

Built so far: #1 (a chat opened from a search result, a suggestion, Calendar, Activity or any place that switches to Chat and selects a chat is one place in Back's list). Open: #2, Teams in High contrast looked at (looks-next.md, "Test PC with Teams in three themes").
<!-- SECTION:NOTES:END -->
