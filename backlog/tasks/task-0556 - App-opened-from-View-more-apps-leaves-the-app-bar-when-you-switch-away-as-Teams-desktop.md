---
id: TASK-0556
title: >-
  App opened from View more apps leaves the app bar when you switch away, as
  Teams desktop
status: Done
assignee:
  - '@agent-tile556'
created_date: '2026-12-05T13:35:00Z'
updated_date: '2026-12-05T15:39:00Z'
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
- [x] #1 Switching from an app opened from View more apps to another app removes it from the app bar as Teams desktop does, checked side by side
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

Fix: AppRail keeps no list of opened apps. hoistedEntries = app_tile.mjs hoisted(current, bar keys, [add, more]) mapped to its entry, so the extra tile is the app in use while the bar doesn't show it; openApp just selects. View more apps' rows come from moreAppsRows: the unpinned apps minus the app in use, or, with a search, every app (flyout, bar, hoisted, Store when pinned). Main.qml's uninstall and Office navigateBack no longer prune the list. Tests: 3 new in desktop/tests/app_tile.test.mjs (the rail one fails on main's AppRail.qml). Harness --app-bar-test now logs current/hoisted/rows and has search:<text>.

Live (linuxlt, harness build of this branch from testpc2, OST_PROFILE=spatest = ost-test1, OST_CAMERA_DEVICE=/dev/nonexistent-t556, load 0.0) against Teams on testpc1: open:Shifts -> hoisted Shifts under Copilot, selected; View more apps without Shifts (starts at Loop, as Teams); search Shi -> Shifts, Cal -> Calendar, Calls, Sto -> Store (as Teams); go:calendar -> hoisted none, Shifts back at the top of View more apps (as Teams). Server pins unchanged (Activity 1, Chat 3, Calendar 6, Calls 7, OneDrive 8, Copilot 9); nothing was pinned or unpinned on testpc1. Viewing Activity on testpc1 marked its 4 unread items read.

Not changed here: app state on reopen (TASK-0557), bar overflow in short windows (TASK-0558), the search flyout's height and clear button (TASK-0559). OST has no route for personal-app entity links (msteams:/l/entity/...: "unsupported"), so that entry point has no OST counterpart yet; every OST path that opens an app (View more apps, AgentStore/app details Open, Office files, Back) now hoists the same way.

Review (Codex on #258) and a closer read of Teams' flyout (async-entry: Qpt groups, Cr matcher, the Sht Store footer), checked on testpc1: a search lists the locked and pinned apps, a divider, then the rest; within each group, names that start with the text first, then names with a word that starts with it (Loop doesn't match "o"), each by name. Escape with text empties the box, and a second Escape closes. An unpinned Store isn't searched; its footer stays during a search unless nothing is found (Teams then shows "No results found" and "Search in Store", TASK-0559). OST now does the same (app_tile.mjs searchMatch and moreAppsRows; AppRail's divider row, Escape and Store footer). A bar app found by a search opens as its tile does (pickNow, so Chat and Teams in Separate view go through collabPicked).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An app opened from View more apps now stays on the app bar only while you use it, as in Teams desktop: pick another app and it leaves the bar.

Teams' rule (Teams 26334's app bar context, async-entry module 221020, confirmed on testpc1): the bar's extra tile (hoistedItem) is the app in use (isInUse follows the bar's selection) whenever the bar doesn't show that app and it isn't anchored (Store). Teams works it out again on every selection change. It sits under the pinned apps. View more apps leaves out the app in use, and its search covers every app: unpinned, pinned, the extra tile and Store. Opening the app from a deep link or with Back hoists it the same way. An app's Activity notification opens in Activity's pane and hoists nothing. Teams reloads Shifts when you reopen it, because only apps that opt in to app caching keep their page.

Changes:
- app_tile.mjs: hoisted() and moreAppsRows(), with Teams' rules written out.
- AppRail.qml: no more kept 'opened' list. hoistedEntries comes from hoisted(current, bar keys), openApp just selects, and View more apps' rows come from moreAppsFor(query).
- Main.qml and HarnessTimers.qml no longer prune the list. --app-bar-test logs current/hoisted/rows and has search:<text>.
- docs/desktop.md and the help page describe the behaviour.

Tests: node --test desktop/tests/app_tile.test.mjs (3 new; the rail check fails on main's AppRail.qml). Live: linuxlt harness build (ost-test1) side by side with Teams on testpc1. Shifts hoisted and missing from View more apps; search Shi/Cal/Sto gives the same rows as Teams; Calendar drops Shifts and returns it to View more apps.

Follow-ups: TASK-0557 (app caching on reopen), TASK-0558 (bar overflow in short windows), TASK-0559 (search flyout height and clear button).
<!-- SECTION:FINAL_SUMMARY:END -->
