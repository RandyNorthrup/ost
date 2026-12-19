---
id: TASK-0910
title: >-
  Calls: 'in a call on another device' without polling: OST reads the user call
  store every minute while idle, Teams reads it only on pushes
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-19T10:10:00Z'
labels:
  - calls
  - performance
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the compose agent's idle-traffic measurement (OST Test 2 on testpc2, against Teams desktop 26334.1703): in 10 idle minutes OST read the userstore active-calls endpoint (flightproxy) 10 times, and Teams made no requests. The reads come from Main.qml's 60 s Timer calling callBackend.refreshOtherDeviceCalls (other_device.rs, TASK-0399), which backs the banner 'You're in <title> on another device. Want to join on this one?'. Teams reads the store at start, when the app becomes active again, and on ActiveCallStart / ActiveCallEnd pushes (push events 115 / 116, relayed by SlimCore in the desktop app; src/api/active_calls.rs). OST gets no SlimCore pushes, so it polls. Built so far: the store read and the banner (TASK-0399/0408), plus reads at sign-in, on window activation, on a chat push that says a call started or ended (event_hub::call_activity), and 3 s after OST's own call starts or ends. To do: find what tells Teams (web as well as desktop) about a call on another device without polling. Candidates: a Trouter or registrar event type (115/116 through a registration OST makes or could make), a chat-service push, or an endpoint-presence change. Check whether OST already receives it or can subscribe. Then drop the timer and rely on that push plus the existing triggers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What tells Teams about a call on another device is named with evidence (bundle code path and a live capture), and OST receives it (already, or through a subscription it now makes)
- [ ] #2 The once-a-minute store read is gone; OST reads the store only on that push and the existing triggers (sign-in, activation, call-activity chat push, own call start or end). Idle for 10 minutes, it makes no store reads, as Teams makes none
- [ ] #3 Live: with OST idle, the other device starting a call shows the banner (and ending it takes it down) about as quickly as in Teams
- [ ] #4 If no push OST can get exists, that is shown with evidence before any timer is kept, and a kept timer is the slowest that still meets the live check
<!-- AC:END -->
