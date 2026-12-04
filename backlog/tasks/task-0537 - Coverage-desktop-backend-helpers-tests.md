---
id: TASK-0537
title: 'Coverage: desktop backend helpers tests'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T06:26:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: desktop/src (the backend's helper functions outside the QObject, ka_sandbox.rs, presenting.rs, room_remote.rs, work_location.rs, video_effects.rs, clip_frames.rs, launcher_badge.rs, rich_text.rs, teams_link.rs, settings_search.rs, timeline_cache.rs and the rest). Pure logic is moved out of Qt-thread code only where that keeps behaviour identical.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The desktop crate's pure logic (JSON shaping for QML, link handling, layouts, caches) is tested for behaviour and edge cases
- [ ] #2 The notes list what in desktop/src can only run with a Qt event loop, a device or a live account, and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure the desktop crate per line (cargo llvm-cov lcov on a build box) and rank the missed lines by function.
2. Test the pure helpers outside the Backend QObject (JSON for QML, settings readers, keys, paths) in new test files hooked with one #[path] mod per source file.
3. Drive the loopback servers (Cameo, video filters, Avatars) with a WebSocket client and the ModemManager objects over a peer-to-peer D-Bus socket pair; stand-in sandbox children for ka_sandbox.
4. Pull the pure decision out of room_remote::run_command (room_command_act, room_layouts) with identical behaviour.
5. Measure again; list what needs Qt, a device or a live account and propose whole-file exclusions.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Baseline (cargo llvm-cov lcov, testpc1, desktop bins): backend.rs 28,643 lines / 26,743 missed. Inside `impl qobject::Backend` (lines 15066-40599): 20,632 lines, all missed (the QObject's invokables run on the Qt thread with a live account). Outside it: 8,011 lines, 6,111 missed (5,980 before the impl, 131 in the free functions and tests after it).
- Most of the 6,111 outside are async network code (on_call_event 1,117, drive_place, enrich_calls, breakout_run_at, preheat_for_prejoin, odsp_ka_run, load_messages, room_incoming…) that takes a TeamsClient or queues onto the Qt thread; the teams-cli HTTPS harness is cfg(test) in teams-cli only, and that code runs on backend::runtime() worker threads, which the thread-local route doesn't reach.
<!-- SECTION:NOTES:END -->
