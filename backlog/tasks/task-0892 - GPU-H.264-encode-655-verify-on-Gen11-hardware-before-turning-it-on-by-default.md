---
id: TASK-0892
title: >-
  GPU H.264 encode (#655): verify on Gen11+ hardware before turning it on by
  default
status: To Do
assignee: []
created_date: '2026-12-19T01:25:00Z'
updated_date: '2026-12-25T17:28:00Z'
labels:
  - calls
  - video
  - vaapi
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/655
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
#655 encodes calls on the GPU (VA-API) but ships off by default, opt-in with OST_VAAPI_ENCODE=1, because the path has never been seen working on real hardware. On the one Intel chip measured (linuxlt, CometLake UHD, iHD 26.1.2, 2026-12-18) the driver offers H.264 only through VAEntrypointEncSliceLP, and there with VA_RC_CQP only (vainfo -a): VDEnc bitrate control needs the HuC firmware, which i915 does not load by default on Gen9.5, so the CBR config fails and OpenH264 encodes. Gen11 and later load HuC by default and should offer CBR on EncSliceLP. Before the GPU encode goes on by default it has to be measured on such a machine; and for Gen9.5 (CQP only) consider our own rate control over CQP (a per-frame QP from the target bitrate and the coded sizes), or leave those chips on OpenH264.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a Gen11+ Intel machine (or AMD radeonsi) with VA-API: vainfo shows the entry point and CBR; the encoder logs which entry point it took (EncSlice or EncSliceLP)
- [ ] #2 the_gpu_encodes_what_openh264_decodes and our_gpu_encoders_stream_is_bit_exact pass on that machine (not skipped)
- [ ] #3 camera_bench GPU vs OpenH264 on the same clip at 1000, 1500 and 2500 kbit/s: rate made within 5 % of asked, PSNR within 0.5 dB of OpenH264 or better, time per frame and live CPU at 720p30 recorded
- [ ] #4 A live 1:1 call and a meeting with OST_VAAPI_ENCODE=1: what Teams receives (size, fps, kbit/s, freezes) matches OpenH264 runs on the same link
- [ ] #5 Decision recorded: GPU encode on by default where CBR is offered (and the env var then turns it off), or stays opt-in; Gen9.5 CQP-only chips either get our own rate control over CQP (with a test of the rate it makes) or stay on OpenH264
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1-#4 open (hardware): they need a Gen11+ Intel or AMD radeonsi Linux box. This laptop (i7-8550U) and linuxlt (i7-10510U) are Gen9.5 (CQP only); the test PCs' GPUs weren't read (booked). The code is ready for it: vaapi_h264.rs:336 logs the entry point (9e84b2bd2), the_low_power_encoder_is_taken_where_its_the_only_one picks it; the two encode tests skip without a device. #3 also needs PSNR, which camera_bench doesn't print yet. #5 not built: no decision recorded, no rate control over CQP, encode still opt-in (vaapi_h264.rs:632). Once a box exists: about 2 h (15 + 10 + 30 + 60 min live with 3 accounts).
<!-- SECTION:NOTES:END -->
