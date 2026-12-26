---
id: TASK-1194
title: >-
  Calls: the camera steps down a size while its QP stays high, not by the
  bitrate alone
status: To Do
assignee: []
created_date: '2026-12-26T05:23:00Z'
labels:
  - calls
  - enhancement
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's camera steps to a smaller size by the bitrate alone (webrtc_video.rs BitrateScaler, BITRATE_MIN_KBPS: 720p under 1000 kbit/s, 540p under 500, 360p under 250, 270p under 150 at 30 fps). libwebrtc's H.264 encoder also steps the size down when the encoder's QP stays high (h264_encoder_impl.cc:81-82, QP thresholds 24 and 37 for its quality scaler; webrtc.googlesource.com src main 84c3a5b78abb).

OpenH264 holds our QP to 12..42 (the crate's default range with a minimum of 0 is replaced, encoder_ext.cpp:375). A picture that sits at that stop is sent at more than its target: in TASK-1176's measurement a detailed panning texture at 640x360 and 1125 kbit/s went out at 4120 kbit/s. A calm camera picture never came near it there (QP at most 32 at every size and rate the bitrate scaler sends at), so this is for busy pictures: a smaller size at a readable QP instead of a full size over its rate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test: a picture that holds the encoder's QP at the top of its range steps the camera to the next smaller size, and back up only once the QP has been low for a while (no flapping)
- [ ] #2 On such a picture the rate sent after the step stays near its target; a calm picture never steps down for its QP
<!-- AC:END -->
