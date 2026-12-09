---
id: TASK-0624
title: >-
  Raise hand as Teams: announcements, skin tone, raised-hand popup, auto-lower,
  10 s rollback, Ctrl+Shift+L
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §7 L712-729, §13 L962): announcements "Your hand is raised." / "Your hand is lowered."; the published raiseHands state and the hand emoji carry your skin tone; a "Someone raised a hand" popup for 10 s ("{name} + # other(s)"), not while the roster is open or someone is in the lobby; auto-lower after 3000 ms of speaking: "We noticed you've spoken." / "Lowering your hand in a few seconds" [Keep it raised]; optimistic update rolled back after 10 s without confirmation; Ctrl+Shift+L announces raised hands.
Gap items: docs/parity/gaps-calls-meetings.md §10 (Label/announcements, Skin tone, popup, Auto-lower, Optimistic rollback, Ctrl+Shift+L: 6 items).
Built so far: Raise button label/tooltip (desktop/qml/CallWindow.qml:6198), rank order (TASK-0597), lower others/all (src/calling/outgoing.rs:1004, 2791), failure rollback with "Couldn't raise your hand. Try again." (desktop/src/backend_calling.rs:6936), Ctrl+Shift+K; skinTone is always 0 (src/calling/outgoing.rs:557).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Raising and lowering announce Teams' strings
- [ ] #2 Your hand state and emoji use your skin tone as Teams does
- [ ] #3 Teams' raised-hand popup shows for 10 s under Teams' conditions
- [ ] #4 Speaking 3 s with your hand up starts Teams' auto-lower prompt with Keep it raised
- [ ] #5 An unconfirmed raise rolls back after 10 s; Ctrl+Shift+L announces raised hands
- [ ] #6 Checked side by side with Teams desktop in the test meeting
<!-- AC:END -->
