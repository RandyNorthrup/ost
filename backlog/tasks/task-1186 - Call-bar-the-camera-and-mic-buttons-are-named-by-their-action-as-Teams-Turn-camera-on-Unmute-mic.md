---
id: TASK-1186
title: >-
  Call bar: the camera and mic buttons are named by their action as Teams (Turn
  camera on, Unmute mic)
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T03:08:00Z'
updated_date: '2026-12-26T04:30:00Z'
labels:
  - calls
  - accessibility
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 names the call bar's camera and mic buttons by what they do: aria-label "Turn camera on" (video-button) and "Unmute mic" (microphone-button), read in a 1:1 call on both test PCs (cb1226s, 2026-12-26 02:40 UTC, A-bar-testpc1.json / A-bar-testpc2.json). OST's CallBarButton gives a screen reader its label, "Camera" and "Mic" (CallWindow.qml cCam / cMic); the action is only in the tooltip.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's camera and mic bar buttons have Teams' accessible names in each state (camera on and off, turning on, mic muted and unmuted, no audio, disabled), read from Teams 26334 and noted
- [ ] #2 The chevrons keep "Open video options" and "Open audio options"
- [ ] #3 A QML test of the names and a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. CallWindow.qml: CallBarButton accessibleName, camera/mic by state, the held placeholder bar (#1019).
2. Read Teams 26334's names for camera on, turning on, mic unmuted and no audio in a booked slot; correct the guesses and the spec's section 3.
3. CompactCallWindow and SharingControlBar: the same names, the same test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far on task-1186-bar-names (#1019, 537b8ba27): CallBarButton gets accessibleName (the label when empty). The camera is "Turn camera on" when off and "Turn camera off" when on or turning on. The mic is "Unmute mic" when muted, "Mute mic" when unmuted and "Turn audio on" with no audio. The held call's placeholder bar is "Turn camera on" and "Unmute mic". The chevrons keep "Open video options" and "Open audio options". desktop/tests/tst_call_bar_names.qml: 6/6 pass. Red drill (the name back to the label): 3 tests fail by name. #1 stays open: "Turn camera off", "Mute mic", "Turn audio on" and the turning-on state are OST's guesses until read in Teams 26334 (the spec's section 3 marks which are read and which are guessed). Next, in this task: CompactCallWindow and SharingControlBar get the same names.
<!-- SECTION:NOTES:END -->
