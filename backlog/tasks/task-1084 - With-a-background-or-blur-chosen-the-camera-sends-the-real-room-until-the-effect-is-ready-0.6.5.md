---
id: TASK-1084
title: >-
  With a background or blur chosen, the camera sends the real room until the
  effect is ready (0.6.5)
status: To Do
assignee: []
created_date: '2026-12-24T07:26:00Z'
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

Soft focus or brightness alone, and presenter modes without a background, stay as they are. The still Decorate sends is meant to be the camera as it is.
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
<!-- AC:END -->
