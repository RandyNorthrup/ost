---
id: TASK-0558
title: 'App bar: pinned apps that don''t fit move to View more apps, as Teams desktop'
status: Done
assignee:
  - '@agent-appbar557'
created_date: '2026-12-05T15:04:00Z'
updated_date: '2026-12-05T18:07:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0556 in Teams 26334's code (async-entry module 221020, the app bar context): the bar measures which tiles fit (visibilityVector → setOverflowIndex); locked and pinned apps past overflowIndex leave the bar and join View more apps (overflowItems = the sorted apps from overflowIndex on, minus the app in use and anchored ones), and picking one of them hoists it under the bar's last tile until another app is picked. OST's rail shows every pinned app and clips the ones that don't fit in a short window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a window too short for every pinned app, the ones that don't fit are in View more apps and the bar shows the rest, as Teams desktop does, checked side by side
- [x] #2 Picking such an app shows it under the bar's tiles until another app is picked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's app bar code on testpc1 (async-entry: Iht visibility vector, bottom padding effect, module 218744 sizes, overflowItems/hoistedItem) and measure the thresholds live by resizing Teams.
2. app_tile.mjs barFit/barLayout (Teams' rule, incl. the hoisted tile's room and its history), moreAppsRows lists the overflowed pinned apps first with a divider.
3. AppRail: shownEntries/overflowEntries from barLayout, the hoisted tile under an inset divider; Ctrl+1… unchanged.
4. node tests (red on main), harness height:<px>, live side by side on linuxlt vs testpc1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 (testpc1, ost-test1, 2026-12-05), code: the app bar (async-entry Lht/Iht) asks one media query per locked or pinned tile, `(max-height: elementHeight*(i+1) + bottomPadding + topMargin px)`. A tile shows while the window is taller, the first always (setMinimumVisibleElementCount 1), and setOverflowIndex is the first that doesn't. The bottom padding is UH 4 + Ga + KA 40 + ze*h. Ga is a tile (View more apps), plus one when there's a hoisted tile, plus one per anchored tile (Store unless unpinned). ze is 1 + the mtma hub's pinned edges. h is GR(): 44, or 56 with app names (module 218744). overflowItems = sorted apps from overflowIndex on, minus isInUse and anchored; the flyout groups them with Qpt (locked/pinned, a divider, the rest). The hoisted tile renders after the visible pinned ones under an inset Divider (margin 2 0, NeutralStroke2). Ctrl+1… are bound to every pinned item (J), shown or not.

Live on testpc1, resizing the Teams window (viewport = window - 8, first tile at 48): 486 px shows Activity…Calls (4). OneDrive appears at 490 (not 486) and Copilot at 534 (not 530): 220 px kept, so ze = 2 with ost-test1 signed in alone. Teams' minimum window is 367 px (2 tiles). At 486, View more apps lists OneDrive, Copilot, a divider, Shifts, Viva Learning, …. OneDrive picked from it shows under Calendar after a divider (5 px lower), Calls leaves for View more apps (now first), and Calendar puts Calls back and drops OneDrive. Window restored maximized on Chat; no pins changed.

Fix: app_tile.mjs barFit/barLayout (Teams' rule, iterated from what the bar showed, as Teams' effects settle) and moreAppsRows' overflow group; AppRail shownEntries/overflowEntries/hoisted divider; Main hubPinned (mtmaHub.pinned). Tests: 4 new in app_tile.test.mjs (barFit fails on main). Harness --app-bar-test: height:<px>, shown/overflow in APPBAR lines.

Live on linuxlt (harness build from testpc2 + OST_QML_DIR, OST_PROFILE=test2 because ost-test1's spatest and default profiles there hold expired tokens with no refresh token; camera /dev/nonexistent-appbar557; load 0.0). Window 600 (OST's minimum), rail 497 tall: Activity, Chat, Calendar, Calls, OneDrive, Copilot shown, Events (OST Test 2's 7th pin) at the top of View more apps above a divider. Teams on testpc1 with the same 497 px from its first tile (window 553) shows its 6 pins. open:Events puts Events under OneDrive with the divider, and Copilot leaves for View more apps (the same rule as Teams' OneDrive/Calls at 486). go:calendar drops Events back to View more apps. height:720 shows all 7.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned apps that don't fit a short window now move to View more apps, as in Teams desktop 26334.

Teams' rule (async-entry app bar code, measured on testpc1): pinned tile i shows while the window is taller than the first tile's top + (i + 1) tiles + the room kept under them. That room is 4, a tile for View more apps, a tile for the hoisted tile if any, a tile per anchored tile (Store), 40, and (1 + the hub's pinned edges) tiles. The first tile always shows. The apps that don't fit join View more apps at its top, above a divider. Picking one hoists it under an inset divider, which may push another pinned app off the bar until another app is picked. Ctrl+1 … still open every pinned app.

Changes:
- app_tile.mjs: barFit and barLayout (Teams' rule, settled from the previous state as Teams' effects are); moreAppsRows lists the overflow group first.
- AppRail.qml: shownEntries and overflowEntries; the hoisted tile under a divider; hubPinned.
- Main.qml: hubPinned from mtmaHub.pinned.
- Harness --app-bar-test: height:<px>; APPBAR lines list shown and overflow.
- docs/desktop.md and the help page.

Tests: node --test desktop/tests/app_tile.test.mjs (4 new, red on main). Live: linuxlt (OST Test 2, rail 497 px) against Teams on testpc1 at the same rail space and at 486 px.

Not covered: Teams' dot on View more apps when an overflowed app has a badge.
<!-- SECTION:FINAL_SUMMARY:END -->
