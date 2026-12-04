---
id: TASK-0535
title: 'Coverage: calling signalling, media and state machine tests'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T16:26:00Z'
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
- [x] #1 The calling state machines, parsers and signalling requests are tested for their transitions, edge cases and error answers
- [x] #2 src/calling reaches at least 80% line coverage of the code that can run without devices; each device-only exclusion is listed with its reason
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Signalling (signaling.rs, call_test.rs pure parts) through the HTTPS test server: URLs, headers, bodies, callbacks, answers, error codes.
2. Outgoing and incoming call state machines in separate test files (outgoing_net_tests.rs, incoming_net_tests.rs): calls built without media, every conversation request and state change.
3. Media (second PR): webrtc_audio/webrtc_video SDP and RTP/RTCP state, TURN/STUN/ICE over local UDP sockets, media.rs, codec, sdp, small media files.
4. Pure logic in device-bound files tested; whole device-only files proposed for exclusion with reasons.
5. Measure with cargo-llvm-cov before/after per file.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Tests in new *_tests.rs files with the 3-line #[cfg(test)] #[path] hook (outgoing.rs/incoming.rs: hook only).
- Test-only seams: webrtc_audio start_with_role opens no audio device under cfg(test) (the test queues mic/speaker channels); trouter::test_endpoint (thread-local endpoint); live_roster subscribe_as and voice_isolation download use the test route under cfg(test).
- ICE socket tests run on real time (paused time raced the loopback answers under llvm-cov).
- Measured (cargo-llvm-cov, all teams-cli lib tests, 1934 passed): src/calling 59.2% -> 82.1% of lines (18476 -> 8197 missed); without the device-only files 62.7% -> 88.5%.
- Proposed whole-file exclusions (device or portal only; missed/total after): camera_pw 576/1325, hid_telephony 561/1213, audio 454/925, camera 402/852, hfp 323/395, screencast 281/500, system_sound 251/318, camera_controls 231/361, remote_input 178/178, pw_defaults 169/277, content_camera 136/136, audio_test 75/199, ringtone 57/103. Optional: call_test 825/1169 (live call against Microsoft's services).
- Left: outgoing start_tagged and incoming answer paths that set up live WebRTC media and Trouter; webrtc_audio camera/share and LocalAudio::prepare (public STUN); webrtc_video camera paths; media.rs MediaSession::start (cpal); sign_detection model download.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Tests for the calling area, measured with cargo-llvm-cov: src/calling went from 59.2% to 82.1% line coverage (18,476 -> 8,197 missed lines); the code that runs without devices from 62.7% to 88.5%.

Tested:
- Signalling (signaling.rs) through the HTTPS test server: every conversation and call-controller request, its URL, IC3/Skype tokens, chain ids, callback URLs, bodies, answer parsing, 4xx/5xx and refused non-Teams links.
- Outgoing and incoming call state machines (outgoing_net_tests.rs, incoming_net_tests.rs): calls built without media, every in-call request (hold, park, transfer, lobby, roles, states, recorder, content sharing, re-offers) and the state they change.
- Media: two WebRTC sessions over loopback (ICE, DTLS-SRTP, Opus, DTMF, hold, re-offers), the receive/send loops packet by packet, video send/receive, TURN against a fake server, ICE agents, media.rs loops, codec, SDP, RTCP.
- Recording, call test parsers and Trouter waits, meeting media session, live stream proxy, live roster, transcript, recorder, small parsers; the pure logic in device files (HID descriptors and buttons, camera fit/avatar, room devices, screen share token, voice isolation zip and download refusals).

Test-only seams (cfg(test)): no audio device in webrtc_audio sessions, a thread-local Trouter endpoint, the test route for live_roster and the voice isolation model download. Production behaviour unchanged.

Proposed exclusions (device or portal only) are listed in the notes with their missed lines.
<!-- SECTION:FINAL_SUMMARY:END -->
