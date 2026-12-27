---
id: TASK-0858
title: >-
  Calls: Teams sends us more video: abs-send-time, receive-side estimate and
  REMB, both ways
status: In Progress
assignee:
  - '@claude-calls'
created_date: '2026-12-17T03:04:00Z'
updated_date: '2026-12-27T19:07:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live 2026-12-17 (testpc2, Teams desktop 26304.1215): Teams desktop's 1:1 offer carries abs-send-time (extmap:1), Skype's own fast_bandwidth_feedback#version_3 (extmap:3), rtcp-fb transport-cc, rtcp-fb goog-remb on video, and x-bwealgorithm rmestimator bwc packetpair webrtc. It has no IETF transport-wide-cc extmap, so transport-wide feedback never runs with Teams desktop. OST answers none of these, so Teams gets no bandwidth feedback and sends its camera at 320x180 to 424x240, about 7.5 fps. Approach: answer abs-send-time and goog-remb; run a receive-side delay-based estimator on abs-send-time (libwebrtc RemoteBitrateEstimatorAbsSendTime: inter-arrival delay gradient, trendline, AIMD) and send REMB; parse Teams' REMB and feed it to our send estimator, alongside TASK-0845's probing. Only if Teams desktop ignores REMB, implement the Skype extension.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Our answers and offers carry abs-send-time and goog-remb as Teams offers them, and we stamp abs-send-time on what we send
- [x] #2 A receive-side estimator on abs-send-time (inter-arrival delay gradient, trendline, AIMD) sends REMB for the camera stream; tests with synthetic arrivals cover ramp-up, overuse and loss
- [x] #3 Teams' REMB to us is parsed and bounds our send estimate; tests
- [x] #4 Live, a 90 s 1:1 call with Teams desktop sending its camera to OST, before and after: received size and fps over time, and the REMB values sent; Teams goes above 640x360
- [x] #5 Not applicable: Teams desktop follows our REMB (#4), so its fast_bandwidth_feedback#version_3 extension isn't needed. (Was: if Teams desktop ignores REMB, that extension's format is documented from captured RTP and supported with transport-cc feedback)
- [ ] #6 Once #860 is on main: ADDED_SHARE_MID, REOFFER_TOKENS and the added_share_line field in webrtc_audio.rs are built only with video, so `cargo clippy -p teams-cli --all-targets --features audio -- -D warnings` passes (voice isolation's part went with the VA-API frame_num fix)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Contrast measured live 2026-12-17 (testpc2 on Wi-Fi, Teams desktop 26304.1215): in the #613 channel meeting, through the media processor (which runs transport-wide feedback with us), Teams desktop's camera reached OST at 1280x720, 29.6–30.4 fps, 0 lost, over 3 min. In a 1:1 call (peer to peer, Teams offers no IETF transport-wide extmap and we answer no feedback) it came at 320x180, later 424x240, ~7.5 fps, identical on main, +#640 and +#641+#640. Teams' 1:1 video packets carried no header extensions at all (tcpdump, 217 packets in 30 s), since our answer accepts none.

Paused 2026-12-17 in favour of th3noname's implementation (posted on #640, 09:25 UTC). It covers abs-send-time and goog-remb in 1:1 offers and answers, a receive-side delay-gradient estimator sending REMB, Teams' REMB and loss bounding the send estimate, the peer's H.264 fmtp limits as a ceiling, and NACK over RTX with coalesced keyframe requests. Our part is to review it and live-test it on the Teams desktop rig (before and after against main: received size and fps both ways, REMB values, keyframe requests, NACK/RTX counts, and optionally a 1 Mbit/s capped leg). This task closes with that PR if it meets the acceptance criteria.

th3noname's implementation is PR #860, with thanks: abs-send-time and goog-remb in 1:1 offers and answers, the receive-side estimator sending REMB, and Teams' REMB and receiver reports bounding the send estimate (AC #1 to #3). The live numbers are on the PR: Teams desktop's camera reached OST at 640x360 and 30 fps with 0 lost, against 320x180 and 424x240 at about 7.5 fps on main, and went to 1280x720 within 10 s of OST's REMB rising. Once #818 is on main we merge main and #818 into their branch (a merge commit, their commits as they are), with one commit on top: a 1:1 sender follows a REMB that has held below its own rate for 3 s (EstimateCap), as with Teams desktop REMB is all the call learns of its uplink. Then a live 1:1 check against Teams desktop, under a 500 kbit/s uplink cap too.

- 2026-12-25: abs-send-time and REMB both ways are PR #860 (open); the old branch task-0858-remb is superseded by it and goes.

State check 2026-12-26 (main 169e81628): on main through #860 (721f4816e).
- #1: src/calling/webrtc_audio.rs one_to_one_calls_offer_and_answer_abs_send_time_and_remb, only_a_one_to_one_call_offers_abs_send_time_and_remb; send_bwe_more_tests.rs abs_send_time_is_stamped_without_transport_wide.
- #3: src/calling/remb.rs parses_a_remb_after_other_packets_in_a_compound; send_bwe_more_tests.rs the_peers_remb_is_the_estimate, remb_bounds_the_transport_wide_estimate; webrtc_audio_tests.rs only_the_peers_rtcp_feeds_the_send_estimate.
- #4: live on 2026-12-22, Teams desktop 26334.1708 to OST, two minutes a leg. Main (10:46 UTC): 320x180, then 424x240 after a minute, 6.9 to 7.6 fps, 22 units lost. #860 (10:57 UTC): 640x360 at 30.2 fps from the start, 0 lost, REMB sent 431, then 641 kbit/s. In the 17:25 UTC repeat Teams went to 1280x720 within 10 s of OST's REMB rising from 759 to 1577 kbit/s.
Open:
- #2: overuse and loss are tested (src/calling/recv_bwe.rs), but no test shows the estimate rising when more arrives. Needs a small unit test, no slot.
- #5: Teams follows REMB (#4), so its condition doesn't hold. The coordinator decides whether it goes.
- #6: not built: ADDED_SHARE_MID, REOFFER_TOKENS and added_share_line have no video gate. Needs the gates and a clippy run with --features audio on a build box.

State check 2026-12-26 (main f7136c081): #5 is struck as not applicable: it was for the case that Teams desktop ignores REMB, and Teams follows it (live on 2026-12-22 at 17:25 UTC it went to 1280x720 within 10 s of OST's REMB rising from 759 to 1577 kbit/s). Open: #2 (a unit test of the estimate rising) and #6 (the video gates).

2026-12-27, #2 (tests 85186d7c3, on main with #1159; CI run 52131463812 green at #1159's head ab984e8c4, merged 2026-12-27 19:02 UTC; each test was red with its part of the code broken, as #1159's text says), src/calling/recv_bwe.rs: ramp-up in the_estimate_ramps_up_when_more_arrives, after a cut in after_a_cut_the_estimate_rises_again_but_slower; overuse in a_growing_queue_cuts_the_rate_to_85_percent_of_what_arrives; loss in lost_packets_leave_the_rate_under_what_arrives. That the REMB goes out was seen live (#4). Open: #6.
<!-- SECTION:NOTES:END -->
