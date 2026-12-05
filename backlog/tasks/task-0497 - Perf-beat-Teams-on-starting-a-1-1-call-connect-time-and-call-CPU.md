---
id: TASK-0497
title: 'Perf: beat Teams on starting a 1:1 call (connect time) and call CPU'
status: Done
assignee:
  - '@perf-calls'
created_date: '2026-12-03T12:07:00Z'
updated_date: '2026-12-05T00:02:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Benchmark TASK-0476 (docs/perf/benchmarks.md, 2026-12-03, release harness build of main ccfd737f on linuxlt; Teams desktop 26334 on testpc1, Teams web in Chrome on linuxlt; medians). OST: call_connect 15.0 s to the echo bot (loaded), call_cpu_pct 31.5%. Teams desktop: 6.1 s, 26.4%; Teams web clean 9.3 s.

Evidence (teams_cli::calling=info, 12:03 UTC run): POST epconv 31.79 -> 201 at 32.52; the echo-bot invite POST is sent at 32.52; the callAcceptance event arrives through the push channel at 32.92; the invite's HTTP response (202 Accepted) comes only at 41.06, and only then does OST log 'call placed; waiting for the answer' and 'callee answered' 5 ms later. OST waits 8.1 s on the invite's HTTP response although the call was accepted 0.4 s after the invite: act on callAcceptance as it arrives. #178 TASK-0473 (call lifecycle) touches this path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 call_connect median below Teams desktop's on the same day's scoreboard
- [x] #2 Call setup goes on when callAcceptance arrives, without waiting for the invite's HTTP response
- [x] #3 call_cpu_pct median at or below Teams desktop's
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Timeline a before run (teams_cli::calling=info) to find every serial wait between the call button and connected.
2. Echo invite: send it without awaiting; race its failure against callAcceptance; log a late answer.
3. Take the other serial steps off the path: acceptance ack alongside media start, mic and speaker opened together, ICE stops waiting once the best path answered, participants after connected, echo-chat lookup alongside the preparation.
4. Shared token-safe client for the calling code's plain reqwest clients (#223 review).
5. Same-day A/B on linuxlt (before and after alternating) against Teams desktop 26334 on testpc1; camera-less on both sides.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-04 before timeline (main 333457b6, release harness, linuxlt): button +0.17 s echo-chat GET, +0.41 epconv POST, +1.22 201 and invite POST, +1.78 callAcceptance through the push channel, +10.04 invite 202 (8.3 s idle), +10.05-10.40 acknowledgement POST, +10.40-10.51 mic then speaker opened, +10.61 ICE path answered, +11.21 ICE connected (flat 600 ms wait for a better path), +11.50 DTLS, +11.72 participants POST, +11.76 connected.
- Call CPU: OST's test call turns the camera on when there is one (as Teams' does); linuxlt has one, testpc1 has none. With the camera on OST measured 20.3%, camera-less 5.7% (one run each, load 5.8-6.8). Teams desktop today, camera-less: 13.5% median. Measured camera-less on both sides from now on (OST_CAMERA_DEVICE=/dev/video99).
- Teams desktop 26334 today (testpc1, 17-20% CPU before each run): call_connect 3.02-4.86 s, median 3.20 s (n=6); call_cpu_pct median 13.5% (n=5).

- After (same day, linuxlt, 5 alternating cold launches each, camera-less): call_connect 11.98 s -> 2.22 s (p90 2.89 s) against Teams desktop 3.20 s; call_cpu_pct 8.4% -> 6.5% against 13.5%. Raw runs in docs/perf/results/2026-12-04-calls/.
- AC3 is met camera-less on both sides (testpc1 has no camera). With linuxlt's camera on, OST's call CPU was 20.3% (one run); there is no Teams number with a camera to compare.
- Calling tests (calling::, 865 passed) and clippy passed on GitHub's runners.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The echo-bot test call connects in 2.22 s (11.98 s on the same day's main), against Teams desktop 26334's 3.20 s; call CPU 6.5% against 13.5% (both without a camera).

Cause: the call waited 8.3 s for the echo bot invite's HTTP 202, although the bot's callAcceptance came through the push channel 0.4 s after the invite. Smaller serial waits followed: the acceptance acknowledgement POST before the media, the microphone and speaker opened one after the other, a fixed 600 ms ICE wait for a better path, and the participants POST (under the call lock) before the call showed connected.

Changes:
- signaling: invite_echo_bot_request builds the invite and returns a 'static future (invite_echo_bot awaits it). The controller link must pass is_service_link before the token goes out.
- outgoing start_tagged: the invite runs as its own task. failure_of races its failure against the acceptance: a failure before the answer fails the call with its error and leaves the conversation. finish_late logs an answer that comes after the acceptance. The acknowledgement runs alongside the media start. The echo chat is looked up while the call prepares (Target::Echo carries that task).
- webrtc_audio: the microphone and speaker open together on a blocking thread; ICE stops waiting once the best-ranked path answered.
- OutgoingCall::participants_request (prepare, then send without the call); the desktop's seed_roster asks for participants without waiting, and applies them while it's still the same call.
- The calling code's plain reqwest clients (outgoing.rs x3, incoming.rs content-sharing join and CallAuth, live_roster, teams-cli's call test) use token_hosts::http_client (#223's input-validation review); the security docs no longer list them.
- Harness: a meeting step schedules the benchmark meeting; a test call's report is closed before the next step.

Tests: the echo invite prepared then sent, and refused for a non-service link (signaling_net_tests); the failure_of/finish_late race (outgoing tests); participants_request; the preheated join's metadata after the join; the echo chat lookup. calling:: tests (865) and clippy passed on GitHub's runners.

Measured: docs/perf/benchmarks.md, rerun of 2026-12-04; raw runs in docs/perf/results/2026-12-04-calls/.
<!-- SECTION:FINAL_SUMMARY:END -->
