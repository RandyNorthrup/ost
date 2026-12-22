---
id: TASK-0970
title: >-
  Desktop: web views draw blank under WSLg's d3d12 driver (null texture); notice
  it and fall back by itself
status: To Do
assignee: []
created_date: '2026-12-22T04:46:00Z'
labels:
  - desktop
  - webengine
  - wsl
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on the test PCs (TASK-0936's notes, the calendar agent; confirmed by test-infra 2026-12-22). In WSLg with Mesa's d3d12 driver (GALLIUM_DRIVER=d3d12, or a Mesa that picks it by itself), every Qt WebEngine view in OST draws nothing: the page loads, runs and reports rendered, but the view stays the pane's colour. After each frame the log says "Failed to get native pixmap due to dma_buf acquisition failure. Backend texture is not a Vulkan texture. Compositor returned null texture".

Why (Qt WebEngine's source, src/core): RhiGpuInfo::determineGbmSupport() says yes for the D3D12 renderer (it only turns GBM off for NVIDIA, a forced QTWEBENGINE_FORCE_USE_GBM=0 or GLX), so Chromium renders into dma_buf native pixmaps. Under WSL there is no GBM device to export them (the GPU is /dev/dxg, not a DRM render node), and NativeSkiaOutputDeviceOpenGL::texture() can't fall back on an OpenGL context: it returns no texture, so the view is blank. llvmpipe works (the 0.6.x packages under WSLg's default Mesa 26 on Ubuntu 26.04 get llvmpipe). Release builds already accept --disable-gpu and --disable-gpu-compositing from QTWEBENGINE_CHROMIUM_FLAGS (RELEASE_CHROMIUM_FLAGS in desktop/src/main.rs), but a user has to know.

Built so far: nothing. Neither v0.6.0 nor main (2df99ca6e) looks for WSLg, d3d12 or this message (git grep GALLIUM, d3d12, FORCE_USE_GBM, "null texture": no hits in desktop/src or src). v0.6.0's AppImage bundles Qt 6.10.2 and Chromium 134 and takes the same Qt WebEngine path; its live result is in the notes once measured.

What OST should do, as a real WSLg user would need it: notice the case before the first web view and fall back by itself (the smallest setting that gives web views a picture while Qt Quick keeps the GPU; test-infra's 2026-12-22 measurement in the notes says which), and log one line saying so. A user's own QTWEBENGINE_CHROMIUM_FLAGS / QTWEBENGINE_FORCE_USE_GBM win.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under WSLg with GALLIUM_DRIVER=d3d12, OST's web views (the sign-in page, Loop, web apps) show their pages without any setting from the user, and the log has no "Compositor returned null texture"
- [ ] #2 The case is told apart before the first web view: only WSLg on d3d12 (or wherever GBM can't export) changes; llvmpipe, native Linux GPUs and NVIDIA keep what they have today
- [ ] #3 One log line says which fallback OST chose and why; a QTWEBENGINE_CHROMIUM_FLAGS or QTWEBENGINE_FORCE_USE_GBM the user set is kept and wins
- [ ] #4 Checked live on a test PC under d3d12 (a grab with the page's picture, measured) and under llvmpipe, with the release package (AppImage) as well as a harness build
- [ ] #5 docs/desktop.md's troubleshooting says what OST does under WSLg and how to override it
<!-- AC:END -->
