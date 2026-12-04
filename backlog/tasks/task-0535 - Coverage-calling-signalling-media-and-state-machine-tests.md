---
id: TASK-0535
title: 'Coverage: calling signalling, media and state machine tests'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T06:00:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/calling (signaling.rs, outgoing.rs, incoming.rs, webrtc_audio.rs, webrtc_video.rs, turn.rs, ice.rs, media.rs, sdp.rs, call_test.rs, live_stream.rs, meeting_media.rs, live_roster.rs, recorder.rs, transcript.rs, codec.rs and the rest). Device code (cameras, PipeWire, cpal, hidraw, Bluetooth HFP, portals) is only excluded where it needs the hardware, and each exclusion goes in docs/testing/coverage.md. outgoing.rs and incoming.rs are being changed by other work: their tests go in separate test files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The calling state machines, parsers and signalling requests are tested for their transitions, edge cases and error answers
- [ ] #2 src/calling reaches at least 80% line coverage of the code that can run without devices; each device-only exclusion is listed with its reason
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Signalling (signaling.rs, call_test.rs pure parts) through the HTTPS test server: URLs, headers, bodies, callbacks, answers, error codes.
2. Outgoing and incoming call state machines in separate test files (outgoing_net_tests.rs, incoming_net_tests.rs): calls built without media, every conversation request and state change.
3. Media (second PR): webrtc_audio/webrtc_video SDP and RTP/RTCP state, TURN/STUN/ICE over local UDP sockets, media.rs, codec, sdp, small media files.
4. Pure logic in device-bound files tested; whole device-only files proposed for exclusion with reasons.
5. Measure with cargo-llvm-cov before/after per file.
<!-- SECTION:PLAN:END -->
