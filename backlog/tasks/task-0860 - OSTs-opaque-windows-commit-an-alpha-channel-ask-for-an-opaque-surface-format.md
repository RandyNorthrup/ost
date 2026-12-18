---
id: TASK-0860
title: 'OST''s opaque windows commit an alpha channel: ask for an opaque surface format'
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-17T04:16:00Z'
updated_date: '2026-12-18T15:16:00Z'
labels:
  - overlap
  - translucency
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The overlap scan's window grab (test-infra, 2026-12-17, linuxlt KDE Wayland, Mesa, OpenGL) reads the main window's surface format. It is alphaBufferSize 8 (hasAlpha true), although OST asks for none (requestedAlphaBufferSize -1, QQuickWindow::hasDefaultAlphaBuffer false). It is the same in Light, Dark and HC at scale 1, 1.25, 1.5 and 2. Qt Wayland's EGL config gives the window an ARGB8888 buffer by default.

Randy's MacBook Air runs neodesk-comp (Smithay 0.7). The field agent found it ignores opaque regions on rounded windows and blends any ARGB surface over the wallpaper. So every pixel OST draws below alpha 255 would show the desktop through.

Today no state does that. In about 900 scans (every list scrolled, mid-flick and pulled past its ends, 11 popups, panes and dialogs at rest and while opening and closing, and app banners), no frame pixel was below alpha 255 except the sweep's own test patch. KDE's own screenshots showed nothing through either. But any item that writes alpha would: a ShaderEffect or MultiEffect without blending, a layer, or a video or web texture drawn as an opaque node. Teams' windows are opaque.

Built so far: every window's colour is opaque except 5 overlays (desktop/tests/window_opacity.test.mjs). AnnotationOverlay, CallMonitorSuggestion, NotificationBanners, ShareBorder and SharingControlBar need their alpha. Nothing requests an alpha buffer today.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST's main window and its other opaque windows (chat, channel, call, meeting, app windows) commit a surface without alpha: the scan's window grab reads alphaBufferSize 0 on Wayland (KDE and sway), and X11 is unchanged
- [x] #2 The five see-through overlays (window_opacity.test.mjs SEE_THROUGH) keep an alpha channel and still show what's behind them where they draw nothing
- [x] #3 desktop/tests/window_opacity.test.mjs (or a harness check) fails when an opaque window's format has alpha again
- [x] #4 The translucency sweep's alpha pipe check (translucency-sweep.sh, fixture-alpha) expects what the window allows: no alpha below 255 on an opaque window, and still finds the patch's 0.5 where the window has an alpha channel
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built in #702 (merged 2026-12-17 16:43 UTC). The default surface format asks for no alpha (ost_opaque_surfaces, before QGuiApplication). On Wayland, Qt 6.10 still forced alpha 8 wherever its own decorations were possible (qwaylandeglwindow.cpp), so wayland_decorations.h asks the compositor as Qt asks (a toplevel of its own, xdg-decoration's unset_mode, first commit, the configure). Only a server-side answer turns Qt's decorations off. It never asks over an inherited WAYLAND_SOCKET.
- Live (linuxlt, 2026-12-17; test-infra's window-alpha scan). KDE Wayland: main alpha 8 (fixture below 16000 / min 128) -> branch alpha 0 (below 0 / min 255). sway sandbox: 8 (64000 / 128) -> 0 (0 / 255). X11: 0 both. On the negotiating probe, KWin and sway answered unset_mode with configure(2). The banner kept alpha 8 with its transparent corners. Headless labwc set to client answers 1, so Qt keeps its decorations there.
- AC #1: the main window was scanned live; the other opaque windows are opaque by construction (the same default format, opaque colours), guarded by opaque_surfaces.test.mjs. AC #4: the sweep's pipe check (translucency-sweep.sh) expects the alpha patch only where the window's format has alpha.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's opaque windows commit no alpha channel; only the five see-through overlays ask for one (#702).

- native.cpp ost_opaque_surfaces(): the default QSurfaceFormat with alphaBufferSize 0 before the application exists; on Wayland, QT_WAYLAND_DISABLE_WINDOWDECORATION=1 only where the compositor picks server-side decorations, asked as Qt asks (wayland_decorations.h, Qt-free), never over an inherited WAYLAND_SOCKET or a value the user set.
- backend.windowAlphaBits and --surface-format-test read a window's committed format.

Tests: opaque_surfaces.test.mjs (the default format set before the application; only the five overlays have see-through colours; the probe asks with unset_mode, turns decorations off on a server-side answer only, skips an inherited socket).

Live: KDE Wayland and sway went from alpha 8 to 0 (the alpha fixture leaks nothing); X11 unchanged; the overlays keep alpha 8. Open question for neodesk-comp (Randy's MacBook): if it lacks xdg-decoration, Qt keeps its decorations and alpha 8 there.
<!-- SECTION:FINAL_SUMMARY:END -->
