---
id: TASK-0556
title: >-
  App opened from View more apps leaves the app bar when you switch away, as
  Teams desktop
status: In Progress
assignee:
  - '@agent-tile556'
created_date: '2026-12-05T13:35:00Z'
updated_date: '2026-12-05T15:04:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0555 on testpc1 (Teams 26334, ost-test1, 2026-12-05): open Shifts from View more apps and it takes the bar's extra slot under the divider, selected. Pick Calendar and Teams drops Shifts from the bar at once. OST keeps it there unselected (AppRail.qml openApp/openedEntries keep it in 'opened'). Check Teams' code for the hoisted tile's lifetime before changing it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Switching from an app opened from View more apps to another app removes it from the app bar as Teams desktop does, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's app bar code on testpc1 (hoistedItem, isInUse, overflowItems) and drive Teams there as ost-test1: View more apps, another app, Back, a deep link, an app notification, search, reopening.
2. AppRail: drop the kept 'opened' list; the extra tile is the app in use while the bar doesn't show it (app_tile.mjs hoisted). View more apps leaves the app in use out; its search covers every app (moreAppsRows).
3. node tests in app_tile.test.mjs (red without the fix); harness --app-bar-test logs current/hoisted/rows and a search op.
4. Live: linuxlt harness build side by side with Teams on testpc1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 (testpc1, ost-test1, 2026-12-05), code: async-entry module 221020 (the app bar context) sets hoistedItem in an effect on [sorted apps, overflowIndex, index of the app with isInUse]: the in-use app when its place is at or past overflowIndex (not shown on the bar) and it has no anchoredIndex, else none. isInUse follows the bar selection (appbarTeamsSelectionSubscription: appBarSelectionChanged {selectedApp, unselectedApp}). overflowItems (View more apps) = apps past overflowIndex filtered !isInUse && no anchoredIndex. The flyout's search builds its list from overflow + locked + pinned + hoisted + anchored, each id once. The hoisted tile renders after the pinned ones (T1 after Dh in gO), before Store/More.

Live on testpc1: Shifts from View more apps -> tile under Copilot, selected, and Shifts is gone from View more apps; Calendar -> Shifts leaves the bar and is back in View more apps; Back -> Shifts selected and hoisted again; msteams:/l/entity/42f6c1da-.../shifts -> same hoisted tile; search "Shi" with Shifts open lists Shifts, "Cal" lists Calendar and Calls (pinned), "Sto" lists Store. msteams:/l/app/<id> opens the app's details dialog, not the app. An app's activity notification (Viva Learning's in Activity) opens in Activity's own pane: Activity stays selected and nothing is hoisted. Reopening Shifts from View more apps after Calendar reloads it at its welcome page (the inner "You're not on a schedule yet" page is lost): Teams keeps an app's page only through its opt-in app caching (appCaching* ECS settings), which Shifts doesn't use. Pins on testpc1 untouched (Activity, Chat, Calendar, Calls, OneDrive, Copilot).
<!-- SECTION:NOTES:END -->
