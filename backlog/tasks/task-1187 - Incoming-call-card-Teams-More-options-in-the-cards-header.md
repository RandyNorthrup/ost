---
id: TASK-1187
title: 'Incoming call card: Teams'' More options in the card''s header'
status: To Do
assignee: []
created_date: '2026-12-26T03:09:00Z'
labels:
  - calls
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334's incoming 1:1 call toast (its own toasts window) has four buttons: More options (a menu), Dismiss notification, Accept with audio, Decline call (cb1226s, 2026-12-26 02:40 UTC, A-toast.json, read 5.5 s after the call started). OST's call card (NotificationBanners.qml callCard) has Dismiss notification and the accept/decline buttons but no More options. The menu's items weren't opened yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The items of Teams 26334's More options on an incoming 1:1 call toast are read live (opened, nothing pressed) and noted
- [ ] #2 OST's call card has the same More options button and items, each doing what Teams' does
- [ ] #3 A QML test and a red drill by name
<!-- AC:END -->
