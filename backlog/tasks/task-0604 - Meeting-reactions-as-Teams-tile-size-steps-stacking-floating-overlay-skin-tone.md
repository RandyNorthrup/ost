---
id: TASK-0604
title: >-
  Meeting reactions as Teams: tile size steps, stacking, floating overlay, skin
  tone
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §8.3 L1384-1400): on the sender's tile only the latest reaction, centred over a dimmed tile, 4250 ms, emoji size by tile height (<100 → 42, <150 → 56, <280 → 84, <410 → 112, <715 → 140, <875 → 168, else 224), a stack at most 8. Floating overlay over the stage: 56 px (74 when the overlay is ≥1228 wide), rising over 2.133 s with cubic-bezier(0,0.83,0.19,1.09), opacity peaks at 31.2% and holds to 67.2%, random scale/travel when 3+ are concurrent, a 25-step x pattern, capacity 50/100, cap 12. Skin tone applies to like, applause, okay, wave, handshake, luck. (Expanded set and Alt+Shift+1…5 are off live.)
Gap items: docs/parity/gaps-calls-meetings.md §11 (Receiving reactions, Skin tone: 2 items).
Built so far: send and receive (TASK-0035, src/calling/outgoing.rs:3293); tile reaction fixed at 84 px for 4.25 s (desktop/qml/CallWindow.qml:242, 5047).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A received reaction shows on the sender's tile at Teams' size for the tile height, over a dimmed tile, for 4250 ms
- [ ] #2 Reactions float up over the stage with Teams' timing, easing, sizes and spread
- [ ] #3 Your reactions carry your skin tone and others' show in theirs
- [ ] #4 Checked side by side with Teams desktop in the test meeting with several senders
<!-- AC:END -->
