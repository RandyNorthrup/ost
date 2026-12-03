---
id: TASK-0481
title: >-
  A second incoming call that rings out while in a meeting replaces the meeting
  window with Call ended
status: To Do
assignee: []
created_date: '2026-12-03T10:18:00Z'
labels:
  - calling
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0469 (2026-12-03 10:05 UTC): OST Test 3 was in a scheduled meeting (OST in testpc1 WSLg) when OST Test 2 called it 1:1. The log says "second incoming call while busy; ignoring", then "call ended by the other side was_ringing=true was_active=false" when the caller hung up. The call window then showed "OST Test 2 | OST" with "Call ended" instead of the meeting, though the meeting went on in the background (roster updates kept coming): the meeting's controls (Take control, Share, Leave) were gone until OST was restarted. Teams keeps the meeting on screen and only shows the missed second call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A second incoming call that rings and ends while in a call or meeting leaves the current call's window as it was
- [ ] #2 The missed second call shows as Teams shows it (a missed-call notice), not as the current call ending
<!-- AC:END -->
