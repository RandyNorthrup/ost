---
id: TASK-0537
title: 'Coverage: desktop backend helpers tests'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-05T05:05:00Z'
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
- [x] #1 The desktop crate's pure logic (JSON shaping for QML, link handling, layouts, caches) is tested for behaviour and edge cases
- [x] #2 The notes list what in desktop/src can only run with a Qt event loop, a device or a live account, and why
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

- Tests added (new *_tests.rs files, one #[path] mod hook per source file): backend helpers (notify prefs and sounds, event/stream JSON, premium marks, profile card answers, personal settings, ringtone/forwarding/call group/delegation changes, editor/regional/translation settings, chat and window keys, call event ids, src swaps, giphy stand-ins, presences, clip messages, NextPost, app load backoff, shown translations, office files, i18n hook, Teams link queue, download placing, cache paths, feedback details, web storage, interpreter JSON); open_timing; mem_trim; the Cameo, video filter and Avatars WebSocket servers end to end; ka_sandbox's host side with sh stand-in children; teams_link to_json and bad ids; tray; launcher badge; room BLE (BlueZ data, adapters, kept rooms and phones, beacon); room mode (licence, QR link, decide); work location mode and banners; main.rs start-up helpers; hfp_calls' ModemManager objects over a peer-to-peer zbus socket pair (zbus dev-dependency with the p2p feature).
- Refactor: room_remote::run_command's checks pulled out as room_command_act (and room_layouts), behaviour identical, tested.
- Verified: 272 of 273 desktop tests passed on linuxlt before the zbus 6 rebase (the one failure was a wrong expectation, fixed). Not re-run after porting the D-Bus tests to zbus 6 (the coordinator stopped new builds); a ghbuild clippy run checks they compile.
- Needs Qt, a device or a live account (not unit-testable): the Backend QObject impl (20,632 lines), content_share.rs, other_device.rs, presenting.rs' impl, video_item.rs, camera_feed.rs, clip_mask.rs, window_tool.rs, key_typer.rs, lock_watch.rs (logind), and most of room_remote, better_together, hfp_calls, room_ble, work_location and notify_bus (system/session bus, BlueZ, NetworkManager, live services).

- Folded into PR #244 with TASK-0536 (one PR for both, per the coordinator). Fixes there: zbus 6 hands org.freedesktop.DBus.Error.* replies back as zbus::Error::FDO, so the hfp_calls bus tests read both kinds. CodeQL: the room QR test's salt is now made at run time. All 280 desktop tests pass in CI.
- backend.rs after #234 moved the `impl qobject::Backend` block into backend_qobject.rs (Coverage run 47480550148):
  - backend_qobject.rs (the impl block): 23,005 lines, all missed. It is left out (#234).
  - backend.rs (outside the impl): 9,028 lines, 6,321 missed (30.0%). Most of what's missed is async network code that takes a TeamsClient on backend::runtime() worker threads or queues onto the Qt thread (on_call_event, drive_place, enrich_calls, breakout_run_at, preheat_for_prejoin, odsp_ka_run, load_messages, room_incoming...).
- Left out in this PR (COVERAGE_IGNORE, listed with reasons in docs/testing/coverage.md), 532 lines, none covered:
  - video_item.rs, 190: a scene-graph QML item; needs a GPU window.
  - camera_feed.rs, 133: a real camera.
  - clip_mask.rs, 124: the camera video sink and the scene graph.
  - lock_watch.rs, 38: logind on the system bus.
  - window_tool.rs, 27: the compositor, through Qt's native window.
  - key_typer.rs, 20: Qt key events into its own window.
- Desktop per file, missed/total lines, before -> after:
  - room_remote 881/934 -> 789/948
  - hfp_calls 509/547 -> 376/547
  - main 326/538 -> 308/548
  - room_ble 323/400 -> 245/400
  - ka_sandbox 279/1064 -> 237/1064
  - video_effects 269/587 -> 173/587
  - work_location 217/276 -> 200/273
  - launcher_badge 162/272 -> 117/272
  - notify_bus 139/219 -> 126/220
  - avatars 89/201 -> 26/201
  - tray 39/163 -> 19/166
  - teams_link 36/518 -> 2/518
  - Unchanged: content_share 878/878, presenting 504/683, better_together 475/491, call_waiting 579/670, clip_frames 196/395, rich_text 86/259.
- Still low, but kept in the measurement:
  - content_share, presenting, call_waiting and other_device: Qt-thread code against live services (Whiteboard, PowerPoint Live, the call store).
  - better_together and room_ble: Bluetooth (BlueZ). The parsing and kept-state parts are tested.
  - room_remote and hfp_calls: live room and PipeWire gateway sessions.
  - notify_bus: the session bus's notification server.
  - These are candidates for more tests (JSON shaping) or a later split into their own files, as #234 did for the QObject.
- Overall, Coverage run 47480550148: 87.93% of lines with the listed files left out (19,498 of 161,527 missed), 75.28% with nothing left out (47,717 of 193,015 missed). COVERAGE_FLOOR raised to 87.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Desktop helper tests, folded into PR #244 with TASK-0536.

- Tested: the backend helpers outside the QObject; the Cameo, video-filter and Avatars WebSocket servers; ka_sandbox's host side; teams_link; tray; launcher badge; room BLE, room mode and work location; main.rs start-up helpers; hfp_calls' ModemManager objects over peer-to-peer zbus. room_remote's command checks are pulled out as room_command_act, with identical behaviour.
- Six Qt-item, camera and logind files (532 lines) are left out in COVERAGE_IGNORE, each with its reason in docs/testing/coverage.md.
- backend.rs outside the moved impl: 9,028 lines, 6,321 missed. backend_qobject.rs: 23,005 lines, left out (#234).
- Still low but measured: content_share, presenting, call_waiting, better_together, room_remote, hfp_calls, notify_bus. They need live services, Bluetooth or session buses; the notes give details.
<!-- SECTION:FINAL_SUMMARY:END -->
