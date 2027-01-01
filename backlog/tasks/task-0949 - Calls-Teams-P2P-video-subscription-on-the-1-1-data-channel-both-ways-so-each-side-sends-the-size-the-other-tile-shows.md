---
id: TASK-0949
title: >-
  Calls: Teams P2P video subscription on the 1:1 data channel, both ways, so
  each side sends the size the other tile shows
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-22T00:32:00Z'
updated_date: '2026-12-27T22:11:00Z'
labels:
  - calls
  - video
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 (web calling bundle, calling-pluginless) asks a 1:1 peer for the size its video tile shows with its P2P video subscription, protocol "video-subscription-v1": JSON on the 1:1 data channel ("main-channel", data id 32, reserved by Teams). On connect each side sends {"type":"p2p-capability","supportedProtocols":["video-subscription-v1"]}, the other answers p2p-capability-ack; the receiver then sends {"type":"p2p-video-sub","sequenceNumber":n,"fmtParams":{"max-fs","max-mbps","max-fps"}} from its tile (the rendered size rounded to its receive table 180/240/360/540/720/1080, capped by webrtcRecvVideoMaxFS), again on every tile change; the sender applies it as caps (applyCapabilities: maxFs, maxFps, maxMbps). Without an answer within 5 s it falls back to an SDP re-offer carrying the subscription in the H.264 fmtp.

OST answers none of it: the 72-byte p2p-capability shows as "data channel message not read data_id=32 len=72" (live, 2026-12-21, OST calling Teams web), so Teams web re-offered after its timeout (max-fs=2040 for a 960x540 tile). #652 honours that fallback re-offer and caps a 1:1 camera's bitrate per size as Teams' send table; this task does it on the data channel, within the first second and on every tile change, and asks the peer for OST's own tile size, or Teams desktop keeps sending OST more than it shows.

Built so far: OST's 1:1 data channel (meeting_media, the peer session); the camera's SendControl and get_at, which take a request below the negotiated level; #652's subscribed_limits for the fallback re-offer.

Live evidence (cb652, 2026-12-22): both sides exchanged the capability and the ack within 2 ms of the data channel opening. Teams web sent its first p2p-video-sub about 31 s later, and its fallback SDP re-offer in the #652 leg also came about 30 s after connect. So the wait before the first subscription is Teams web's own. OST sends what the first offer allows (960x540 from the bitrate scaler) until then. Starting smaller is a separate task. The real message is pinned in the unit test: {"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-mbps":33750,"max-fps":3000,"profile-level-id":"64001f"}}
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both capability messages: OST answers a peer's p2p-capability with p2p-capability-ack and sends its own p2p-capability when the 1:1 data channel opens, so Teams doesn't fall back to a re-offer
- [x] #2 A peer's p2p-video-sub caps OST's camera (max-fs, max-mbps, max-fps) within the first second and on every change, never above the negotiated level or OST's own ceiling; 30 fps where max-fps allows
- [x] #3 Input checked: a capped message length, missing, zero or absurd values rejected, stale or repeated sequence numbers ignored, unknown types ignored; tests for each, red drill
- [ ] #4 Live, Teams desktop calls OST: OST's size follows Teams' window by its re-offers; size, fps and bitrate each way against Teams desktop to Teams desktop, on one link, window and test pattern
- [ ] #5 Live, OST calls Teams desktop: whether it sends a subscription, and the same figures as #4
- [ ] #6 Live, OST with Teams web: the subscription itself, with no re-offer fallback in OST's log, and the same figures as #4
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The code on task-0949-p2p-video-sub: capability and ack (#1), the subscription's caps (#2), the input checks with tests and a drill (#3).
2. Its PR, after the answered-call mute stack and the busy-picture keyframes fix.
3. The live checks in booked slots: Teams desktop calling OST (#4), OST calling Teams desktop (#5), Teams web (#6).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (on main 147b9ce3d, 2026-12-26):
- #1: a_one_to_one_peers_video_subscription_reaches_the_camera (meeting_media_flow_tests.rs: ours goes as the channel opens, the peer's capability is answered) and the_capability_messages_name_the_protocol (p2p_video_sub_tests.rs). Drills red: no ack, no capability on open.
- #2: the same flow test (each newer, checked subscription reaches the camera; a meeting's session takes none), a_subscription_names_the_tiles_size_and_rate and max_fps_is_in_hundredths_as_teams_sends_it (Teams web's own message, word for word), a_peers_subscription_never_lifts_the_negotiated_level. Every change is applied within 250 ms and the last of a burst always goes: requests_are_paced_and_the_last_one_goes and a_peers_burst_of_subscriptions_is_paced_and_its_last_holds. A subscription goes with its channel and with a move to a media processor: a_peers_subscription_goes_with_its_channel, a_channel_up_again_takes_the_peers_numbering_from_the_start, a_peers_subscription_is_released_and_ends_with_a_move. Drills red: max-fps read as frames a second, pacing off, the last of a burst dropped, kept after the channel closes, numbering kept over a reopen, a release that drops a processor's request, a subscription taken after the move.
- #3: a_bad_subscription_is_refused (long, not JSON, unknown type, missing, zero, negative, fractional or absurd values, no sequence number) and stale_subscriptions_are_ignored; a peer's messages are logged at info at most once a second (a_chatty_peer_is_logged_at_info_now_and_then). Fuzz target p2p_video_sub with seeds from the tests; fuzz-replay.yml's path lists name src/calling/p2p_video_sub.rs. Drills red: length cap off, range unchecked, a repeat taken.
- Runs: Clippy clean and the full tests green (6081 run) on the head before the burst test was sent all at once; the calling tests green on this head; each drill red as predicted.
- Live, 2026-12-27 (live0949): Teams desktop 26334.1708.5530.6563 on Windows called OST three times, twice on a build with the subscription and once on a build from before it. Each call went through Teams' call window at 1280x760, 480x300 and 1280x760 again. For the subscription the run is INVALID, by the rules written before it: it says nothing for or against it.
  - No subscription was seen. The 1:1 data channel opened and was acknowledged in all three calls, and OST's capability went out on it in the two calls that have it. OST's log shows no message from Teams on that channel, neither its capability nor an ack nor a subscription.
  - Teams desktop set the size by SDP re-offers: after each call's first encoder start, all 26 size changes came 29 to 96 ms after one of them (10, 7 and 9 changes; 13, 9 and 11 re-offers).
  - Both builds did the same. OST's median sent size in the big, small and big window, as Call health has it: 960x540, 320x180, 960x540 and 960x540, 320x180, 1280x720 with the subscription; 960x540, 320x180, 960x540 without it. Teams' picture of OST stayed live throughout.
- Why #4 was split into #4, #5 and #6 (2026-12-27; nothing ticked): it asked for "no re-offer fallback in OST's log" with both Teams apps. Teams desktop itself works by re-offers when it calls OST, as measured above, so that part belongs to Teams web only, which did send the subscription (2026-12-22, in the description). #4: the size is seen; fps, bitrate and the comparison with Teams desktop to Teams desktop are open. #5: OST calling Teams desktop has not been measured. #6: still to run.
- The receiving half, OST asking for its own tile's size on the channel, is a task of its own.
<!-- SECTION:NOTES:END -->
