---
id: TASK-1007
title: >-
  Calls: Teams ends a call after about 100 video re-offers (429 Too many media
  renegotiations)
status: In Progress
assignee: []
created_date: '2026-12-22T18:08:00Z'
updated_date: '2026-12-23T08:23:00Z'
labels:
  - calls
  - video
  - teams-interop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams ended two 1:1 video calls from its side with callEnd code 429, "Too many media renegotiations have occurred on this call leg." It happened in slot cbrepearly on 2026-12-22, with OST calling Teams desktop 26334.1708 on testpc2. Both calls went through a media processor (52.115.x):
- C1, main 38f7350fc: ended after 2 min 20 s.
- C2, #860 build: ended after 4 min 16 s.

For a user, this is a dropped call.

In each call the processor sent OST 99 re-offers, at up to about 2 a second. Each one changes only the video fmtp: max-fs flips between 2040 (540p) and 3600 (720p), together with max-mbps. OST answered every re-offer (HTTP 202).

In the same slot:
- K2, #861 build, 1.5 % loss: 51 re-offers, and the call survived.
- K1, #818 build: 2 re-offers.

This morning's slot (cb860, same Teams build, same boxes) had 2 re-offers in each C leg, and max-fs 3600 never appeared.

OST's own sending stayed at 640x360@15 (target 600 kbit/s) in every leg. Whether OST takes part in the loop is not known yet. Candidates:
- OST's answers to the re-offers.
- OST's REMB crossing the level where Teams switches between 540p and 720p. In C2, Teams sent OST 1280x720 once OST's REMB reached 2202 kbit/s.
- The size of Teams desktop's window or tile on testpc2.

Real Teams clients may change video subscriptions in-band instead of by SDP; see TASK-0949 (p2p-video-sub).

Logs: ~/.cache/ost-agents/callbar/s860/outrep (cb860-C1/C2/K1/K2.log) and s860/out (this morning's C1/C2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 For each re-offer in C1, C2, K1 and K2: the time since OST's previous answer, what OST answered (max-fs, max-br, a=x- lines, source lines, o= version), and whether the next offer follows an answer by a fixed delay
- [x] #2 The differences between K1 (2 re-offers), K2 (51) and C (99), and between the morning and afternoon C legs, are written down: call order and direction, window state, what OST asked to receive and at which size, and OST's REMB around the 540p/720p step
- [ ] #3 A live check reproduces the loop on purpose on main (Teams' window size across the edge; OST's REMB held steady versus moving), and shows whether 0.6.2 behaves as main does
- [ ] #4 Either OST's part is fixed and a live call survives 10 minutes in the same set-up, or the cause is shown to be on Teams' side and written down with what a user can do
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-22, from the logs of cbrepearly and this morning's cb860:
- OST's re-answers are byte-identical apart from the o= version (one higher each time), and have been in every leg.
- Half of Teams' re-offers change nothing: in C2, 48 of 98 are identical, 25 go 2040 to 3600 and 24 go back.
- The next re-offer comes 0.3–0.5 s after OST's 202 (83 of 98 in C2, 93 of 98 in C1).
- Teams' first max-fs=3600 offer comes 50–54 s into the call. This morning's legs and K1 never got one.
- OST's answers answer the x-data line inactive, so there is no 1:1 data channel. Teams falls back to SDP re-offers for its P2P video subscription (f3f928fba, TASK-0949).

2026-12-23, slot cbr2, 00:45–01:17 UTC, OST calling Teams desktop 26334.1708 on testpc2:
- Teams' window was 1184x610 (normal) on a 1600x900 screen at DPR 1, with the call window at 1600x852. No viewport override was used, because the storm came on its own.

| Build | Re-offers | Identical re-offers | Call end |
|---|---|---|---|
| main a830cc18a (with #652) | 19 in 3 min 10 s | 4 | ours |
| the same + test switches | 23 in 6 min 20 s | 4 | ours |
| v0.6.2 tag with the test harness | 81 in 3 min 30 s, 66 of them 0.3 s after OST's 202 | 38 | ours |
| #860 79a638476 | 99 | — | 429 after 2 min 13 s |
| main 38f7350fc | 99 | — | 429 after 1 min 56 s |

- Teams' 2040↔3600 flips happen with every build (14 with main, 41 with 0.6.2).
- 0.6.2 and the old main send a fixed 640x360 at 15 fps. Main with #652 follows the re-offer's max-fs and sends 960x540 at 30 fps.
- Reading: Teams repeats its subscription while it receives less than it asked for.
- The answer-echo and delay switches ran on main, which doesn't storm, so they were inconclusive (echo: 1 re-offer in 60 s against 2–4 for normal; delay 2 s: 0).
- Next: the same switches on a 0.6.2 base, plus sending 960x540@30 when asked.

AC #1 (per-re-offer timing and answers) and AC #2 (the differences between legs) are done above.

- 2026-12-23 (slots cbr3, cbr4, cbr5 on linuxlt → Teams desktop 26334.1708.5530.6563 on testpc2): the storm comes from the frame rate as sent, not the size or the bitrate. At 15 fps sent, 640x360 and 960x540 (even at 1350 kbit/s) reached the 99 in about 2 minutes. At 25 and 30 fps sent, calls settled at 4.6–6.5 re-offers a minute and stayed up.
- Long calls on the fix: 21 min (30 fps camera) and 29 min (15 fps camera filled to 30) had 33 and 35 re-offers. After about two minutes they come in pairs (max-fs 2040, then 3600), and the gap before each pair doubles: 30, 62, 127, 256, 516 s. That is Teams backing off on its own; what we sent did not change at the flips.
- OST camera off: 0 re-offers in each of three 60-s pauses. The storm came back after the camera went on again.
- While an answer is held, Teams holds back its own changes too: its camera going on reached OST 23.8 s late with a 30-s hold (cbr3). So no answer waits more than 30 s, and our own changes send a held answer first.
- Fix: PR #897 into release/0.6.3, stacked on #896. It sends a 1:1 camera at 30 fps (gaps filled with the last picture for up to 1 s), and paces limits-only re-offers by count (at once up to 10, 2 s up to 30, 5 s up to 60, then 30 s). After the merge back, main has it too.
- 0.6.2 users who cannot update: leave the camera off in long calls (0.6.2 release page, after 0.6.3 is out).
<!-- SECTION:NOTES:END -->
