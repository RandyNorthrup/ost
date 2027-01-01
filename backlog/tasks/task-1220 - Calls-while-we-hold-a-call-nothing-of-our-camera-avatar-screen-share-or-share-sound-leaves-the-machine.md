---
id: TASK-1220
title: >-
  Calls: while we hold a call, nothing of our camera, avatar, screen share or
  share sound leaves the machine
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-26T14:30:00Z'
updated_date: '2027-01-01T01:32:00Z'
labels:
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Until 0.6.9 a hold stopped only our sound: the camera and a screen share went on being sent to the other side while the call was held, and in the breakout room case OST even showed the camera as off. Hold here means the Hold button and consult (set_first_held_in in desktop/src/backend.rs) and the main meeting while you are in a breakout room (join_room_holding_main in desktop/src/backend_calling.rs). Call waiting (hold_shown in desktop/src/call_waiting.rs) turned the camera and the share off itself.

Fixed in 0.6.10: nothing of the camera, the avatar or a share is sent while we hold a call, and the first picture after Resume is a keyframe. From 0.6.10 to 0.6.13 one case was left: a share that was still starting when Hold was pressed began during the hold and was sent after Resume; 0.6.14 ends it with the hold. Since 0.6.15 the camera itself is closed during a hold too (on main with the merge-back of 0.6.15); before, it stayed open and its pictures were thrown away.

What is left: a test for a share's sound, the place in Teams' code for what comes back after Resume, and what Teams sends while the other side holds the call (not looked at yet).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While we hold a call, in every way (Hold button, consult, call waiting, the main meeting during a breakout room, a call held before its media exists, a call that starts held), not one packet of camera, avatar, screen share or share sound leaves the machine: one gate in the media session below every sender (before SRTP and forwarding; its queues and retransmissions emptied too), so no new way in can forget it
- [ ] #2 After Resume the first video packet is a keyframe; whether the camera and the share come back on by themselves, and what the camera and share buttons show while held, follow Teams 26334 (LocalHold), written down with the place in its code
- [ ] #3 Held by the other side (RemoteHold): what Teams 26334 sends then (sound, camera, share) is written down, and OST does the same
- [ ] #4 Tests at the packet level, one per way in: held gives zero packets of every kind, resumed gives a keyframe first; each with a red drill
- [ ] #5 Live: what the other person sees while we hold (Teams' received bytes and a screenshot), with 0.6.8 and with the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27: shipped in 0.6.10 (998c2c905, bbef9feda, 438a61601, fccdb2b74, 34032a9fa, 8acfc8752). On main since 2026-12-28 by #1211.

- #1: while a call is held, the camera, avatar and share senders drop each picture before it is encoded or numbered; a gate in each video forwarder drops what was already on its way. Ways in covered: Hold button, consult, taking a waiting call, the main meeting during a breakout room, a call held from its start. Tests: a_held_call_sends_nothing_of_its_video_and_a_keyframe_first_after, a_call_held_from_its_start_sends_no_video_until_resumed, a_held_calls_pictures_use_up_no_sequence_numbers, a_breakout_rooms_main_meeting_ends_our_share_and_camera_before_its_hold. Still to show: share sound, which has no test of its own.
- #2: the first picture after Resume is a new one and a keyframe (nothing_from_before_a_hold_goes_out_after_it). The camera comes back if it was on; the share ends with the hold and doesn't restart; after a breakout room the camera stays off. Still to do: the place in Teams' code written down here.
- #3: open. Teams' own hold was not tested.
- #4: drills on 0.6.10's line on 2026-12-26: 13 of 15 red; one stayed green (the keyframe asked for only when something was dropped) and one didn't compile (the senders' hold control). The drill for 8acfc8752 was red. Repeated on main's code on 2026-12-28 (main 900dcd6b4 with the port, #1211): all 18 drills red as predicted, no other test red, the two from before among them (a_hold_with_nothing_on_its_way_asks_for_no_keyframe; both_video_senders_go_through_the_sessions_hold_gate). The full table is in #1211.
- #5: live on 2026-12-27, OST and Teams 26334 on two PCs, the 0.6.10 candidate (same call code as the release) against main without the fix (b005e2d7e), not against 0.6.8. With the fix, OST sent no camera picture from 3 s after the Hold press until Resume, Teams' window lost the picture while held and had it back after Resume. Without it, OST logged 555 sent pictures between 3 s after the press and Resume. A share ended before the hold, and Teams showed none while held.

Built so far (#1211): the hold of our camera, avatar and screen share on main, a share that is still starting included.

- Hold also ends a share that is still starting. In a 1:1 call a share starts when the other side answers the re-offer; pressed before that, Hold left the capture waiting, the answer started it in the held call, and Resume sent the screen by itself (found by Codex in #1211, af957505c). An answer that comes afterwards starts nothing, and the call is told that we don't share.
- Tests of that commit on main 1c6bd9828 with the port: teams-cli 5116 passed, ost-desktop 1614, ost-vfx 156, the command-line tests 10, none failed. Its five faults were red as predicted, no other test red. Two of the five tests read the source text, because the desktop tests have no call with media.
- Releases: 0.6.10 to 0.6.13 have that share, which starts during the hold and goes out on Resume; 0.6.14 is the first without it (7344a8b21d). Up to 0.6.9 a hold didn't stop the camera or a share at all.
- Not tried in a live call on main. Nothing is ticked: #1 and #4 also ask for share sound, which still has no test of its own; #2, #3 and #5 stay open for the reasons above.
<!-- SECTION:NOTES:END -->
