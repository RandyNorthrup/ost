---
id: TASK-1367
title: >-
  Calls: "Turn off Avatars" and choosing another camera never start your camera
  while your video is off or going off
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-28T10:30:00Z'
updated_date: '2027-01-01T02:12:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a call with your avatar as your video, "Turn off Avatars" (Camera menu) asked for two things: your video off, and your camera as the camera again. The second went by what the window shows, which still says on until the meeting has been told, so your real camera could start while the window showed your video off. Choosing another camera went by the window too, and took the place of your avatar.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After "Turn off Avatars" no camera starts, whichever of the turn-off and the switch reaches the call first
- [x] #2 Another camera, or your avatar, takes the place of the camera only if the call itself has its camera on and no turn-off is under way; while your avatar is your video, choosing another camera leaves it that
- [x] #3 While a recording asks for your agreement, a camera switch starts nothing, and the question comes only if your video was on
- [x] #4 Each of these has a test that is red without the fix
- [ ] #5 Measured in the running app, in a call with an avatar as the video: after "Turn off Avatars" no camera device is opened
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28: shipped in 0.6.13 (ef465fc5a5).

Built so far (#1270): the same for main, on the recording-consent code of TASK-1200 (task-1367-turn-off-avatars, 09b0707f6f). In a cloud run on that commit all desktop, engine and video-effects tests, both clippy runs and the QML lint were green.

- #1: turning_avatars_off_never_starts_your_camera (camera_switch_logic.rs) runs both orders, with and without a recording that asks. tst_turn_off_avatars.qml presses the button and expects one call to the backend.
- #2: a_switch_with_the_camera_off_starts_nothing, a_switch_while_the_camera_is_on_works_both_ways, and the_app_asks_the_call_not_the_window, which reads in the source that the app asks the call and that your avatar stays your video.
- #3: a_switch_the_consent_gate_blocks_stops_the_camera_and_starts_nothing and a_camera_switch_while_consent_is_asked_starts_nothing. That the question comes only if your video was on is read in the source, by the test named last in #2.
- #4: seven faults put back one at a time, each red in the test for it. In the cloud: a turn off under way not looked at, another camera going by the window, the button's two steps. On the laptop, with the logic file's own tests: the chosen camera instead of your avatar, the question also with your video off, the consent not looked at, a camera that is off not looked at.
- #5: open. No version was measured in a live call.

- #5 stays open. Not checked live: needs OST signed in to a test account. The look is written down for whoever does it: a Meet now with your avatar as the video, then "Turn off Avatars" and another camera chosen, with every open of a camera device logged beside it.
<!-- SECTION:NOTES:END -->
