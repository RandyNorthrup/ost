---
id: TASK-1231
title: >-
  Calls: a camera or share turned on in the first ~50 s of an answered 1:1 call
  with Teams desktop is lost
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-26T23:31:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 refuses our re-offer with "Negotiation is in progress" for about 50 s after OST answers a 1:1 call, until Teams' own re-offer (the one that adds the data line) arrives. A camera or share turned on in that time is lost: 0.6.x sends the re-offer once; main tries four times, 2 s apart (GLARE_FALLBACK, TASK-0906), then gives up with "The call didn't take your camera". Measured 2026-12-26 on linuxlt (OST, test4) answering Teams desktop 26334 on testpc2 (test5), three calls: Teams' re-offer came 50 s after the answer each time, and the camera never came on. Between two Teams clients the camera comes on within a second or two, so Teams doesn't keep a negotiation open that long there: something after our answer may be missing or wrong (an acknowledgement, a media state message, the data line not taken in the first answer, ICE or DTLS state on Teams' side).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Why Teams keeps a negotiation open for about 50 s after OST answers is found and written down: a Teams-to-Teams capture of the first seconds after an answer beside ours, the place in Teams 26334's code that refuses with "Negotiation is in progress" and what ends it, and the kept logs (OST as caller and as callee, older Teams versions, a first offer that already has video)
- [ ] #2 If the cause is ours, it is fixed: after answering, the camera and the share come on within seconds of the press
- [ ] #3 A camera or share press refused because a negotiation is in progress stays pending until the other side's own re-offer has been answered, then goes out once; the button shows it is on its way as Teams shows it; a second press takes it back; the call's end drops it; no giving up after a fixed number of tries
- [ ] #4 Tests with a mock peer that refuses for 50 s on a stepped clock: camera, share, both, a press taken back, the call ended meanwhile; red on the old code
- [ ] #5 Live: the camera turned on in the first 50 s of an answered 1:1 with Teams desktop reaches Teams (its Call health shows our video)
<!-- AC:END -->
