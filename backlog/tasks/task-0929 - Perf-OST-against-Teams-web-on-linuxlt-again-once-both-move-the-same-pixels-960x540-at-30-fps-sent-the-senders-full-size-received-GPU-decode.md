---
id: TASK-0929
title: >-
  Perf: OST against Teams web on linuxlt again once both move the same pixels
  (960x540 at 30 fps sent, the sender's full size received, GPU decode)
status: To Do
assignee: []
created_date: '2026-12-20T21:56:00Z'
updated_date: '2026-12-25T17:28:00Z'
labels:
  - perf
  - calls
  - video
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0867 compared OST with Teams web in Chrome on the same machine (linuxlt, 2026-12-20 21:44-21:53 UTC, the same two-stream call, the same clip through v4l2loopback): OST 13.5-13.6 % of a core against 56.2-59.3 %. But OST sent 640x360 at 15 fps and received 320x180 at 20 fps, where Teams web sent 960x540 at 30 and received 960x540 at 20, and per sent plus received megapixel a second Teams web was more efficient (2.2 % of a core against OST's 2.9 %). So OST's lower CPU there mostly reflects doing less work. Re-measure once both clients move the same pixels. Blocked on: #652 (the camera at 1280x720 30 fps; what it sends follows the bitrate, in steps of 1280x720, 960x540, 640x360, 480x270 and 320x180, with 720p needing about 1 Mbit/s at 30 fps: TASK-0921's bisect measured #652 sending 960x540 at 30 fps, the size Teams web sent in TASK-0867's run), TASK-0925 (the receive-side feedback a Teams web sender needs to send OST its full size) and #659 (received H.264 decoded on the GPU through VA-API, OpenH264 as fallback, as Chrome decodes). Same rig and runner as TASK-0867's last run (legs O1 T1 T2 O2; linuxlt's own camera driver unloaded; Teams web's getUserMedia not patched).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Run once #652, #659 and TASK-0925 are on main, on the same rig as TASK-0867's 2026-12-20 run: linuxlt QUIET, the clip through v4l2loopback, the same null-sink mic, Teams web in Chrome as the reference, legs O1 T1 T2 O2
- [ ] #2 Both sides' sent and received sizes, frame rates and bitrates from getStats next to each leg's CPU; OST sends at least what Teams web sends and receives the same sender's full size, or the leg says why not
- [ ] #3 CPU per sent megapixel a second and per sent plus received megapixel a second for both, OST's decoder (GPU or OpenH264) named; OST at or below Teams web per pixel, or what remains listed with its cause
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): all three open (live), blocked: #652 (692414f45) and #659 (6593810e1) are on main, TASK-0925 is still In Progress. The run (linuxlt QUIET, OST and Teams web in Chrome, two accounts, legs O1 T1 T2 O2) is about 60 min once 0925 is on main.
<!-- SECTION:NOTES:END -->
