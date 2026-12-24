---
id: TASK-1084
title: >-
  With a background or blur chosen, the camera sends the real room until the
  effect is ready (0.6.5)
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-24T07:26:00Z'
updated_date: '2026-12-24T07:52:00Z'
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
- [ ] #1 With blur, a picture or an animated background chosen, no frame leaves before the first mask: the whole frame is covered (the background blur, or the picture alone)
- [ ] #2 When the segmentation model never loads or its worker stops, frames stay covered for the rest of the call, one log line says why, and the user is told with an existing notice if there is one
- [ ] #3 An animated background with no frame yet (or ever) is covered with blur, never sent as it is
- [ ] #4 A background that is chosen but not loaded yet, or cannot be loaded, is a state of its own that covers the frame (joining with the camera on, turning it on, after a restart), not None
- [ ] #5 Switching from none to blur or between pictures during a call, changing the camera and a new frame size never let an uncovered frame through
- [ ] #6 Every path a camera frame leaves by (call, meeting, pre-join into the call, recorded clip) is covered; Green Screen with a set colour keeps its own path
- [ ] #7 Unit tests for each case with a drawn frame whose marker colour never appears in an output frame, each with a red drill
- [ ] #8 Measured with the drawn camera on linuxlt: how many frames, and for how long, showed the marker before the fix, and 0 after
- [ ] #9 A camera still sending while the avatar takes over is covered like any camera's frames: whether frames are the avatar's is decided by the device they come from, not by the avatar being on
- [ ] #10 A video app's (Frames, Styles) result made from a frame before a background began to cover is never put over a covered frame, whether it came before the choice or late after it
- [ ] #11 Standout and Reporter without a mask to trust (the first frames, a model that never loads or stops) send everything as background, never the camera's picture; the avatar's frames are left as they are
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
<!-- SECTION:NOTES:END -->
