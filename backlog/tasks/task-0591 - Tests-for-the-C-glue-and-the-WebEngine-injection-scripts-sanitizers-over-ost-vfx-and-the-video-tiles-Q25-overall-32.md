---
id: TASK-0591
title: >-
  Tests for the C++ glue and the WebEngine injection scripts, sanitizers over
  ost-vfx and the video tiles (Q25 overall #32)
status: To Do
assignee: []
created_date: '2026-12-08T00:06:00Z'
labels:
  - testing
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Q25 audit overall pass #32 (TASK-0569 AC #17): few of desktop/src/*.cpp's extern C functions run in unit tests or the weekly sanitizer run (contrib/sanitizers.sh tests teams-cli and ost-desktop's bins, not ost-vfx or the offscreen video tile test), and the WebEngine scripts injected into Teams' pages (loop_host.js, loop_bridge.js, ppt_host.js, video_app_frame.js) have no tests.

Built so far: ppt_cameo_stream.js has desktop/tests/ppt_cameo_stream.test.mjs; TASK-0569 (c) made CI's startup guard (tools/perf/ci_guard.sh) fail on a crash or hang at exit and added tests for richtext.cpp's formatting commands; the fuzz workspace mirrors the main [patch.crates-io] so its lockfile has no RUSTSEC-flagged zvariant (TASK-0562); fuzzing runs in .github/workflows/fuzz.yml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 loop_host.js, loop_bridge.js, ppt_host.js and video_app_frame.js have node tests for the messages and origins they accept and refuse
- [ ] #2 contrib/sanitizers.sh also runs ost-vfx's tests and the offscreen --video-item-test under ASan/UBSan
- [ ] #3 richtext.cpp, webengine.cpp, videonode.cpp and clipedit.cpp's extern C functions each have at least one test that runs in CI, or a note says why one can't run without a display or device
- [ ] #4 CI runs fuzz/tests/replay.rs (the saved corpus) on every PR that touches a fuzzed parser
<!-- AC:END -->
