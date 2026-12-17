---
id: TASK-0825
title: >-
  Camera blocked by the desktop's privacy settings: say so, and where to change
  it, instead of no camera
status: Done
assignee:
  - '@claude'
created_date: '2026-12-15T11:27:00Z'
updated_date: '2026-12-17T15:41:00Z'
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
- [x] #1 When the Camera portal refuses OST, Settings ▸ Devices and pre-join say the camera is blocked by the desktop's privacy settings, not that there is no camera
- [x] #2 The message names where to change it: KDE: System Settings ▸ Application Permissions; GNOME: Settings ▸ Privacy ▸ Camera (else a generic "your desktop's privacy settings")
- [x] #3 The call bar's Camera and the meeting window agree with it (no "No available camera found" while blocked), matching Teams' blocked-camera wording and layout where Teams has one
- [x] #4 Allowing the camera afterwards (or a fresh request) brings the camera back without restarting OST
- [x] #5 Unit tests for the state, and a live check on linuxlt's KDE with the store set to no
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

- Live check on linuxlt (KDE Plasma 6.6, Kubuntu 26.04), 2026-12-17 11:15–11:20 UTC. OST_CAMERA_PORTAL=1, profile spatest, permission store devices/camera/io.github.RandyNorthrup.ost = no, then yes:
  - Settings ▸ Devices: "Allow OST to access your camera. Go to System Settings ▸ Application Permissions to allow it." (0 cameras listed).
  - Pre-join: turning the camera on leaves it off and shows the coachmark.
  - Test call: pressing Camera puts the text in the status bar, not "Your camera failed".
  - Allowed: the camera list had the camera back 9 s later, with no restart.
  - The store entry was removed afterwards (back to how it was).
- Fixes from that run:
  - The coachmark repeated its title; its text is now Teams' "…needs permission to access your device. Go to … to allow it."
  - linuxlt has no Application Permissions module (flatpak-kcm isn't installed), so Plasma's page is named only where it exists (or in the Flatpak), else "your privacy settings".
  - The test call's report no longer adds "None found" under "needs permission".
  - The harness keeps OST running through the allow step.

- Follow-up (keyboard lint, TASK-0857 / #693): the coachmark is its own component, CameraPermissionCoachmark.qml. Its close button and "Open privacy settings" are AbstractButtons: Tab stops, Enter and Space, named buttons, and the focus outline on keyboard focus only. tst_camera_permission_coachmark.qml covers it. PreJoin.qml is back to 32 pointer-only buttons.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A camera the desktop's privacy settings block (the Camera portal refused OST: the Flatpak, or OST_CAMERA_PORTAL=1) is now said as such, in Teams' words, and comes back without a restart once it's allowed.

**What it says:**
- Settings ▸ Devices, pre-join's camera flyout and the call's video flyout say "Allow OST to access your camera. Go to <place> to allow it." instead of "No camera is connected".
- The place depends on the desktop:
  - KDE Plasma: System Settings ▸ Application Permissions, where flatpak-kcm provides it.
  - GNOME: Settings ▸ Privacy & Security ▸ Cameras.
  - Elsewhere: "your privacy settings".
- Pre-join shows Teams' permission coachmark with "Open privacy settings" where that page exists.
- In a call, pressing Camera puts the text in the status bar instead of "Your camera failed".
- The test call's report no longer adds "None found".

**How it comes back:** a refused portal is asked again whenever a camera list is shown or a camera is turned on, at most every 5 s and never while a request is open.

**Tests:**
- camera_pw's rate limit, the texts and settings commands per desktop, the echo report, and tst_camera_permission_coachmark.qml (keyboard).
- `--camera-blocked-test`.
- Live on linuxlt's KDE (2026-12-17): blocked everywhere; allowed, the camera came back in 9 s.

**PRs:** #710, and the keyboard follow-up.
<!-- SECTION:FINAL_SUMMARY:END -->
