---
id: TASK-0685
title: >-
  Settings read before sign-in are read again after signing in (Read receipts
  showed Off)
status: To Do
assignee: []
created_date: '2026-12-11T23:58:00Z'
labels:
  - desktop
  - settings
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
OST started with an expired test1 profile, then signed in through ost-signin: Settings > Chats and channels showed Read receipts Off while the account has them On (Teams shows On). The start-up load had failed ('read receipts setting: Token expired and no refresh token') and nothing loaded it again after the sign-in; calling settingsBackend.loadReadReceipts() afterwards gave true.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After signing in (first sign-in or a token refresh failure), the settings loaded at start (read receipts and the other server-backed settings) load again
- [ ] #2 Read receipts shows the account's value after a sign-in from a signed-out start
<!-- AC:END -->
