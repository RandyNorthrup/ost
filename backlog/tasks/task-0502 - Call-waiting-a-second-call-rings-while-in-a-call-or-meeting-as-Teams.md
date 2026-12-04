---
id: TASK-0502
title: 'Call waiting: a second call rings while in a call or meeting, as Teams'
status: To Do
assignee: []
created_date: '2026-12-03T12:59:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0481 (2026-12-03). Teams desktop (ost-test1 on testpc1, in a 1:1 call with OST Test 3) shows a second incoming call as a toast over the call ("OST Test 2 is calling you", Accept / Decline) and keeps the call window as it is; if the caller gives up, Activity gets the missed call. OST (since TASK-0481) leaves the current call's window alone and doesn't show the second call at all while it rings; the service still reports it missed in Activity (an activity push "missedCall" arrived). Built so far: the busy check (CallSlot::busy) and the unanswered-while-busy bookkeeping in desktop/src/backend.rs (TASK-0481).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A second incoming call while in a call or meeting rings with Teams' incoming-call toast, over the current call
- [ ] #2 Accept holds the current call (or leaves a meeting as Teams asks) and answers the second; Decline ends only the second
- [ ] #3 If it rings out, the current call is untouched and the missed call shows in Activity
<!-- AC:END -->
