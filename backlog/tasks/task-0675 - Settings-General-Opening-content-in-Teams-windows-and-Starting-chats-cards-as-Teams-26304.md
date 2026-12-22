---
id: TASK-0675
title: >-
  Settings > General: Opening content in Teams windows and Starting chats cards
  as Teams 26304
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-11T23:56:00Z'
updated_date: '2026-12-22T00:26:00Z'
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
- [ ] #1 General shows the two cards with Teams' texts and image radio tiles, each tile choosing that content's window as before
- [ ] #2 Keyboard and screen-reader names match Teams
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
From Teams 26334's bundle (settings-app, framework strings, module 598716), 2026-12-22:
1. Layout by ECS, as Teams' General page: Core.enableConsolidatedWindowModeSetting on: one card "Opening content in Teams windows" (pictures, then a Content / Main window / New window table) with rows Notifications and links to chats, channels, and messages (Core.enableWindowModeLayout), Pages (Core.enableFCMWindowModeSetting), New chats (Chat.enableNewChatPopOut, unless Messaging.enableComposeDisabledBasedOnPolicy and chat is off by policy). Off: a card each, with two image radio tiles (Main window, New window): "Opening content in Teams windows" (Open incoming notifications and links in the main window or a new window. This will only apply to this account.), "Open pages in Teams window" (Open in the main window or a new window. ...), "Starting chats" (Create new chats in the main window or a new window. ...). Prod defaults: enableWindowModeLayout false, enableNewChatPopOut true on desktop platforms, the FCM and consolidated flags unset.
2. Stores: content: Teams' client preference windowing.shouldOpenContentInNewWindow (OST: its local openContentIn); pages: messagingSettings.shouldOpenFCMInNewWindow; new chats: messagingSettings.alwaysPopOutNewChat.
3. OST: the cards by flags (backend.ecsSetting), Teams' strings pinned to their ids, the tiles (picture, label, a filled radio icon when chosen) with keyboard and screen-reader names as Teams' ImageRadioGroup; a harness forcing each flag set; QML tests.
4. Live (slot): which layout the test accounts get, and the cards side by side in Light, Dark and High contrast.
<!-- SECTION:PLAN:END -->
