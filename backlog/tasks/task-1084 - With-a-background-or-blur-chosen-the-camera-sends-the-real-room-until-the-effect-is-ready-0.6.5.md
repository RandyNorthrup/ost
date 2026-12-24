---
id: TASK-1084
title: >-
  With a background or blur chosen, the camera sends the real room until the
  effect is ready (0.6.5)
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-24T07:26:00Z'
updated_date: '2026-12-24T10:01:00Z'
labels:
  - privacy
  - calling
  - video-effects
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the moment blur, a picture or an animated background is chosen, no camera frame showing the real room may leave OST. Since v0.1.0 ost_vfx::Processor::own_effects() returns the frame unchanged while it has no segmentation mask (the model loading, before its first answer), when the model never starts or its worker dies, when an animated background has no frame yet, and while a chosen picture is still loading or cannot be loaded (the settings then say None). So the first frames after the camera turns on, and in the worst cases the whole call, show the room the person chose to hide. Found on 2026-12-24 while checking that Decorate turns the video on only once its background is in use.

Soft focus or brightness alone stay as they are. Standout and Reporter without a background follow the same rule: without a mask everything is background (luma 0, colour neutral), never the picture as it is; the avatar's frames are left as they are. The still Decorate sends is meant to be the camera as it is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With blur, a picture or an animated background chosen, no frame leaves before the first mask: the whole frame is covered (the background blur, or the picture alone)
- [x] #2 When the segmentation model never loads or its worker stops, frames stay covered for the rest of the call, one log line says why, and the user is told with an existing notice if there is one
- [x] #3 An animated background with no frame yet (or ever) is covered with blur, never sent as it is
- [x] #4 A background that is chosen but not loaded yet, or cannot be loaded, is a state of its own that covers the frame (joining with the camera on, turning it on, after a restart), not None
- [x] #5 Switching from none to blur or between pictures during a call, changing the camera and a new frame size never let an uncovered frame through
- [x] #6 Every path a camera frame leaves by (call, meeting, pre-join into the call, recorded clip) is covered; Green Screen with a set colour keeps its own path
- [x] #7 Unit tests for each case with a drawn frame whose marker colour never appears in an output frame, each with a red drill
- [x] #8 Measured with the drawn camera on linuxlt: how many frames, and for how long, showed the marker before the fix, and 0 after
- [x] #9 A camera still sending while the avatar takes over is covered like any camera's frames: whether frames are the avatar's is decided by the device they come from, not by the avatar being on
- [x] #10 A video app's (Frames, Styles) result made from a frame before a background began to cover is never put over a covered frame, whether it came before the choice or late after it
- [x] #11 Standout and Reporter without a mask to trust (the first frames, a model that never loads or stops) send everything as background, never the camera's picture; the avatar's frames are left as they are
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. ost_vfx: a Background::Loading state that covers; Processor covers the whole frame (the picture alone, or the blur over all) whenever there is no trusted mask: none yet, the model never loaded or its worker stopped (one log line, model_failed()), a mask older than MASK_STALE, an animation with no frame. Masks carry the camera epoch; a new frame size (another camera) or reset() starts a new one. Green Screen with a set colour keys at once (no mask needed).
2. Processor::seal() before a frame leaves the call sender (after the self-view copy): with a background chosen, a frame still showing the room (picking Green Screen colour) is covered; a frame kept from before a background was chosen is not sent again.
3. desktop video_effects: a chosen picture that is loading or cannot load covers (Loading), not None.
4. Unit tests with a drawn frame and a marker colour (stand-in models: answers, silent, never loads, dies, goes stale), a red drill each.
5. examples/vfx_cover_measure on linuxlt with the drawn camera (pwcam, marker picture): frames and ms showing the marker, before (51c57fbf3) and after.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Holes found besides the listed ones: Green Screen colour picking sent the raw frame to the call (seal() after the self-view copy); the fill path could resend a frame from before the choice; a mask that stops being renewed (MASK_STALE 2 s); an in-flight mask from another camera/size (epochs).
- Coordinator review (2026-12-24): avatar switch (the camera sender runs on until set_camera(false) has the call lock) and video app results from before the choice added as #9 and #10.
- AC #6: the clip recorder keeps its own ClipMask, which starts at 0 (all background) and stays so without a model, so it is covered already; changing the camera makes a new VideoSender with a new Processor.
- AC #2: no existing notice fits (Teams has only "Video effects are unavailable while using advanced present layout."), so for 0.6.5 it is the log line; model_failed() is there for a later notice.
- Rebased onto try065-b (5494c2364); vfx and webrtc_video are the same as in 51c57fbf3.

- Coordinator review 2: a mask counted as fresh when taken, not when its picture was taken, and survived None, picking and pauses. Masks now carry their picture's time (older than MASK_STALE: not taken), and None and picking forget the mask and start a new epoch.
- Left as is (agreed): a filter app that mixes earlier pictures into its own output could still carry some of the room.

- Evidence (2026-12-24):
  - Unit tests: vfx/src/cover_tests.rs (16, a drawn room with a red marker, stand-in models). Base on 4f410a5d5: "BASE OK: 135 ran, 0 failed" (all ost-vfx), cover_tests "BASE OK: 16 ran, 0 failed" three times. desktop video_effects::a_picture_loading_covers_the_camera (#4) and the whole workspace: coordinator's full run, 4,577 passed.
  - 14 red drills, each alone, judged by bin/drill-verdict on cover_tests: 12 on 975b88a62 (GitHub tests-bin, one run per drill), animation on f6316d6aa (run 51545100660), None/picking on 4f410a5d5; every one "RED: <its test> (1 of 16)", except no-cover-without-a-mask "RED ... (4 of 16)".
  - #2: the log line "ost-vfx: person segmentation stopped: ..."; no existing notice fits (Teams has only "Video effects are unavailable while using advanced present layout."), so none is shown in 0.6.5.
  - #6: call and meeting share the camera sender (process, preview, seal, presenter effect); joining from pre-join opens the call's sender with a new processor, covered from its first frame; the clip recorder keeps its own ClipMask (0 = all background until a mask).
  - #8: linuxlt, drawn marker camera (pwcam, 5 starts each): before (51c57fbf3) blur 35 of 562 frames (6-10 per start, last at 125-237 ms), picture 31 of 846 (5-7, last at 97-151 ms); after 0 of 568 and 0 of 830.
- Test fix 4f410a5d5: the old-mask helper waited for an answer of any age; a late one was too old to be taken anyway, so the picking drill once came out green. It now waits for a fresh one.
<!-- SECTION:NOTES:END -->
