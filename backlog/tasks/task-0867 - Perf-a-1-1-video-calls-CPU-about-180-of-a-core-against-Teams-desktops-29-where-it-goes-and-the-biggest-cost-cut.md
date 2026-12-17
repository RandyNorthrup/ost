---
id: TASK-0867
title: >-
  Perf: a 1:1 video call's CPU, about 180 % of a core against Teams desktop's 29
  %: where it goes, and the biggest cost cut
status: To Do
assignee: []
created_date: '2026-12-17T11:03:00Z'
labels:
  - perf
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a 1:1 video call with effects off, OST uses about 180 % of a core against Teams desktop's 29 % for the same noisy 720p30 clip (the calls agent's E3 leg on testpc1's WSL, release harness build 968fd61af, sending to Teams web). Encoding is about 20 % and the frame path about 10 %, so about 150 % is unaccounted for. Candidates: WSLg compositing and drawing the call window, decoding Teams' 720p on the receive side, the test-only pwcam virtual camera feeder (harness overhead, not OST's own), audio, polling loops.

Built so far: TASK-0497 measured and cut an audio call's CPU (call_cpu_pct at or below Teams desktop's); nothing yet on a video call's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A per-thread CPU breakdown of OST in a 1:1 video call on the E3 rig, with the pwcam feeder and the rest of the harness measured apart from OST
- [ ] #2 Where the unaccounted ~150 % goes, profiled (perf, eBPF or Qt's scene-graph timing) on the same rig
- [ ] #3 The biggest cost found is cut, measured before and after on the same rig, and nothing is above main
- [ ] #4 The call's CPU is within reach of Teams desktop's on the same clip, or what remains is listed with its cause
<!-- AC:END -->
