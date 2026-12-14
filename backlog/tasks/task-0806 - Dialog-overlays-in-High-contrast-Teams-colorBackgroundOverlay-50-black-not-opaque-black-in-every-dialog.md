---
id: TASK-0806
title: >-
  Dialog overlays in High contrast: Teams' colorBackgroundOverlay (50% black),
  not opaque black, in every dialog
status: To Do
assignee: []
created_date: '2026-12-14T06:13:00Z'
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
- [ ] #1 Every dialog overlay that used an opaque black in High contrast uses Teams' #80000000 there (and #66000000 otherwise) through theme.hc
- [ ] #2 A node test fails if any QML Overlay.modal colour has an opaque black (#000000, #FF000000, #000, black, or an alpha-1 Qt.rgba black)
- [ ] #3 Other overlay colours (media viewer dims, transparent overlays) are unchanged
<!-- AC:END -->
