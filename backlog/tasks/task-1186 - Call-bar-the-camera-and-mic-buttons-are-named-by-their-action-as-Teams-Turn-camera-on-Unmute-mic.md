---
id: TASK-1186
title: >-
  Call bar: the camera and mic buttons are named by their action as Teams (Turn
  camera on, Unmute mic)
status: To Do
assignee: []
created_date: '2026-12-26T03:08:00Z'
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
