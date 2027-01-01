---
id: TASK-0970
title: >-
  Desktop: web views draw blank under WSLg's d3d12 driver (null texture); notice
  it and fall back by itself
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-22T04:46:00Z'
updated_date: '2026-12-28T05:04:00Z'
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

Built so far (#1214): before the first web view OST asks the graphics driver, in a process of its own, whether it can share pictures with Qt Quick, and adds --disable-gpu-compositing where it can't (Mesa's D3D12 under WSLg, a GPU on an X server without DRI3). Flags the person set win, one log line says what was found and done, and docs/desktop.md has a part "Web pages that stay blank". Seen live on testpc2 with a harness build: the sign-in page is drawn under D3D12 on Wayland and X11, and nothing changes under llvmpipe. Under D3D12 a start takes 0.4 to 0.7 s longer.

Still open: Loop and a web app under D3D12 (#1); the same look with an AppImage that has this code, "Save and restart" under D3D12, and D3D12 on an NVIDIA GPU, where nobody has measured whether the flag helps (#4). OST 0.6 doesn't ask the driver; the docs name the flag to set there.

What OST should do, as a real WSLg user would need it: notice the case before the first web view and fall back by itself (the smallest setting that gives web views a picture while Qt Quick keeps the GPU; test-infra's 2026-12-22 measurement in the notes says which), and log one line saying so. A user's own QTWEBENGINE_CHROMIUM_FLAGS / QTWEBENGINE_FORCE_USE_GBM win.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under WSLg with GALLIUM_DRIVER=d3d12, OST's web views (the sign-in page, Loop, web apps) show their pages without any setting from the user, and the log has no "Compositor returned null texture"
- [x] #2 The case is told apart before the first web view: only WSLg on d3d12 (or wherever GBM can't export) changes; llvmpipe, native Linux GPUs and NVIDIA keep what they have today
- [x] #3 One log line says which fallback OST chose and why; a QTWEBENGINE_CHROMIUM_FLAGS or QTWEBENGINE_FORCE_USE_GBM the user set is kept and wins
- [ ] #4 Checked live on a test PC under d3d12 (a grab with the page's picture, measured) and under llvmpipe, with the release package (AppImage) as well as a harness build
- [x] #5 docs/desktop.md's troubleshooting says what OST does under WSLg and how to override it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-22 (test-infra), measured on testpc1 (WSLg, Mesa 26.0.8, Intel UHD 630), 05:22–05:30 UTC: Microsoft's sign-in page with a fresh profile and no account, one window grab per variant (testinfra/wv936/run.sh and measure.py in the shared test folder; picture share = pixels differing from the grab's main colour, below OST's title bar). A Windows firewall dialog sat over the middle of every grab, so the shares include it; the null-texture count is the sure sign.
- Harness build of main's tree (Ubuntu's Qt 6.10.2): d3d12 31 % (blank page around the dialog), 6 null textures; llvmpipe 83 %, none; d3d12 + `QTWEBENGINE_CHROMIUM_FLAGS=--disable-gpu-compositing` 83 %, none, Qt Quick still on D3D12; d3d12 + `--disable-gpu` the same.
- d3d12 + `QTWEBENGINE_FORCE_USE_GBM=0`: Qt WebEngine falls back to Vulkan ("GBM is not supported ... Fallback to Vulkan rendering in Chromium") and OST crashes inside Mesa's libgallium. Not a fix.
- v0.6.0's AppImage (its own Qt 6.10.2, Chromium 134): d3d12 blank with 6 null textures, llvmpipe 83 %, d3d12 + --disable-gpu-compositing 83 %. So 0.6.0 has it too.
- OST's own title bar (native Qt Quick) under d3d12 with and without --disable-gpu-compositing: the same but for one pixel one level apart.
- So the likely fix is to add `--disable-gpu-compositing` (already in RELEASE_CHROMIUM_FLAGS) to QTWEBENGINE_CHROMIUM_FLAGS when Qt Quick's renderer is Mesa's D3D12 driver (WSLg) and the user set no flags of their own.
- The test PCs carry it in ~/.config/environment.d/90-wslg-d3d12.conf (testpc1 since 05:42 UTC).

2026-12-22 (the calendar agent, cal46, via the coordinator): OST on testpc1, harness from a6ce7cec9, the same Loop page each time, 2026-12-22 06:07–06:29 UTC. GALLIUM_DRIVER=d3d12: 20 "Compositor returned null texture" lines, each with "Failed to get native pixmap due to dma_buf acquisition failure" and "Backend texture is not a Vulkan texture"; the frame shows only the card's colour. GALLIUM_DRIVER=llvmpipe: none, all drawn. The page's text was complete both ways, so the page loads and only compositing fails. The null textures start in the agents' logs on 2026-12-17, the day the test PCs switched to d3d12.

Open question for the fix: can a real Linux desktop hit the same path, a driver that renders with GBM on but can't export a dma_buf (a GPU without a DRM render node, a sandbox that hides /dev/dri, some virtual GPUs)? If so, AC #2's "only WSLg on d3d12" is too narrow: OST should notice the failure itself (the first null texture, or a dma_buf export probe before the first web view) and fall back to --disable-gpu-compositing wherever it happens, not just under WSLg. Answer it from Qt WebEngine's source and one non-WSL case before building.

State check 2026-12-26 (shell, against origin/main babc5d5f7): no code on main (git grep d3d12, GALLIUM, null texture in desktop/src and src: none); "Built so far: nothing" above. To Do stays, nothing ticked. Missing: the open question (a non-WSL case) answered, then the fallback, its log line, the docs and the live checks.

In code since 2026-12-27 (criteria 1 to 3 and 5; 4 is the live look).

The open question: yes, a real Linux desktop can get there. Qt WebEngine takes GBM for granted with every driver but NVIDIA's (6.10.2 WebEngineContext::isGbmSupported, 6.140.1 RhiGpuInfo::determineGbmSupport) and never looks again. A GPU on an X server without DRI3 ends in the same null texture, and so does zink on a Vulkan driver without EXT_external_memory_dma_buf. Shown without WSL: Qt 6.10.2 on llvmpipe with --ignore-gpu-blocklist, under Xvfb (GLX) and weston (Wayland), drew blank, and with --disable-gpu-compositing it drew the page. So the check asks whether the driver can export; the name D3D12 is a shortcut.

What OST does:
- desktop/src/web_gpu.rs decides once per start, after a launch for a running OST was handed over and before the first other thread. web_gpu_probe.cpp asks the driver in a child process, 3 s at most for each platform Qt would try. A crash, a hang or no answer changes nothing.
- EGL is asked only with /dev/dxg there or without a render node the user can open. A native Wayland start with a GPU costs nothing. On llvmpipe the question took 26 to 37 ms.
- With GLX the X server is asked for its DRI3 device first; under WSL the renderer's name is read as well.
- Flags the person set win, an empty QTWEBENGINE_CHROMIUM_FLAGS too. OST's restarts and the programs it starts get the person's value back, not OST's.
- One log line, "web views' graphics: ...", says what was found and chosen.

Measured on testpc1 (kernel 6.18.58.1-microsoft-standard-WSL2, 2026-12-27): there is a /dev/dri/renderD128 under WSL, a vgem device, and the user could open it. So a render node alone proves nothing there, and /dev/dxg counts first.

For the live look (4), each with a harness build and the AppImage:
1. No Qt variables set (the test PCs set QTWEBENGINE_CHROMIUM_FLAGS in environment.d: take it out for the run), GALLIUM_DRIVER=d3d12, a fresh profile: the page is drawn, one log line with "added: D3D12", no null texture. Note its ms.
2. The same with QT_QPA_PLATFORM=xcb and with wayland.
3. GALLIUM_DRIVER=llvmpipe: "draws in software" or "can share", the page drawn.
4. Save and restart under D3D12: the same line again, not "is set".
5. QTWEBENGINE_CHROMIUM_FLAGS= (empty): "nothing changed". Blank is expected with Qt WebEngine 6.10.2. The packages carry 6.140.1, which can end OST there instead.
6. A PC whose GPU is NVIDIA's, under WSL: Qt WebEngine reads "NVIDIA" in D3D12's name and takes another way. Whether the flag helps there isn't known.

2026-12-28 (shell), live on testpc2 (WSLg, Mesa 26.0.8, Intel UHD 630; slot s0970c, 2026-12-27 23:58 to 2026-12-28 00:08 UTC): the sign-in page with fresh profiles and no account, one window grab per start, each looked at. "Drawn" also means a render process ran and the log had no null texture.
- Before, v0.6.9's AppImage under D3D12 with QTWEBENGINE_CHROMIUM_FLAGS taken out: blank (picture share 0 %), 5 "Compositor returned null texture". With the PC's own environment.d flag: drawn (67 %).
- After, a harness build of this task's code, no Qt flags set. D3D12 on Wayland: drawn (67 %), "--disable-gpu-compositing added: D3D12 (Intel(R) UHD Graphics 630) can't share pictures with Qt Quick", 425 ms. D3D12 on X11 (xcb): the same line, drawn, 512 ms.
- After, llvmpipe: drawn, "nothing changed", 81 ms. With GALLIUM_DRIVER not set Mesa took llvmpipe there too: drawn, "nothing changed", 145 ms.
- First start after "wsl --shutdown", three times under D3D12: the question took 621, 630 and 737 ms, no null texture (no grab). Windows wasn't restarted, so its file cache may have been warm. Under 1.5 s, so the answer isn't kept between starts.

Of the live look (4) that leaves: the AppImage with this code in it, steps 4 to 6, and Loop or a web app instead of the sign-in page.

Every start of OST asks the driver again, a second one in the same session too (425 ms above). If that is felt to be too slow, the cheap next step is to keep the answer for the session.

2026-12-28 (shell): merged with #1214. Ticked #2 (a test goes through the drivers one by one, NVIDIA's own and a native GPU among them; llvmpipe was left alone in the live look too), #3 (tests, and the line in the live look's log) and #5. #1 stays open for Loop and the web apps, #4 for the package.
<!-- SECTION:NOTES:END -->
