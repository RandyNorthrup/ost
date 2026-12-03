---
id: TASK-0478
title: >-
  1:1 call with Teams desktop on the LAN connects without audio (DTLS timeout),
  no Share, and Leave fails
status: To Do
assignee: []
created_date: '2026-12-03T09:20:00Z'
labels:
  - calling
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0469 (remote control certification, 2026-12-03): OST Test 3 in OST (testpc1 WSLg, mirrored networking) called OST Test 2 (Teams desktop on testpc2, same LAN). Teams answered; ICE connected to 10.10.11.205:50006, then "WebRTC audio failed: DTLS handshake timed out". The call showed "Connected without audio", Share was unavailable (can_share=false), so remote control in a 1:1 call couldn't be tried, and Leave logged "hang up failed: No way to end this call" (the window kept the call until it ended from the other side). Evidence: docs/qa/remote-control/w17-1to1.log.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A 1:1 call between OST and Teams desktop on the same LAN connects with audio (DTLS completes)
- [ ] #2 Leave ends a 1:1 call whose media failed
- [ ] #3 Screen sharing and give/take control work in a 1:1 call with Teams desktop, or the reason they can't is documented
<!-- AC:END -->
