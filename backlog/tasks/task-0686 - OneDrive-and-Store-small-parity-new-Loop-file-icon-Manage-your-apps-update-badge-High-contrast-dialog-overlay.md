---
id: TASK-0686
title: >-
  OneDrive and Store small parity: new Loop file icon, High contrast dialog
  overlay
status: Done
assignee:
  - '@claude'
created_date: '2026-12-11T23:58:00Z'
updated_date: '2026-12-14T06:53:00Z'
labels:
  - parity
  - desktop
  - files
  - store
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: Loop files in OneDrive's For you cards and Recent rows use the current Loop logo; Store's 'Manage your apps' button carries a red update badge ('1 app updates available'); in High contrast a dialog's overlay leaves the window visible behind it.
OST: the older Loop page icon, no update badge, and an opaque black overlay behind the app details dialog in High contrast.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Loop files show Teams' Loop icon in OneDrive (cards and rows)
- [x] #2 High contrast dialog overlays match Teams
- [x] #3 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 over CDP: OneDrive's Loop icons (the CDN item-types loop.svg; For you headers loop_16x1.svg) and the dialog overlay token in High contrast.
2. Replace ft-loop-20/32, add loop-product-16 for the For you header; Store dialogs' overlay through theme.hc.
3. Live check side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The Manage your apps update badge moved to a later task of its own (it needs installedAppsForUser.updateCount, a data change of its own).

- Live 2026-12-12 (testpc1, OST as test3 next to Teams' capture): For you cards head Loop files with Loop's product logo and show the new Loop tile icon; Recent rows show the new icon; the Store dialogs' High contrast overlay leaves the window visible as Teams (colorBackgroundOverlay rgba(0,0,0,0.5)).

- 2026-12-14, meetx (taking over the stale #445 on the coordinator's audit): rebased once onto main. One conflict, AppPermissionsDialog.qml: main had moved its content into a Loader (TASK-0492). Kept main's file and re-applied this PR's one line, the High contrast overlay #80000000.
- Re-checked against Microsoft's sources:
  - ft-loop-20 and ft-loop-32 are byte for byte the CDN's item-types/{20,32}/loop.svg (fabric-cdn-prod_20260506.001), and loop-product-16 is its brand-icons/product/svg/loop_16x1.svg.
  - The overlay is Fluent v9's colorBackgroundOverlay: blackAlpha[50] = rgba(0, 0, 0, 0.5) in High contrast (packages/tokens/src/alias/highContrastColor.ts), blackAlpha[40] in light. That is the theme.hc("#66000000", "#80000000") all eight Store dialogs now use.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive shows Teams 26304's current Loop icons, and Store dialogs dim the window in High contrast as Teams does.

Changes:
- ft-loop-20/32: Teams' item-types loop.svg (fabric CDN), used by Recent rows and the For you cards' tiles.
- loop-product-16: Loop's product logo (brand-icons loop_16x1.svg) heading For you cards of Loop files, as Teams.
- AppDetailsDialog, AgentStore, AppPermissionsDialog, StoreView, ManageAppsView, DeviceDetailsDialog, DeviceCartDialog and TabConfigDialog: the modal overlay is Teams' colorBackgroundOverlay in High contrast (50% black) instead of opaque black.

The Manage your apps update badge is a separate, later task.

Checks: live on testpc1 next to Teams' captures; qmllint 0 above the baseline.
<!-- SECTION:FINAL_SUMMARY:END -->
