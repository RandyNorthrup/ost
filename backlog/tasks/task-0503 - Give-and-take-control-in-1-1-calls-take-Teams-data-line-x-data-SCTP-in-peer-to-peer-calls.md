---
id: TASK-0503
title: >-
  Give and take control in 1:1 calls: take Teams' data line (x-data, SCTP) in
  peer-to-peer calls
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T12:59:00Z'
updated_date: '2026-12-04T06:14:00Z'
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
- [x] #1 OST accepts the x-data line Teams offers in a 1:1 call and runs its data channel (both when OST calls and when it answers)
- [x] #2 Teams desktop's Give control lists OST, and Request control shows on OST's shared screen in a 1:1 call
- [x] #3 The W and O remote-control rows pass in a 1:1 call against Teams desktop on Windows 11
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture Teams desktop's 1:1 re-offers with the data line (bundled or not) and what flows on it.
2. Answer the x-data line (bundled: in the call's DTLS session; unbundled: own ICE+DTLS transport), open the SCTP data channel, run give/take control on it with our data line SSRC as data source.
3. Watch the peer's share from its re-offers (roster has no data sources in 1:1); name the peer by its data source in the call window.
4. Take control over the 1:1 share view; Sharing control bar (Give control) in 1:1.
5. Certify W17 and O9 live (request, give, input, take back, share/call end mid-control) against Teams desktop on Windows 11; update the report.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03 live capture (OST Test 3 on linuxlt calls OST Test 2 in Teams desktop on testpc2): Teams' first re-offer after the acceptance adds m=x-data 3481 RTP/SAVP 127 126 (mid data_3, a=label:data, a=x-data-protocol: rtp sctp, a=setup:actpass, x-ssrc-range 60926-61025) and lists it in BUNDLE (a=group:BUNDLE 0 2 data_3). Answered with our line in the call's DTLS session, the SCTP association came up (Teams opened it) and main-channel opened on stream 0 (OST is the DTLS client), acknowledged. The 1:1 roster carries no mediaStreams, so data sources come from the SDP (x-ssrc-range).
- Teams desktop to Teams desktop on the LAN runs the data line on its own port pair (pktmon), so an unbundled line gets its own ICE and DTLS transport (src/calling/p2p_data.rs).

- Teams desktop sends give / take control in a 1:1 call from 0xFFFFFFFE (pluginless Mg: it has no data source in the 1:1 roster) and addresses ours from our x-ssrc-range; OST takes 0xFFFFFFFE as the other side.
- The separate transport for an unbundled line was dropped: with OST, Teams bundles the line; an unbundled one is turned down (logged).
- O9 live (b6 build, 2026-12-03 18:00-18:10 UTC): Teams desktop on testpc2 viewing OST's KDE screen share offered Take control; Request -> accept -> portal approve -> Teams' real mouse/keys reached RC PROBE on linuxlt (targets within 4 px, typing, Enter, double-click, drag-select, right-click, wheel, Ctrl+A); OST Take back, Deny, OST stop sharing mid-control, Teams Stop control and Teams leaving mid-control all end control as in meetings. Evidence docs/qa/remote-control/o9-1to1-teams-controls.txt.

- W17 live (b7/b8, 18:30-18:52 UTC): Teams desktop's Give control enabled; OST Request -> Teams' alert -> Give control -> OST controls; with OST sending as 0xFFFFFFFE (Teams as the sharer takes input only from the controller source it knows, 0xFFFFFFFE in a 1:1 call) real input from linuxlt reached RC PROBE on testpc2 (targets within 2 px, typing incl. ;,./, Enter, double-click, right-click, wheel, drag, Home/Shift+End/Ctrl+C/V/Z). Take back, Give control without a request, Stop control, Teams stopping its share mid-control and leaving mid-control all end or hand over control. Evidence docs/qa/remote-control/w17-1to1-ost-controls.txt.
- QML: ControlCapture.qml (the control input capture) now also lies over the 1:1 share view; Take control shows over a 1:1 share; Teams' Sharing control bar (Give control) shows while OST shares in a 1:1 call (as Teams desktop's, measured).

- Incoming (b11, 19:15 UTC): Teams desktop calls OST Test 3; OST answers; Teams' re-offer (ngc-0.5) brings the data line, the channel comes up (OST the DTLS client, Teams opens the association), Teams shares, AvailableAck, OST requests, Teams gives control.

- 2026-12-04, live after #200: a hold ends give / take control both ways (Take back as sharer, Stop control as viewer), no input gets through while held or after resume until control is given again, and the viewer role starts again on the next share (hold-control-live.txt, certification rows S5 and S6).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Give and take control now work in 1:1 calls with Teams desktop, both ways, as Teams' clients run it.

Cause: Teams desktop's re-offers in a 1:1 call add a data line (m=x-data, a=x-data-protocol: rtp sctp) that remote control runs over; OST turned it down, so Teams disabled Give control and offered no Request control.

Changes:
- webrtc_audio: a 1:1 re-offer's data line (bundled) is answered with ours (p2p_data_section / with_data_line) and the SCTP data channel opens in the call's DTLS session (kept for it); later re-offers get the same line; the other side's data source comes from its x-ssrc-range; whom control watches follows the other side's sharing line (watch_peer_share).
- meeting_media / mcp: a peer mode for the control plane (no syn/ack/heartbeat). Teams sends as 0xFFFFFFFE in a 1:1 call and, as the sharer, takes input only from that source: OST sends as it too and takes it as the other side. The role (sharing / watching) waits for a channel that comes later.
- datachannel: a peer's DCEP OPEN is acknowledged; a DTLS server answers on the client's even channel.
- Call window: Take control over a 1:1 share (ControlCapture.qml shared with the meeting view), Teams' Sharing control bar with Give control while sharing in a 1:1 call, the other side named by its data line in requests and Give control.

Live (docs/qa/remote-control-certification.md W17, O9): Teams desktop 26304 on Windows 11 (testpc2) and OST on linuxlt. W17: Teams shares, OST requests, Teams gives, real input lands within 2 px, typing, mouse, wheel, drag, shortcuts; Take back, Give control without a request, Stop control, the share and the call ending mid-control. O9: OST shares, Teams requests, OST accepts, Teams' input reaches the probe; Take back, Deny, OST stopping its share, Teams' Stop control and leaving mid-control. Both when OST calls and when it answers.

Tests: webrtc_audio, datachannel, mcp, meeting_media and presenting unit tests (see the report's automated coverage).
<!-- SECTION:FINAL_SUMMARY:END -->
