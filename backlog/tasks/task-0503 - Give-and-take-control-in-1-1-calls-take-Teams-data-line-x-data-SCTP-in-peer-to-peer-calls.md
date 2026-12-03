---
id: TASK-0503
title: >-
  Give and take control in 1:1 calls: take Teams' data line (x-data, SCTP) in
  peer-to-peer calls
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
Found in TASK-0478 (2026-12-03, OST Test 3 in OST on linuxlt and OST Test 2 in Teams desktop on testpc2, a direct 1:1 call). Screen sharing works both ways, but control doesn't: Teams' presenter toolbar shows Give control disabled, and as a viewer of OST's screen Teams offers no Request control. Teams' re-offers in the call (right after it connects and with its share) carry a data line, m=x-data 3481 RTP/SAVP 127 126 (a=label:data, a=x-data-protocol: rtp sctp), which OST answers with port 0 (turned down). In meetings that line is the media processor's data channel that remote control runs over (meeting_media.rs); a peer-to-peer call has no processor, so the two clients must run the data channel themselves. Evidence: docs/qa/remote-control/w17-1to1-share-control.txt. Built so far: the meeting data channel (datachannel.rs, meeting_media.rs) and the control state machine (screen_control.rs), which OST uses in meetings only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST accepts the x-data line Teams offers in a 1:1 call and runs its data channel (both when OST calls and when it answers)
- [ ] #2 Teams desktop's Give control lists OST, and Request control shows on OST's shared screen in a 1:1 call
- [ ] #3 The W and O remote-control rows pass in a 1:1 call against Teams desktop on Windows 11
<!-- AC:END -->
