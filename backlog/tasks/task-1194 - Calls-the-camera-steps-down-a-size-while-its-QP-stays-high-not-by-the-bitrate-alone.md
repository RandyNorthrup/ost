---
id: TASK-1194
title: >-
  Calls: the camera steps down a size while its QP stays high, not by the
  bitrate alone
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-26T05:23:00Z'
updated_date: '2026-12-28T12:56:00Z'
labels:
  - calls
  - enhancement
dependencies: []
priority: high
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Raised to high on 2026-12-28 and before #1148: in TASK-1175's live run a busy picture was sent at 18.3 Mbit/s at 960x540 (target 1125 kbit/s), 5.0 Mbit/s at 640x360 (435 to 575) and 4.6 Mbit/s at 480x270 (about 160), so a 1500 kbit/s uplink stayed flooded while the estimate had long come down. The encoder's QP stops at 42 there. To look at with it: the QP range up to 51, so that a picture can go down to its target before the size steps.
Also seen there: OpenH264 answers a new rate above the one it was made with as refused (rc 1, "encoder bitrate change refused"), since the crate sets that one as the most. The new rate takes effect all the same (measured below); only the log line is wrong.

Measured offline, 2026-12-28 (cloud run calib1194: OST's own scaler and encoder settings as on main 4e6fc3a1b8, 10 s of GStreamer pictures drawn at 1280x720, the rate from the third second on, kbit/s):
- Snow with today's QP 12 to 42: 18167 at 960x540 for a target of 1125, 5105 at 640x360 for 575, 596 at 480x270 for 160. With 12 to 51: 1847, 668, 166.
- The test camera's scrolling smpte bars (they have a snowy corner): 1740 at 960x540 for 1125 and 1531 for 500, 569 at 640x360 for 250. With 12 to 51: 1142, 500, 250.
- So a QP up to 51 brings these pictures to within 1.1 times the target, but for snow at 640x360 and larger (1.16 to 2.71 times) and the smpte bars at 736x414 for 1125 (1.41 times): there the size has to step down too.
- smpte75 bars with 3 to 16 % snow laid over them (GStreamer's compositor) are sent at 1.00 times the target at every size and rate tried (960x540 to 320x180, 1125 to 93), the same with both ranges, so they never reach QP 42. That is the picture for TASK-1175's repeat, with 10 % snow; for a camera of 640x360 it is still to be measured.
- Made for 160 kbit/s and told 575 (answer 1, "refused"), the encoder sends 574 to 576 of these bars.
<!-- SECTION:NOTES:END -->
