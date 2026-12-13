---
id: TASK-0726
title: >-
  Notification banners on the monitor Teams desktop uses with two monitors
  (issue #401)
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
updated_date: '2026-12-13T16:11:00Z'
labels:
  - parity
  - desktop
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #401 (pbjorklund): on Wayland with two monitors an OST banner appeared on a different monitor from the main window. Today OST does not choose a monitor on purpose (X11: its own window's screen, usually the primary; Wayland: the compositor picks the layer-shell output, native.cpp ost_banner_place). testpc2 has two displays (DISPLAY1 1600x900 primary, Intel; DISPLAY4 1920x1080 at x=1600, Virtual Display Driver), so Teams 26304 can be measured there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26304 measured on testpc2 with its main window on each monitor: which monitor its toasts use, and whether a showing toast moves when the window moves
- [x] #2 OST's banners use the same monitor on X11 and Wayland (the layer-shell output) and move, or stay, as Teams' do
- [x] #3 Checked live against Teams desktop with the main window on the second monitor
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on testpc2 (DISPLAY1 1600x900 primary; DISPLAY4 1920x1080 at x=1600), 2026-12-12 03:08, as OST Test 2: with its main window on the second monitor (1700,40) OST Test 3's reaction toasted at 1228,626 (372x136), the primary monitor's bottom-right corner; moving the window to the primary monitor while it showed left it there; the same with the window on the primary and moved to the second. Teams uses the primary monitor whatever the window does.
- OST: the banner goes to the primary screen (X11: before it's placed; Wayland: the layer surface's output, the QWindow's screen, set before it maps) and stays when the main window moves.
- Live, X11 (testpc2 WSLg, screens rdp-0 1600x900 primary and rdp-2 1920x1080 at x=1600; --banner-screen-test, build e52e869f): main window on rdp-2 at 1660,60, the banner on rdp-0 at 1228,674 (372x136); main window moved to rdp-0, the banner stayed on rdp-0 at the same place. (WSLg's work area doesn't leave the Windows taskbar out, so the banner sits 48 px lower than Teams' toast.)
- Wayland not checked live: no two-monitor desktop with a layer shell here (WSLg's compositor has none). AC #2 stays open for it.

- Wayland, live on linuxlt (KDE Plasma 6, KWin 6.6.6, LayerShellQt 6.6.4; outputs eDP-1 1920x1080 and HDMI-A-2 1423x800 extended for the check, HDMI-A-2 the primary, priority 1, and the mirrored layout restored after each run, 2026-12-12):
  - Qt's primaryScreen() was eDP-1 (Qt doesn't read KDE's output order), so the primary is now read from kde_output_order_v1. The layer surface is named that output (LayerShellQt 6.6 setScreen, not the active screen), and the banner window no longer has the main window as its transient parent. WAYLAND_DEBUG shows one get_layer_surface with HDMI-A-2's wl_output.
  - Main window on eDP-1, banner on HDMI-A-2, then the main window moved to HDMI-A-2: the banner stays. Main window on HDMI-A-2, then moved to eDP-1: the banner stays on HDMI-A-2.
  - An earlier run looked as if KWin moved the banner with the window. That was the test's own KWin script: KWin's scripting API lists a layer surface as a normal window of the app's class (with an empty caption), so sendClientToScreen moved it too. A minimal client (one layer surface on a named output, with and without an ordinary window, either scope) was placed where asked every time, and moved only when that script moved it.
  - The main window full screen on the primary covered the banner (LayerTop is below a full-screen window in KWin). Teams' behaviour over a full-screen window is still to measure (TASK-0726 follow-up).

- Full screen (2026-12-12): Teams 26334.1703.5459.7547 on testpc2 showed its toast above a borderless full-screen window on the primary monitor (Windows' notification state "busy"). On KDE the banner on the top layer was hidden under a full-screen window; it now goes on the overlay layer, and with OST's main window full screen on HDMI-A-2 the banner showed above it (linuxlt 11:51 UTC, disk cache off). On testpc2's WSLg an X11 banner stays under a Windows always-on-top full-screen window (WSLg can't stack an X11 window above one); native X11 stacking wasn't checked (OST as an X11 client under XWayland on linuxlt aborted at start).
- Re-checked with QML_DISABLE_DISK_CACHE=1 (a shared QML disk cache could load another build's QML): X11 on testpc2 (main window on the second monitor, the banner on the primary, staying when the window moved) and Wayland on linuxlt (both directions): the same results.
- Compositors without a primary output (Hyprland, Sway, ...): Qt's primaryScreen() there is only the first output announced, so the banner goes to the leftmost output (then the topmost); KDE: its primary; X11: RandR's primary. OST logs the output and the rule once ("banner output: DP-2 (leftmost output; LayerShellQt 6.6 calls: yes)"). Issue #401's reporter (Hyprland 0.56.2) saw the banner stay on DP-2 while the window moved with their own patch; not yet tried with this branch.
<!-- SECTION:NOTES:END -->
