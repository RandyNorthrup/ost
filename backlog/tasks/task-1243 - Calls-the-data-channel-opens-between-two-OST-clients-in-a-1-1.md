---
id: TASK-1243
title: 'Calls: the data channel opens between two OST clients in a 1:1'
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-27T01:53:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a 1:1 call between two OST clients the call's data channel never opens, so nothing sent over it arrives between them (the peer's video subscription, which holds a camera to the size of its tile, among it). Seen in every OST-to-OST 1:1 tried, with 0.6.8 and main; the code is as it is since 4b6aa1d27. run() in src/calling/datachannel.rs drops the SCTP association the peer opened, because that association still reads as closed until the handshake's third message arrives. Both halves are needed: OST accepts the association the peer opens, and both ends settle on the same association when both open one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An association the peer opens is accepted and used, also while it still reads as closed before the handshake completes; it is not dropped
- [ ] #2 When both ends open an association at the same time, both settle on the same one and the channel opens once
- [ ] #3 Tests: two OST data-channel ends over a DTLS pair open the channel and carry a message both ways, with either side first and with both at once; red on the old code
- [ ] #4 Live: in a 1:1 between two OST clients the data channel opens on both sides and the peer's video subscription arrives
<!-- AC:END -->
