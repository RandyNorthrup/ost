---
id: TASK-0806
title: >-
  Dialog overlays in High contrast: Teams' colorBackgroundOverlay (50% black),
  not opaque black, in every dialog
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-14T06:13:00Z'
updated_date: '2026-12-14T06:14:00Z'
labels:
  - desktop
  - parity
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams dims the window behind a dialog with Fluent v9's colorBackgroundOverlay: blackAlpha[40] = rgba(0,0,0,0.4) in light, and blackAlpha[50] = rgba(0,0,0,0.5) in High contrast (packages/tokens/src/alias/highContrastColor.ts). So in High contrast the window stays visible behind a dialog. TASK-0686 (#445) fixed the Store's eight dialogs. The rest of OST's modal dialogs still use theme.hc("#66000000", "#000000") (root.th / root.ui alike), hiding the window behind them with opaque black in High contrast: about 26 Overlay.modal uses on main, among them AboutBotDialog, ChatList, CallsView, Conversation, ComposeBox (2), CustomizeReactions, ExistingPageDialog, ReportDialog and TaskModuleDialog.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every dialog overlay that used an opaque black in High contrast uses Teams' #80000000 there (and #66000000 otherwise) through theme.hc
- [x] #2 A node test fails if any QML Overlay.modal colour has an opaque black (#000000, #FF000000, #000, black, or an alpha-1 Qt.rgba black)
- [x] #3 Other overlay colours (media viewer dims, transparent overlays) are unchanged
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- All 26 Overlay.modal colours of theme.hc("#66000000", "#000000") (theme / root.th / root.ui) now use "#80000000" in High contrast, across 25 files. That includes the Store's eight from TASK-0686 (#445): the change is identical, so whichever merges first, the other merges cleanly.
- Teams' value is Fluent v9's colorBackgroundOverlay: blackAlpha[50] = rgba(0, 0, 0, 0.5) in High contrast and blackAlpha[40] in light (packages/tokens/src/alias/highContrastColor.ts, lightColor.ts).
- Unchanged:
  - the other overlay colours: Qt.rgba(0, 0, 0, 0.4) x82, theme.pick 40%/50% x9, the 75% media-viewer dims, "transparent" x4, Qt.rgba(0, 0, 0, 0.2), and one pick with an 80% High contrast;
  - none is opaque.
- desktop/tests/dialog_overlay.test.mjs: finds every Overlay.modal colour in desktop/qml (127). It fails on any opaque black (#000000, #FF000000, #000, black, alpha-1 Qt.rgba) and requires hc() overlays to be ("#66000000", "#80000000"). It fails 2 of 4 without this change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In High contrast, every OST dialog now dims the window behind it with Teams' colorBackgroundOverlay (50% black) instead of hiding it with opaque black, as TASK-0686 did for the Store's dialogs.

Changes:
- 26 Overlay.modal colours in 25 QML files: theme.hc("#66000000", "#80000000").
- desktop/tests/dialog_overlay.test.mjs guards it: no dialog overlay may use an opaque black, and hc() overlays use Teams' 40% / 50%.

Tests: node --test desktop/tests/; qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
