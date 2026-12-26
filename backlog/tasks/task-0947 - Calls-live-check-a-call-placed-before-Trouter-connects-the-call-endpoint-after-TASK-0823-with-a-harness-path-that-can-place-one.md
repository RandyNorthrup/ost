---
id: TASK-0947
title: >-
  Calls: live-check a call placed before Trouter connects (the call endpoint
  after TASK-0823), with a harness path that can place one
status: To Do
assignee: []
created_date: '2026-12-22T00:13:00Z'
updated_date: '2026-12-26T05:35:00Z'
labels:
  - calls
  - trouter
  - live-check
dependencies:
  - TASK-0823
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0823 moves the published call endpoint to the surl of trouter.connected on the v4/c socket, and a call placed before Trouter is up waits for that endpoint (trouter::endpoint_for_call). #833's check E (2026-12-21, leg E3) could not place such a call: the call command was written 2 s after launch, but the test harness's --rc-commands timer only runs once the main window is up. On that start the window came up about 23 s after launch, 53 ms after "Trouter connected", so the call went out after Trouter was connected (it connected; the early path wasn't exercised). Both fresh starts that day connected Trouter about 22 s after OST's first log line.

Built so far: the endpoint wait itself (TASK-0823, #833) and its unit tests; check E's runner (call bar agent) with the legs around it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test-harness way to place a call before Trouter is connected (a launch argument or a commands timer that runs from start), in test-harness builds only
- [ ] #2 Live: a call OST places in its first seconds, before "Trouter connected" (logged order), waits for the endpoint and connects with Teams desktop, its call events arriving on the v4/c socket
- [ ] #3 The same with OST_TROUTER_SOCKETIO=1 (the socket.io fallback)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 not built: the --rc-commands timer lives in HarnessTimers.qml, made with the main window (Main.qml:744); no launch argument or from-start timer. #2 and #3 open (live, after #1): a test-harness OST on the laptop calls Teams desktop on a test PC, 2 accounts, about 20 + 15 min.

State check 2026-12-26 (main babc5d5f7): To Do is the true status, and nothing is ticked because nothing is proven. The description's 'Built so far' is groundwork from TASK-0823 (#833: the endpoint wait and its unit tests) and check E's runner, not work on these criteria. Missing: #1, a test-harness way to place a call from start (a launch argument or a commands timer that doesn't wait for the main window), then #2 and #3 live with it.
<!-- SECTION:NOTES:END -->
