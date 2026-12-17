---
id: TASK-0860
title: 'OST''s opaque windows commit an alpha channel: ask for an opaque surface format'
status: To Do
assignee: []
created_date: '2026-12-17T04:16:00Z'
updated_date: '2026-12-17T04:17:00Z'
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
- [ ] #1 OST's main window and its other opaque windows (chat, channel, call, meeting, app windows) commit a surface without alpha: the scan's window grab reads alphaBufferSize 0 on Wayland (KDE and sway), and X11 is unchanged
- [ ] #2 The five see-through overlays (window_opacity.test.mjs SEE_THROUGH) keep an alpha channel and still show what's behind them where they draw nothing
- [ ] #3 desktop/tests/window_opacity.test.mjs (or a harness check) fails when an opaque window's format has alpha again
- [ ] #4 The translucency sweep's alpha pipe check (translucency-sweep.sh, fixture-alpha) expects what the window allows: no alpha below 255 on an opaque window, and still finds the patch's 0.5 where the window has an alpha channel
<!-- AC:END -->
