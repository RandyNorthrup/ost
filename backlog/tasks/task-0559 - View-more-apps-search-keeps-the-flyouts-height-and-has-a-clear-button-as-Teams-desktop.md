---
id: TASK-0559
title: >-
  View more apps search: full height, clear button and No results found, as
  Teams desktop
status: Done
assignee:
  - '@agent-appbar557'
created_date: '2026-12-05T15:29:00Z'
updated_date: '2026-12-05T18:07:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0556 side by side with Teams 26334 on testpc1 (ost-test1, 2026-12-05). With text in View more apps' search box, Teams keeps the flyout at its full height (the rows found at the top, empty space under them) and shows a clear (X) button at the box's right end. When nothing matches, it shows "No results found", a divider and a "Search in Store" link (the tenant's appAcquisitionLinks[0], which searches the Store for the text). OST shrinks the flyout to the rows found, has no clear button and shows an empty list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With a search typed, View more apps keeps its height and shows Teams' clear button, which empties the box, checked side by side with Teams desktop
- [x] #2 When nothing matches, View more apps shows No results found and Search in Store, which opens the Store's search for the text
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's flyout (async-entry Tht, Griffel classes menuScrollContainer/FitContent/noResultsContainer, the clear button and acquisition link) and check it live on testpc1.
2. app_tile.mjs flyoutListCap/flyoutListFits; AppRail list height, clear button, No results found + Search in Store (StoreView.showSearch).
3. node tests (red on main), harness flyoutstate/clear/instore, live side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 (testpc1, ost-test1, 2026-12-05), code (async-entry Tht, Griffel CSS): menuScrollContainer is height 420px, max-height 50vh (30vh at max-height 400px), and fit-content while the flyout's overflowItems count (ac, unfiltered by the search) is under 10. noResultsContainer has the same 420/50vh and never fits. contentAfter clear button (small transparent Button, Dismiss20Regular, aria-label flyoutSearchClearButtonAriaLabel) clears and focuses the box. No results: noResultsText, a Divider and the first appAcquisitionLinks button (AddSquare20Regular, colorBrandForeground1) whose click fires appAcquisitionLinkClick {searchQuery}, which opens viewStoreApp({keyword}), and the Store footer is hidden.

Live on testpc1 (window 720): View more apps 422 px tall; "Shi" keeps 422 with Shifts at the top and an X ("Clear search", 24 x 24, 10 px in); Clear search empties the box. "zzz" shows "No results found", a divider and "Search in Store"; that opens the Store at Search results for "zzz".

Fix: app_tile.mjs flyoutListCap/flyoutListFits; AppRail list height, clear button, No results found + Search in Store (storeSearchRequested -> StoreView.showSearch). Tests: 2 new in app_tile.test.mjs (fail on main). Harness: flyoutstate, clear, instore.

Live on linuxlt (test2, window 720): Shi -> flyout 422, list 356 (cap), clear shown; clear -> text "", box kept; zzz -> No results found + Search in Store, list box full height, no Store footer; instore -> Store, Search results for "zzz". Screens side by side with testpc1's look the same.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
View more apps' search now works as in Teams desktop 26334: the flyout keeps its height, the box has a clear button, and a search with no match shows "No results found" with "Search in Store".

Teams' rules (async-entry Tht and its CSS, checked on testpc1): the list is 420 px, at most 50vh (30vh in a window 400 px or shorter). It fits its rows only while fewer than 10 apps are listed without a search, so a search keeps the height. The clear button (Dismiss 20, "Clear search") empties and focuses the box. No match shows a full-height box with "No results found", a divider and "Search in Store", which opens the Store's search for the text.

Changes:
- app_tile.mjs: flyoutListCap and flyoutListFits.
- AppRail.qml: the list height, the clear button, No results found and Search in Store (storeSearchRequested).
- StoreView.qml: showSearch.
- Harness: flyoutstate, clear and instore.
- Docs and help.

Tests: node --test desktop/tests/app_tile.test.mjs (2 new, red on main). Live: linuxlt side by side with Teams on testpc1.
<!-- SECTION:FINAL_SUMMARY:END -->
