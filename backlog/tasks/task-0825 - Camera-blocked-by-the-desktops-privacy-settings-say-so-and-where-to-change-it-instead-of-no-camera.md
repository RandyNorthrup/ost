---
id: TASK-0825
title: >-
  Camera blocked by the desktop's privacy settings: say so, and where to change
  it, instead of no camera
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-15T11:27:00Z'
updated_date: '2026-12-17T08:29:00Z'
labels:
  - calls
  - camera
  - linux
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the desktop's Camera portal refuses OST (OST_CAMERA_PORTAL=1 or the Flatpak; KDE answers a stored no as a cancelled request), camera_pw sets denied() and logs "Camera access was denied", but the camera list is simply empty: the camera feed reads "no camera", pre-join says "No camera is connected" (PreJoin.qml) and Settings ▸ Devices shows no camera (SettingsView.qml). Seen live on linuxlt's KDE in TASK-0819 (2026-12-15). Teams shows a "camera access is blocked" state with how to fix it. Built so far: camera_pw::denied(), device_health's Open::Permission for a camera start the portal refuses (src/calling/camera.rs), and echo_report's NEED_PERMISSION ("OST needs permission to use this device").
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When the Camera portal refuses OST, Settings ▸ Devices and pre-join say the camera is blocked by the desktop's privacy settings, not that there is no camera
- [ ] #2 The message names where to change it: KDE: System Settings ▸ Application Permissions; GNOME: Settings ▸ Privacy ▸ Camera (else a generic "your desktop's privacy settings")
- [ ] #3 The call bar's Camera and the meeting window agree with it (no "No available camera found" while blocked), matching Teams' blocked-camera wording and layout where Teams has one
- [ ] #4 Allowing the camera afterwards (or a fresh request) brings the camera back without restarting OST
- [ ] #5 Unit tests for the state, and a live check on linuxlt's KDE with the store set to no
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. camera_pw: blocked() (portal refused), ask_again() (a refused portal asked again, at most every 5 s, on a person's camera list or camera turn; the monitor waits for it instead of ending), privacy_place() from XDG_CURRENT_DESKTOP (KDE: System Settings ▸ Application Permissions; GNOME: Settings ▸ Privacy & Security ▸ Cameras; else generic).
2. Desktop: callBackend.cameraBlockedText() (Teams' 'Allow Teams to access your camera. Go to your privacy settings to allow it.' with the desktop's place); videoDevices asks again while blocked and says blocked; os_settings 'camera' (systemsettings kcm_app-permissions where installed, gnome-control-center privacy camera); a blocked camera turn in a call says so instead of 'Your camera failed'.
3. QML: pre-join coachmark as Teams' (title, text, Open privacy settings, close), its camera flyout, Settings ▸ Devices' video card and the call's video flyout say blocked, not no camera.
4. Unit tests (rate limit, place, texts); live check on linuxlt's KDE with the store set to no, then yes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #710: blocked state in camera_pw (ask_again, rate-limited, never while a request is open), Teams' texts with the desktop's place, pre-join coachmark, Settings card, video flyouts, call status; harness --camera-blocked-test.
- ghbuild harness-tests (filter camera): 86 passed.
- Live check on linuxlt KDE: slot requested.
<!-- SECTION:NOTES:END -->
