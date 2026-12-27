---
id: TASK-0801
title: >-
  X11 and XWayland: the banner keeps the same gap above the panel as on Wayland
  (per-monitor work area)
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-14T03:39:00Z'
updated_date: '2026-12-27T03:53:00Z'
labels:
  - desktop
  - notifications
  - x11
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live on linuxlt 2026-12-14 (KDE Plasma 6, KWin 6.6, #456 c9aa3f38): under XWayland the banner sits 46 px lower than the Wayland one on the same output, since Qt's X11 availableGeometry is the screen intersected with _NET_WORKAREA, one rectangle for the whole X desktop (0,0,2592,1399 there), so a panel on a monitor that isn't at the desktop's edge isn't subtracted. Teams keeps its toast 90 px above the work area of the primary monitor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under XWayland, OST places the banner from the primary output's usable area (the compositor's, e.g. through a never-mapped layer-shell surface on a private Wayland connection), identical to the Wayland banner on the same output, checked live on KDE with the panel on the primary
- [ ] #2 On an X11 session with several monitors, the per-monitor work area comes from the docks' _NET_WM_STRUT_PARTIAL (or _GTK_WORKAREAS_D0 where the window manager sets it), checked live
- [ ] #3 --banner-screen-test reports the banner's gap above the work area and fails when X11 and Wayland differ
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: desktop/src/work_area.rs (coded by a Claude cloud agent, reviewed here) decides the area (pure, 18 tests); native.cpp reads the X properties through Qt's own libxcb each time a banner is placed (shown, resized or its corner changed) and falls back to Qt's area when it can't.

Cause: with several monitors Qt 6.10.2's availableGeometry() under X11 is the whole monitor (it applies _NET_WORKAREA only with one), so every panel on the primary monitor was missed, not only one at an inner edge.

#1 is open. A never-mapped layer-shell surface doesn't answer it as the criterion suggests: its configure event gives only the usable width and height, so top and bottom together and not which edge the panel is at. Two ways not tried yet: Plasma's StrutManager on D-Bus (availableScreenRect, from memory), and on GNOME Mutter's _GTK_WORKAREAS, which the code already reads under XWayland. Shown under headless sway: 136 px from the edge on Wayland, 90 px under XWayland.

#2: the code and its tests are in; on Xorg's dummy driver with two monitors (1920x1080 primary, 2560x1440) and a dock with struts, Openbox, Xfwm 4.18 and Mutter 46 each gave 90 px. Open until it's looked at on real monitors.

#3: --banner-screen-test prints the gap and exits 1 when it's wrong. A Wayland client isn't told where its surface is, so one run can't compare both: --banner-screen-edge=<px> takes the distance read from the Wayland run. Open until that comparison is made on real monitors.

Known limits: a margin a window manager keeps without a dock is missed with several monitors, more than one X screen (:0.1) keeps Qt's area, and a panel that appears while a banner is up doesn't move it; all three as before.

Checked on a Claude cloud machine at 6214c597f (branch commit before the merge), 2026-12-27: 1214 desktop tests passed and 1 ignored, clippy clean with and without the test harness, QML and C++ lint clean, clang-tidy 14 of 14 files. Ten faults put in on purpose, in three builds, turned exactly the predicted tests red (4, 4 and 3), each at its compare.

Along with it: a harness run exits with the status its QML ended it with. main.rs passed it on for two flags and the load failure only, so a run the picture timer cut short exited 0 instead of 3. Read back in the same run: 0 for a good check, 1 for a broken file, 3 for a run cut short, 7 for a mode whose own file is broken; with the old condition put back, the run cut short gave 0.
<!-- SECTION:NOTES:END -->
