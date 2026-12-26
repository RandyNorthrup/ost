---
id: TASK-1187
title: 'Incoming call card: Teams'' More options in the card''s header'
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T03:09:00Z'
updated_date: '2026-12-26T13:25:00Z'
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
- [x] #1 The items of Teams 26334's More options on an incoming 1:1 call toast are read live (opened, nothing pressed) and noted
- [ ] #2 OST's call card has the same More options button and items, each doing what Teams' does
- [ ] #3 A QML test and a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26334's toast More options read live (done, #1).
2. OST's call card gets the same More options button and its one item, Go to Call settings, opening OST's call settings as Teams' does (#2).
3. A QML test of the button, its item and what it opens, with a red drill by name (#3).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ticked #1 2026-12-26 with this evidence: read live 2026-12-26 13:08 UTC on testpc1 (Teams 26334, OST Test 1 receiving OST Test 5's 1:1 call; slot cb1226v, leg T, read only: nothing in the menu pressed). The incoming toast's More options lists one item, "Go to Call settings"; no dialog opens; Accept is still there after Escape, and the call was then taken with audio (the slot's out/T-toastmore.json).
<!-- SECTION:NOTES:END -->
