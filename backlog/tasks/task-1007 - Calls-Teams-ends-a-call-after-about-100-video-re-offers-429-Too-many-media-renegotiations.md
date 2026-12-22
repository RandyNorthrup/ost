---
id: TASK-1007
title: >-
  Calls: Teams ends a call after about 100 video re-offers (429 Too many media
  renegotiations)
status: To Do
assignee: []
created_date: '2026-12-22T18:08:00Z'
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
- [ ] #1 For each re-offer in C1, C2, K1 and K2: the time since OST's previous answer, what OST answered (max-fs, max-br, a=x- lines, source lines, o= version), and whether the next offer follows an answer by a fixed delay
- [ ] #2 The differences between K1 (2 re-offers), K2 (51) and C (99), and between the morning and afternoon C legs, are written down: call order and direction, window state, what OST asked to receive and at which size, and OST's REMB around the 540p/720p step
- [ ] #3 A live check reproduces the loop on purpose on main (Teams' window size across the edge; OST's REMB held steady versus moving), and shows whether 0.6.2 behaves as main does
- [ ] #4 Either OST's part is fixed and a live call survives 10 minutes in the same set-up, or the cause is shown to be on Teams' side and written down with what a user can do
<!-- AC:END -->
