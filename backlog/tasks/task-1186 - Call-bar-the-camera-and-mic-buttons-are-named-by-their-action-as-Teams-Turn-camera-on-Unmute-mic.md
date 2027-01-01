---
id: TASK-1186
title: >-
  Call bar: the camera and mic buttons are named by their action as Teams (Turn
  camera on, Unmute mic)
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T03:08:00Z'
updated_date: '2027-01-01T04:30:00Z'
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
- [x] #2 The chevrons keep "Open video options" and "Open audio options"
- [x] #3 A QML test of the names and a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. CallWindow.qml: CallBarButton accessibleName, camera/mic by state, the held placeholder bar (#1019).
2. Read Teams 26334's names for camera on, turning on, mic unmuted and no audio in a booked slot; correct the guesses and the spec's section 3.
3. CompactCallWindow and SharingControlBar: the same names, the same test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
On main (#1019, merged 2026-12-26 05:13 UTC, 36f298517): CallBarButton gets accessibleName (the label when empty). The camera is "Turn camera on" when off and "Turn camera off" when on or turning on. The mic is "Unmute mic" when muted, "Mute mic" when unmuted and "Turn audio on" with no audio. The held call's placeholder bar is "Turn camera on" and "Unmute mic". The chevrons keep "Open video options" and "Open audio options". desktop/tests/tst_call_bar_names.qml: 6/6 pass. Red drill (the name back to the label): 3 tests fail by name. #1 stays open: "Turn camera off", "Mute mic", "Turn audio on" and the turning-on state are OST's guesses until read in Teams 26334 (the spec's section 3 marks which are read and which are guessed). Next, in this task: CompactCallWindow and SharingControlBar get the same names.

Built so far (#1023, open, approved): The Sharing control bar's Mic and Camera are named by their action for a screen reader, as on the call bar (BarItem's accessibleName); their visible labels stay "Mic" and "Camera", and the description no longer repeats the name. The compact call window already named them by their action; tst_compact_call_names.qml now holds it, in its toolbar and the gallery's. Tests: tst_sharing_control_bar.qml 7/7, tst_compact_call_names.qml 4/4. Red drills: the sharing bar's name back to the label fails test_mic_and_camera_named_by_their_action; the compact window's "Camera" / "Mic" fails both of its tests. #1019 is on main (merged 2026-12-26 05:13 UTC). Still open: #1 (Teams' names for camera on, turning on, mic unmuted and no audio, read in the 13:05 UTC slot) and the Sharing control bar's names in Teams, not read yet.

Ticked 2026-12-26 with this evidence. #2: tst_call_bar_names.qml (on main) asserts the chevrons keep "Open video options" and "Open audio options" (test_camera_named_by_its_action, test_mic_named_by_its_action); in #1019's CI (run 51896929159, QML unit tests) all CallBarNames tests passed, 136 QML test files passed. Red drill 2026-12-26 on main babc5d5f7: both chevron labels renamed ("Video options", "Audio options") fail exactly those two tests, by name ("the chevron keeps its name"). #3: the same file, 6/6, with the red drill by name noted above (the name back to the label fails 3 tests by name). #1 stays open until Teams' names for camera on, turning on, mic unmuted and no audio are read (cb1226v, 2026-12-26 13:05 UTC).

Teams 26334's camera half of #1, read live 2026-12-26 13:09 UTC on testpc2 (OST Test 5 in a 1:1 call; slot cb1226v, leg N, out/N-1..N-7 json): camera off: video-button "Turn camera on", tip "Turn camera on (Ctrl+Shift+O)"; pressed: still "Turn camera on" and disabled at 8 ms, then "Turn camera off" (tip "Turn camera off (Ctrl+Shift+O)") at 140 ms; no aria-pressed in any state; the chevrons stay "Open video options" and "Open audio options". OST differs while the camera turns on: CallWindow's camera button names it "Turn camera off" at once (on = cameraOn || cameraPending) and stays enabled; to change under #1. The mic half wasn't read: testpc2 had no microphone (its virtual cable was off), so the mic button stayed "Unmute mic", disabled, tip "No Device Selected"; it is read again in the next slot. #1 stays open.

Built so far (#1064): while the camera is turning on, its bar button keeps "Turn camera on" (Teams 26334 read it "Turn camera on" and disabled at 8 ms after the press, cb1226v leg N) instead of "Turn camera off"; tst_call_bar_names asserts it and that the button is not usable then (red on the old line: Actual "Turn camera off"). Still open for #1: the mic half (muted, unmuted, pressed, hovered) and "no audio" after the Meet now pre-join's Don't use audio, both read live in Teams in the next call-bar slot.

Read live 2027-01-01 02:08 and 02:14 UTC (slot cb1231g, legs C and R; Teams 26334 on winpc as Test 1 in a work 1:1 with a working microphone): unmuted the button is "Mute mic", enabled; after the press it's still "Mute mic" at 0 ms and "Unmute mic", enabled, at 108 and 128 ms; no aria-pressed in either state. OST has the same two names.
Not clean, so not counted: joined with "Don't use audio" on testpc2 (02:06 UTC) the button was "Unmute mic" and disabled, but Windows there doesn't let Teams use a microphone at all ("Mic is not available" on the pre-join, "Permission to access your mic?" in calls), which may be what disabled it. Still to read with a working microphone: no audio, and the tips.
<!-- SECTION:NOTES:END -->
