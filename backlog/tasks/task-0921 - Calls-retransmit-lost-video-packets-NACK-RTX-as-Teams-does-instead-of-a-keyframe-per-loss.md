---
id: TASK-0921
title: >-
  Calls: retransmit lost video packets (NACK + RTX) as Teams does, instead of a
  keyframe per loss
status: To Do
assignee: []
created_date: '2026-12-20T17:06:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/652
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST answers a peer video line with rtcp-fb nack pli and ccm fir only: no generic nack and no RTX payload type, although Teams offers rtcp-fb * nack and RTX (apt=114/119/122 in Teams desktop 26334 1:1 offers). So a receiver that loses one packet of our camera or shared screen cannot ask for it again; it asks for a keyframe instead, and Teams desktop does so at what looks like its limit of one request every ~4.5 s. Measured 2026-12-20 (the PLI bisect for #652, Teams desktop 26334.1703 on testpc2 Wi-Fi receiving OST on testpc1): with 7-62 lost units seen inbound on the same link, OST at 960x540 30 fps got 22-29 keyframe requests in 2 min (every 4.47 s), main at 640x360 15 fps 5-6 (every ~10 s); a loss-free run got 4; Teams web on a wired PC got 0. Each request costs an IDR and a short freeze on the receiving side. Teams recovers single losses by NACK and RTX (RFC 4585 generic NACK, RFC 4588 RTX with a history of sent packets).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST offers and answers generic NACK (a=rtcp-fb:<pt> nack) and an RTX payload type (rtpmap rtx/90000, fmtp apt=<pt>, its SSRC in the FID group) for the camera and the shared screen, as Teams does; a peer without RTX still gets a working line
- [ ] #2 The senders keep a bounded history of sent packets (about 1 s, with a size cap) and answer a NACK by resending those packets on RTX (the original sequence number in the payload), not what is too old; tests cover the history bound, a NACK for kept and for dropped packets, and the RTX packet format
- [ ] #3 Received NACKs and retransmissions are counted (debug log and Call health), and retransmission stays within a share of the send rate so a burst of loss cannot double the bitrate
- [ ] #4 Live, Teams desktop 1:1 on a lossy link (testpc2 Wi-Fi, or netem loss of 1-2 percent): keyframe requests for our camera drop from every ~4.5 s to rare, with NACKs answered by RTX in the log; no regression on a clean wired link (Teams web 720p30)
<!-- AC:END -->
