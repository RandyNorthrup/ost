---
id: TASK-0819
title: >-
  Camera portal on KDE: OST (unsandboxed .deb) gets the permission prompt and a
  stream
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-15T05:20:00Z'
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
- [ ] #1 With the installed .deb on KDE Plasma (linuxlt), OST_CAMERA_PORTAL=1 (or the Flatpak) shows KDE's camera permission prompt and, once allowed, opens a PipeWire camera stream in a call
- [ ] #2 A refusal or a cancel shows OST's camera denied state, not a hang
- [ ] #3 The app ID KDE uses for OST is recorded (registry, scope or .desktop), and OST registers it before its first portal request
- [ ] #4 Checked live on linuxlt in a coordinator slot
<!-- AC:END -->
