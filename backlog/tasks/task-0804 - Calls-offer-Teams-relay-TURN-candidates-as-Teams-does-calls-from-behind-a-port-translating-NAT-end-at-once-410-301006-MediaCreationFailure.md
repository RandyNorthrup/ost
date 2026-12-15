---
id: TASK-0804
title: >-
  Calls: offer Teams relay (TURN) candidates as Teams does; calls from behind a
  port-translating NAT end at once (410/301006 MediaCreationFailure)
status: Done
assignee: []
created_date: '2026-12-14T04:22:00Z'
updated_date: '2026-12-15T07:57:00Z'
labels:
  - calls
  - networking
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's real calls never offer a relay candidate. LocalAudio::prepare (src/calling/webrtc_audio.rs) builds the offer's candidates from one host address (sdp::get_local_ip) and one srflx from Google's public STUN (ice::DEFAULT_STUN_SERVER, stun.l.google.com:19302). src/calling/turn.rs has a TURN client for Teams' relays (acquire_relay_credentials from FlightProxy, gather_relay_candidate, TurnClient), but nothing outside its tests calls it. Teams uses Microsoft's relays (STUN and TURN; UDP plus TCP/TLS 443) so calls work behind NAT, double NAT and corporate UDP blocks.

Live evidence (meetx, 2026-12-14, integration harness build d39699139):
- winpc's WSL in NAT networking mode is now the NAT test box (keep it on NAT). Its host address is 172.19.x.x. One UDP socket's mapping is endpoint-independent but port-translating: local 37312 shows as 47.6.x.x:54816 to Google, Google #2 and Cloudflare STUN alike.
- There, OST as ost-test5 starting a Meet now: conversation join 200, call POST 200. The service then ends the call 0.33 s (pre-join preheat) and 0.6 s (join) after it is placed, with callEnd {code 410, subCode 301006, diagReason MediaCreationFailure, phrase "Media creation error", reason clientError}. 04:00:53 and 04:20:56 / 04:21:08 UTC.
- testpc2's WSL in mirrored mode: host 10.10.x.x, port-preserving (local 47758 shows as 47.6.x.x:47758), same audio setup (wsl_silent_mic). The same build and account connect.
- Ending that fast is too quick for ICE checks to time out. The service seems to reject the offer when the srflx port differs from the host port, or when it can't create media without a relay. OST doesn't log its offer at any level, so the first step is logging it (redacted).
- Teams web as ost-test5 calls fine from the same networks (test-infra agent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST's offers and answers carry Teams relay candidates from Microsoft's relays (credentials from FlightProxy as Teams gets them), over UDP and TCP/TLS 443 as Teams uses them, and no longer use Google's STUN
- [x] #2 When a relay pair wins, media flows through the TURN client
- [x] #3 The offer SDP and every gathered candidate (host, srflx, relay) are logged at debug, with secrets redacted
- [x] #4 Live: a call from winpc's NAT WSL connects (no 410/301006), and a normal call on testpc2's mirrored WSL is unchanged; checked with ost-test5 or another test account
- [x] #5 Tests: a loopback TURN server covers relay allocation and relayed media
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
PR #581 (branch calls-teams-relays) does this work and supersedes #395, which is credited as co-author.
- Cause: no call ever offered a relay candidate, and the srflx candidate came from Google STUN. OST's FlightProxy relay-token call (POST api.flightproxy…/api/v2/ep/relay/token) is not what Teams does.
- What Teams does (26304, calling-pluginless): the RelayManager t$ uses the TRAP fetcher a$. It sends GET https://teams.microsoft.com/trap/tokens with api-version: 2, traceparent, X-MS-Migration: True and the IC3 token as Bearer (X-Skypetoken for personal accounts), and retries once on a 401. The answer is {expires, tokens:[{realm,username,password}]}, refreshed after max(expires − 9720 min, 4 %). The relays are default.relay.teams.microsoft.com on UDP 3478, TCP 443 and TLS 443, realm rtcmedia, with the turn/turn/turns URLs in that order. Gathering completes at the first relay candidate or after 20 s; the STUN wait is 5 s.
- Live probes: the default relay answers an unauthenticated Binding, and answers a UDP Allocate with 300 Try Alternate (the alternate relay then answers 401). TCP and TLS 443 answer 401 directly.
- Built:
  - relays.rs: configuration, TRAP fetch and cache, gathering.
  - turn.rs rewritten: UDP/TCP/TLS, 300/438 handling, per-address permissions, channels, refresh and release.
  - media_socket.rs: MediaSocket and Route; every session loop goes through it.
  - No Google STUN anywhere.
- AC #3: call SDP is logged at debug (redacted), and each gathered candidate is logged at debug. A placed call's offer is logged when it is sent.
- AC #1 note: Teams takes its credentials from TRAP (teams.microsoft.com/trap/tokens), not FlightProxy, and OST now does the same.
- rport: the srflx candidate always named the host port; it is now set explicitly from the host candidate and tested.
- Tests: a loopback TURN server (UDP and TCP), the TRAP request, gathering order and fallbacks, and a session whose media runs through the relay.
- Still to do: AC #4 live checks on winpc NAT WSL and on a normal call.

ACs checked where tests prove them: #2 by webrtc_audio session_tests::a_call_runs_through_our_relay_when_only_it_reaches_the_peer, #5 by the turn/relays/media_socket loopback-relay tests. #1 (Microsoft's relays, live) and #4 are left for the live run. #3 is built (debug logs: call SDP and each gathered candidate) but no test asserts the log lines.

Live check on winpc's NAT WSL passed. The calls agent ran it at 2026-12-15 05:06–05:10 UTC with ost-test5, on main + #581 at 5cb825b3; the log is at winpc WSL /home/ost/live581run/nat581-ost.log.
- Gathering:
  - "TRAP token for the media relays" (expires=604800, 202 ms)
  - "TURN: the relay redirects" 52.115.242.116:3478 → 52.115.153.80:3478, then "TURN allocated" (lifetime 120, Udp)
  - "relayCandidate" priority=184548351, 162 ms
- Candidates: host 172.19.x:39993, srflx 47.6.x:54475 (raddr and rport name the host), relay 52.115.153.80:54963. No Google STUN.
- Echo test call: connected, with no 410/301006.
  - Relay permissions granted 1 of 1, and the relayed path answered ICE checks. ICE chose the direct path to the media server.
  - DTLS-SRTP was established. Audio went both ways: 1253 packets sent, 734 received, 0 undecryptable.
  - "TURN allocation released" at hang-up.
- Meet now join (the case that ended after 0.33 s): the preheat and the join both connected, and the allocation was released at leave.
- AC #1 is checked: the live run shows the relay candidate from Microsoft's relays and no Google STUN. TCP and TLS 443 are built and tested against the loopback relay.
- AC #3 is checked: the debug logs carried the candidates and the SDP.
- AC #4 stays open until the normal-network call (testpc1 mirrored, booked for 07:40 UTC). No live call has yet needed the relay as its selected path; the relayed media path is covered by session_tests::a_call_runs_through_our_relay_when_only_it_reaches_the_peer.

Normal-network check passed on 2026-12-15 at 07:47 UTC, on testpc1's mirrored WSL (the same build as the NAT run: main + #581 at 5cb825b3), with an Echo test call as test1.
- relayCandidate: priority=184548351, time=238 ms, transport=Udp, srflx=true.
- Candidates: host 10.10.11.36:45349; srflx 47.6.x:45349 (port preserved), with raddr/rport; relay 52.115.170.15:56158.
- ICE connected directly to the media server (52.113.208.143:3478), DTLS-SRTP was established 110 ms later, and the call reached connected.
- A second Echo call at 07:51, placed before the push channel connected, connected the same way.
- AC #4 is met by this check together with the 05:06–05:10 NAT WSL run. AC #4 names testpc2's mirrored WSL; testpc1's mirrored WSL is the same setup.
#581 merged to main on 2026-12-15 (56087ddcc…3d484a013). #395 is closed as superseded. Its author is credited with a Co-authored-by trailer on this commit, because the empty credit commit in #581 was dropped when #581 was rebase-merged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Calls gather ICE candidates the way Teams does. Merged in #581, which supersedes #395 (credited).
- relays.rs fetches Teams' TRAP token: GET teams.microsoft.com/trap/tokens with IC3 Bearer or X-Skypetoken, kept on Teams' refresh schedule. The relays are default.relay.teams.microsoft.com on UDP 3478, TCP 443 and TLS 443. The server-reflexive candidate comes from the relay acting as STUN server. Allocations run on all three transports and UDP is preferred. Gathering completes at the first relay candidate, within 20 s, and failures degrade to host and server-reflexive candidates.
- turn.rs is rewritten:
  - one reader per connection, over UDP, TCP or TLS;
  - follows 300 Try Alternate and handles 438;
  - permissions per address (capped), channels;
  - refreshes counted from the grant and retried within the allocation's lifetime;
  - release at the end of the call.
- media_socket.rs adds MediaSocket and Route, which every loop of the WebRTC session uses. ICE checks go out from the relay candidate, and the path is chosen by pair priority.
- Google STUN is gone everywhere. Call SDP and the gathered candidates are logged at debug level, redacted.
- Tests: a loopback TURN server (UDP and TCP), the TRAP request and its answers, gathering order and fallbacks, the media socket, and a call whose media runs through the relay.
- Live: winpc's NAT WSL (Echo call and a Meet now join, with no 410/301006) and testpc1's mirrored network both connected.
<!-- SECTION:FINAL_SUMMARY:END -->
