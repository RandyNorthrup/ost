---
id: TASK-0832
title: 'Calls: received video on loss: OpenH264 error concealment (investigation)'
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-15T13:43:00Z'
updated_date: '2026-12-27T21:28:00Z'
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

#2 and #3, experiment of 2026-12-27 (a cloud run on Ubuntu 26.04, openh264 0.9.10 with OpenH264 2.7.0; its claims about the crate read again in the crate's source by callbar the same day):

What it takes (#2). No crate patch and no upgrade: DecoderConfig has no public setter (its error_concealment is private and 0, decoder.rs:186/210/302), but Decoder::raw_api() gives set_option, and DECODER_OPTION_ERROR_CON_IDC takes effect at once. Two traps:
- Decoder::decode() ends with an error on every concealed picture: OpenH264 returns dsDataErrorConcealed (0x20) together with the picture, and the crate takes any state but 0 as an error (decoder.rs:346, error.rs:109). In the run it gave 21 of 150 pictures at 2 % loss, raw_api().decode_frame_no_delay() 134.
- Our depacketizer drops everything after a lost packet until the next keyframe (webrtc_video.rs, `broken`), so concealment has nothing to work on.
Two sizes: (a) about 10 lines, mode 5 and the depacketizer as it is: OpenH264 then takes a non-IDR all-I picture after a loss (it refuses it today), nothing smeared is shown; (b) about 60 lines: surviving slices and the pictures after them decoded and shown until the keyframe asked for comes.
Mode: ERROR_CON_SLICE_COPY_CROSS_IDR_FREEZE_RES_CHANGE (5). CPU: no difference without loss (2.31-2.35 ms a frame at 1280x720 in every mode); about 2.15 ms a frame at 5 % loss.

What it shows (#3). A made-up moving 1280x720 30 fps picture, 150 frames, 1.5 Mbit/s, one IDR at the start and no answer to keyframe requests, so the numbers are the worst case, not a call's:
| loss | off (now): shown, PSNR/SSIM | frame copy | slice copy (2, 4, 5) | slice motion copy |
| 0.5 % | 21/150, 19.9 dB/0.82 | 145/150, 17.7/0.86 | 145/150, 25.2/0.96 | 145/150, 24.5/0.94 |
| 2 % | 21/150, 19.9/0.82 | 134/150, 17.1/0.80 | 134/150, 24.1/0.93 | 134/150, 23.7/0.92 |
| 5 % | 15/150, 19.0/0.82 | 103/150, 17.4/0.76 | 103/150, 17.7/0.85 | 103/150, 17.7/0.81 |
| 10 packets in a row | 30/150, 21.6/0.83 | 148/150, 28.3/0.96 | 148/150, 23.7/0.94 | 148/150, 22.8/0.92 |
Off, the picture stands still but clean; with slice copy it moves with a smeared band that stays until a keyframe; frame copy blooms in wrong colours. A damaged IDR is grey without the "cross IDR" modes (25.0 dB) and copied from the picture before with them (35.0 dB).

Recommended by the run: (a) first; (b) only if #1 shows that Teams conceals rather than freezes. Nothing is decided: how it looks to a person isn't judged yet (only dB), and #1 is open. Nothing ticked.

**Rehearsal of the window recorder** (for #1; slot rec0832, 2026-12-27 21:25-21:26 UTC, Teams on the test PC, no call): the recorder draws Teams' window into pictures, also while another window covers it.
- As it stood: 109 pictures in 8 s. Under a plain magenta window: 83 in 6 s. All 1600x852, about 14 a second (72 ms apart, longest 88), none blank, nothing of the cover in them.
- Not tested: recording on the lock screen. The session wasn't locked.
- Not shown: that a moving picture is still followed under a cover. Nothing moved in Teams, so all 192 pictures were the same. The live run tells: its clip carries numbers. If they stand still in the 20 s without loss, that leg is invalid.
<!-- SECTION:NOTES:END -->
