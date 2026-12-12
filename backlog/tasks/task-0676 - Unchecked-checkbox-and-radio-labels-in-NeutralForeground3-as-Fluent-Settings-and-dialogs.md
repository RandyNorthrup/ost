---
id: TASK-0676
title: >-
  Unchecked checkbox and radio labels in NeutralForeground3 as Fluent (Settings
  and dialogs)
status: To Do
assignee: []
created_date: '2026-12-11T23:56:00Z'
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
Teams (Fluent v9 Checkbox and Radio): an unchecked option's label is colorNeutralForeground3 (#616161 Light; Dark and High contrast per tokens) and a checked one's colorNeutralForeground1 (#242424). Seen in Settings > General ('Open application in background' grey while unchecked, 'New window' radio grey), Chats, Calls and the app dialogs.
OST draws every label in #242424 (SettingsParts CheckRow and RadioRow, and the image radio tiles).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Unchecked checkbox and radio labels use NeutralForeground3 and checked ones NeutralForeground1 in Light, Dark and High contrast, as Teams
- [ ] #2 Hover and disabled colours match Teams
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
