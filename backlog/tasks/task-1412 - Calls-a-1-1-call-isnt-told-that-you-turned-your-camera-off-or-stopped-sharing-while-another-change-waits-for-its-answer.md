---
id: TASK-1412
title: >-
  Calls: a 1:1 call isn't told that you turned your camera off or stopped
  sharing while another change waits for its answer
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-28T13:40:00Z'
labels:
  - calls
  - video
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a 1:1 call each change of ours (camera on or off, share on or off) goes to the other side as a re-offer, and only one can wait for its answer at a time. Turn your camera off while another one waits (a share that is just starting or stopping, say) and the camera stops, but its own re-offer is refused by OST itself ("Another media change is still waiting for an answer", `reoffer` in src/calling/webrtc_audio.rs). The window then says "Your camera failed", goes on showing the camera on, and the call isn't told that it's off. Your next click on Camera is taken as a second turn off, and that one gets through.

Stop sharing has the same fault: the capture stops, the re-offer is refused, the window goes on showing your share and says "Couldn't share your content".

The wait is as long as the other side takes to answer, 35 s at most (TASK-0906), and also lasts while a change that met one of theirs waits to go again. A camera switch that fails at such a moment (#1270, TASK-1367) turns your video off the same way and ends the same way. Meetings aren't affected: they are told by media descriptions, not by a re-offer.

Found on 2026-12-28 by reading main's code (4e6fc3a1b8): `toggle_camera` in desktop/src/backend_calling.rs, `stop_screen` in desktop/src/backend.rs. Not seen in a live call yet.

A way to fix it: a turn off that can't go yet is kept with the call, the window shows it off at once, and it's sent when the other change has been answered, refused or given up. What Teams does here is still to be read in its code first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your camera turned off in a 1:1 call while another change of ours waits: the window shows it off at once, without "Your camera failed" (test)
- [ ] #2 The call is told by itself once the other change is answered, refused or given up, without another click, and only that call: held or ended meanwhile, nothing goes to another one (tests)
- [ ] #3 Turned on again before that, only what you asked last is sent, and the camera starts as after any other turn on (test)
- [ ] #4 Stop sharing does the same: shown stopped at once, told later, without "Couldn't share your content" (test)
- [ ] #5 A camera switch that fails while another change waits ends the same way (test)
- [ ] #6 Live, in a 1:1 call with Teams: the camera turned off right after Share is gone on the other side without another click
<!-- AC:END -->
