---
id: TASK-0832
title: 'Calls: received video on loss: OpenH264 error concealment (investigation)'
status: To Do
assignee: []
created_date: '2026-12-15T13:43:00Z'
updated_date: '2026-12-25T17:28:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Any lost packet in received video freezes the picture until a new IDR arrives, a keyframe request round trip away. The cause is how we build the decoder: the openh264 crate (0.9.10, OpenH264 2.7.0 from source) creates it with error concealment off (DecoderConfig::new(), eEcActiveIdc 0), and that version has no way to turn it on. With concealment off, OpenH264 refuses every access unit without an IDR NAL after a reference loss (decoder_core.cpp UpdateAccessUnit: "Key frame lost ... CAN NOT find IDR"), including non-IDR I pictures. A laptop check with libopenh264 2.6.0 (non-IDR I picture every 15 frames) decoded nothing after a loss with concealment off, and recovered at the next I picture with ERROR_CON_SLICE_COPY. Found reviewing #645. Investigation only: compare with Teams and size the change before deciding.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams desktop shows on packet loss in received video (freeze until a keyframe, or smeared/concealed pictures), observed live and described with shots
- [ ] #2 What turning concealment on in OST would take: a patch to the openh264 crate, an upgrade, or the raw API, with the concealment mode to use and its cost
- [ ] #3 The artefacts each concealment mode shows on a lossy test stream, compared with the freeze we have now, and a recommendation
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 open (live): Teams desktop on a test PC receiving video with loss injected (tc netem on a Linux sender), 2 accounts, about 45 min with shots. #2 not built (desk research): the decoder is still DecoderConfig::new() (codec.rs:260, webrtc_video.rs:710), openh264 0.9.10; no write-up. #3 not built: no lossy-stream comparison yet.
<!-- SECTION:NOTES:END -->
