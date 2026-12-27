---
id: TASK-1176
title: 'Calls: the software encoder sends a keyframe every 17 frames on a busy picture'
status: In Progress
assignee:
  - '@calls'
created_date: '2026-12-25T23:26:00Z'
updated_date: '2026-12-27T00:45:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On a busy picture OST's software H.264 encoder (OpenH264) sends a keyframe every 17 frames (0.567 s at 30 fps), each about 170-190 kB at 960x540: about 2.4 Mbit/s of keyframes alone against a video target of 1125 kbit/s, without any loss.

Seen in OST's logs ("keyframe sent", target_kbps=1125):
- 2026-12-25, a 1:1 call to Teams desktop with the "snow" test pattern (PR #860's build): 0.57 s apart, perfectly regular, in every phase.
- 2026-12-23, main's build (and a branch of it), a 1:1 call to Teams web: with the "snow" pattern 0.57 s apart, 172 kB, while the peer asked for a keyframe (PLI/FIR) only 21 times in 2.5 min; with the simple "ball" pattern 2.00 s apart, the encoder's own period (send_fps * 2 frames).

So it isn't the peer's keyframe requests, a size change or the period. The likely cause is OpenH264's scene-change detection, which is on by default (openh264 crate EncoderConfig::scene_change_detect) and isn't set in codec.rs soft_realtime: a busy or noisy picture looks like a new scene. A real camera in low light is noisy too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause is shown: the same busy picture encoded with OpenH264's scene-change detection on and off (keyframes per 60 frames, their size)
- [x] #2 On a busy picture OST sends keyframes only at its period and when the peer asks (PLI/FIR, a layer request), and on a drawn moving picture the video sent stays near its target; a test counts keyframes over a busy clip, and one measures the rate over a drawn moving one
- [ ] #3 Each keyframe sent says in the log why it was made (period, PLI/FIR, layer request, new encoder)
- [ ] #4 Live, a 1:1 call: with the busy test pattern keyframes at the period only, and with a drawn moving picture the sent rate near the target
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. #1 and #2: scene-change detection off in live calls' OpenH264, tests on the snow (cadence) and a camera picture (rate, a cut without a keyframe), drill with the detection back on (in the commit "Calls: a busy picture gets keyframes only at the period or when asked").
2. #3: each keyframe's reason (period, PLI/FIR, layer request, new encoder) carried from where it is asked to the "keyframe sent" line, with a test per reason.
3. #4: live, a 1:1 call to Teams desktop with the snow pattern, keyframes and the sent rate read from OST's log, a booked slot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26, calls: the cause (#1) and the fix (#2) in the commit "Calls: a busy picture gets keyframes only at the period or when asked", scene-change detection off in live calls' OpenH264; #3 (why each keyframe) and #4 (live) still open.
- Measured on linuxlt (640x360, 90 frames, period 60, target 1125 kbit/s, QP from the slice headers): snow, detection on: 6 IDRs (every 17 frames), largest 143 kB, 16942 kbit/s; off: 2 IDRs (0, 60), 143 kB, 16159 kbit/s. The rate on snow is OpenH264's QP stop: a QP range with a minimum of 0 (the openh264 crate's default, QpRange::new(0, 51)) is replaced by 12..42 (encoder_ext.cpp:375, rc.h:70/72); at a fixed QP 42 the snow needs 15899 kbit/s, at 51 2777. So the snow tests the keyframe cadence only.
- The QP ceiling (42) left as it is: on a calm camera picture the rate holds 0.97-1.00x the target at every size OST's bitrate scaler sends at its least rate (1280x720@1000, 960x540@500, 640x360@250, 480x270@150, 320x180@80) and at 640x360@300/1125, QP at most 32, and identical with qp 12..51. Only pictures as busy as snow or a detailed panning texture reach the stop (texture 4120 kbit/s at 1125, 1390 with qp 12..51).
- Bitrate vs Quality mode: no measurable difference at the same QP range; frame skipping on snow and the texture dropped 16-28 frames a second (gaps up to 0.63 s), none on the camera picture. Neither is changed.
- A cut without a keyframe reads at once on the camera picture: 42.8 dB luma PSNR at the cut (frame 45, off the period), 41.8 five frames on (the clip's +-3 noise holds any PSNR near 42).
- libwebrtc for reference (webrtc.googlesource.com src main 84c3a5b78abb, modules/video_coding/codecs/h264/h264_encoder_impl.cc): GetDefaultParams (:748), RC_BITRATE_MODE (:763), frame skip = frame_dropping_on (:768), no QP range and no scene-change setting: OpenH264's defaults (param_svc.h:166 detection on, :176-177 QP 0..51, so 12..42 as ours). The difference that matters: libwebrtc steps the size down when the QP goes high (QP thresholds 24/37, :81-82), OST by the bitrate alone (webrtc_video.rs BITRATE_MIN_KBPS).
- Follow-up, its own task: "Calls: the camera steps down a size while its QP stays high, not by the bitrate alone" (a size step on a high QP, as libwebrtc; in the reachable rows measured the QP never came near the stop, at most 32).
- Shares measured too (2026-12-26, GitHub's runner): 16 rows (1280x720 at 10 fps 1500 and 500 kbit/s and at 30 fps 2500, 1920x1080 at 10 fps 1500; a slide change and a 14 px scroll), identical with detection on and off: OpenH264 found no new scene in slides or scrolling, so detection is off for shares as for the camera.

State check 2026-12-26 (main 169e81628): #1 is met by the measurement above (snow, period 60: 6 keyframes in 90 frames with scene-change detection, 2 without; largest 143 kB both ways) and src/calling/codec_tests.rs scene_change_detection_makes_keyframes_of_a_snowy_picture.
Open:
- #2: its keyframe half is met (codec_tests.rs a_call_encoder_makes_keyframes_of_a_snowy_picture_only_at_its_period_or_when_asked; drill run 51910354448 RED). Its rate half is not: snow runs at 16159 kbit/s against a 1125 target, as measured above. The wording needs a decision.
- #3: not built. The log says "keyframe sent" without the reason.
- #4: a live 1:1 call with Teams desktop and the busy pattern (Linux with a camera or the test camera, and a test PC with Teams); its rate half is #2's.

State check 2026-12-26 (main f7136c081): the rate half of #2 and #4 is now measured on a drawn moving picture instead of snow. Snow can't show it: at OpenH264's highest QP (42) it still takes 16159 kbit/s against a target of 1125 kbit/s. The keyframe half keeps the busy picture.
- #2: codec_tests.rs a_call_encoder_holds_its_rate_on_a_camera_picture_and_a_cut_reads_without_a_keyframe already measures the encoder on such a picture (at most 1.2 times the target; 0.99 measured on linuxlt).
- #4 needs a slot: Linux sending both pictures in a 1:1 call, and a test PC with Teams desktop.
- #3 isn't built.

State check 2026-12-27 (main 70a4378c9): #2 is met as reworded, by two tests in src/calling/codec_tests.rs:
- the keyframes over a busy clip: a_call_encoder_makes_keyframes_of_a_snowy_picture_only_at_its_period_or_when_asked (the period's keyframes and the one asked for, no others; red in drill run 51910354448);
- the rate over a drawn moving picture: a_call_encoder_holds_its_rate_on_a_camera_picture_and_a_cut_reads_without_a_keyframe (at most 1.2 times the target; 0.99 measured on linuxlt).
Open: #3 (not built) and #4 (a slot).
<!-- SECTION:NOTES:END -->
