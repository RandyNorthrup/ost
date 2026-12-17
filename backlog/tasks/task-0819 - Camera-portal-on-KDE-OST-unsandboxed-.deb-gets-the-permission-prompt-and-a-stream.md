---
id: TASK-0819
title: >-
  Camera portal on KDE: OST (unsandboxed .deb) gets the permission prompt and a
  stream
status: Done
assignee:
  - '@claude'
created_date: '2026-12-15T05:20:00Z'
updated_date: '2026-12-15T12:03:00Z'
labels:
  - calls
  - camera
  - linux
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On linuxlt's real KDE, OST signed in with OST_CAMERA_PORTAL=1 got "Portal request was cancelled" from KDE's camera portal in both zbus builds (the security agent's #579 run, 2026-12-14 05:15 UTC). Pre-granting camera under io.github.RandyNorthrup.ost in the permission store didn't help, so KDE likely knows the unsandboxed host app by another ID, or that test build had no installed .desktop file. OST's camera path (src/calling/camera_pw.rs portal_remote) opens org.freedesktop.portal.Camera without registering the host app first; only global_shortcuts.rs calls ashpd::register_host_app(io.github.RandyNorthrup.ost). Check with the installed .deb (its io.github.RandyNorthrup.ost.desktop present) on KDE; if it still cancels, find which app ID KDE expects (the registry's register_host_app, the systemd scope / cgroup name, or the .desktop name) and fix it so the prompt shows and a stream opens.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With the installed .deb on KDE Plasma (linuxlt), OST_CAMERA_PORTAL=1 (or the Flatpak) shows KDE's camera permission prompt and, once allowed, opens a PipeWire camera stream in a call
- [x] #2 A refusal or a cancel shows OST's camera denied state, not a hang
- [x] #3 The app ID KDE uses for OST is recorded (registry, scope or .desktop), and OST registers it before its first portal request
- [x] #4 Checked live on linuxlt in a coordinator slot
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cause (2026-12-15): an unsandboxed OST made its portal requests without naming itself, so xdg-desktop-portal had no app ID for it (the permission store's devices/camera entry for "" is "no" on linuxlt) and KDE's camera portal cancelled. Fix: OST registers io.github.RandyNorthrup.ost with the host app registry (org.freedesktop.host.portal.Registry.Register, ashpd::register_host_app) once per process: the registry names a D-Bus connection once and only before its first portal call, and ashpd shares one connection, so start-up (main.rs) starts the registration on the app runtime and each portal path (camera, screen sharing, remote input, call keys) awaits the same OnceCell before its first request. A refusal (already named, an older portal without the registry, no answer in 10 s) is logged and ignored; a Flatpak or Snap is named by its sandbox.

Tests: Coverage starts the device fixtures with OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1 (#625's mock Camera portal refuses an unnamed connection). On testpc2 with #625 merged in: fixture_tests 3/3 plain and 3/3 with OST_CAMERA_PORTAL=1; red drill (the camera path's registration removed) 0/3, the camera list refused. The live linuxlt check (ACs #1, #2, #4) is in the 2026-12-15 11:15 UTC slot.

Built so far: OST names itself to xdg-desktop-portal (io.github.RandyNorthrup.ost, the host app registry) once per process, at start-up and awaited by every portal path; Coverage's device fixtures require the registration (OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1). Left: the live check on linuxlt's KDE with the installed .deb (ACs #1-#4), 2026-12-15 11:15 UTC.

Live check (linuxlt, KDE Plasma, Integrated Camera, 2026-12-15 11:19-11:25 UTC, the #629 harness build as ost-test1 with OST_CAMERA_PORTAL=1, the .deb installed for its io.github.RandyNorthrup.ost.desktop; --camera-privacy-test --camera-portal-only opens only the clip recorder's camera; no camera frames saved):
- Registered: OST's log reads "named to the desktop portal as io.github.RandyNorthrup.ost" at start-up.
- No permission yet: KDE showed its prompt "Allow OST to Use the Camera? / OST wants to access the camera" (OK / Cancel), named from the .desktop file; the recorder waited with an empty preview. Left unanswered, closing the recorder ended the request (no hang, OST quit cleanly) and KDE stored devices/camera io.github.RandyNorthrup.ost = no; no dialog was left behind.
- Allowed (io.github.RandyNorthrup.ost = yes): no prompt; the recorder listed the camera through the portal's PipeWire remote ("Integrated Camera", pipewire:v4l2_input.pci-...) and opened it. The recorder takes the same camera_pw portal path a call does.
- Refused (= no): "PipeWire cameras: Camera access was denied: Portal request was cancelled", the camera feed reads no camera, the recorder offers none, and OST carries on and quits cleanly (exit 0). KDE answers a stored no as a cancelled request, which is what the unregistered OST got from the "" = no entry before (the cause).
- Restored afterwards: the store back to its "" entry only, the .deb removed (installed-tools.md).
The first attempt at 11:15 ran into a 75 s timeout: under the codec build's load OST took about 74 s to sign in; the rerun gave it 200 s.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An unsandboxed OST (the .deb, the tarball) made its desktop-portal requests without naming itself, so xdg-desktop-portal had no app ID for it; KDE's permission store keeps "no" for the empty ID and answers it as a cancelled request, so the camera portal refused. #629: OST names itself io.github.RandyNorthrup.ost to the portal's host app registry once per process, at start-up, and every portal path (camera, screen sharing, remote input, call keys) awaits that before its first request; a refusal is logged and ignored, a Flatpak or Snap is named by its sandbox. Coverage's device fixtures require the registration (the mock Camera portal refuses an unnamed connection; red drill 0/3 without it). Checked live on linuxlt's KDE (2026-12-15): OST registers; with no permission KDE prompts "Allow OST to Use the Camera?"; allowed, the camera opens through the portal's PipeWire remote with no prompt; refused, OST shows no camera and carries on without hanging. Follow-up, as a task of its own: say the camera is blocked by the desktop's privacy settings, and where to change it, instead of no camera.
<!-- SECTION:FINAL_SUMMARY:END -->
