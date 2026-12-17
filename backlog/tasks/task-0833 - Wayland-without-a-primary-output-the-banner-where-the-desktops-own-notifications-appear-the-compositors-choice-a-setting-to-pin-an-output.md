---
id: TASK-0833
title: >-
  Wayland without a primary output: the banner where the desktop's own
  notifications appear (the compositor's choice), a setting to pin an output
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-15T13:48:00Z'
updated_date: '2026-12-17T00:36:00Z'
labels:
  - desktop
  - notifications
  - wayland
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #401 follow-up (2026-12-15): on Hyprland 0.56.2 with two monitors the banner always went to the leftmost output (DP-2), which is that user's secondary screen, not where their Wayland notifications appear. OST matches Teams' toasts on Windows' primary monitor; on a compositor with no primary output the best stand-in is where the desktop's notifications show (mako, swaync and dunst leave the output unset, so the compositor picks, usually the focused output). native.cpp's desktop_primary_screen picks the leftmost there today.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a Wayland compositor without a primary output (no kde_output_order_v1), OST leaves the banner's output unset (LayerShellQt setWantsToBeOnActiveScreen, or ScreenFromCompositor before 6.6), so the compositor places it as its other notifications; a banner already showing stays put when the window moves
- [ ] #2 A setting pins the banner to a named output (default: the automatic choice); the log line names the output, or the compositor's choice, and the rule
- [ ] #3 KDE keeps its primary output and X11 RandR's primary; the leftmost output stays only where the compositor can't choose
- [ ] #4 Checked in the headless Hyprland and sway sandboxes (the focused output changed between two banners) and on KDE; --banner-screen-test reports the rule
- [ ] #5 The #401 reporter's notification daemon and its config are matched (asked on the issue)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. native.cpp: banner_screen() picks X11's primary, KDE's primary, else (no primary) the compositor's choice (LayerShellQt 6.6 setWantsToBeOnActiveScreen(true), before it ScreenFromCompositor), or the output pinned in Settings; leftmost only where LayerShellQt can't leave it unset. The "banner output:" log line names the output or the compositor's choice and the rule.
2. Settings ▸ Notifications ▸ Screen (only where the desktop has no primary output): Automatic, or an output by name (desktop.json bannerOutput).
3. backend.bannerOutput() / bannerHasPrimary(); --banner-screen-test=twice (two banners, the focused output changed between them from outside) logs the rule.
4. Live: headless Hyprland and sway sandboxes on linuxlt (focus moved between the banners; pinned output), KDE (primary kept).
<!-- SECTION:PLAN:END -->
