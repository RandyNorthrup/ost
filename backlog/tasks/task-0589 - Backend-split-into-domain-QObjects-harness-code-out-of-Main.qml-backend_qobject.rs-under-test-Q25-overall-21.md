---
id: TASK-0589
title: >-
  Backend split into domain QObjects, harness code out of Main.qml,
  backend_qobject.rs under test (Q25 overall #21)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-08T00:05:00Z'
updated_date: '2026-12-09T10:52:00Z'
labels:
  - maintainability
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Q25 audit overall pass #21 (TASK-0569 AC #17): one cxx-qt Backend QObject (backend.rs + backend_qobject.rs, about 44,800 lines) carries every property, invokable and signal, so any change to it regenerates plugin.qmltypes and recompiles all QML; backend_qobject.rs is left out of the coverage measure (coverage.yml COVERAGE_IGNORE) and has no unit tests; Main.qml still declares test-harness Timer/Connections/Loader blocks and *ForTest helpers that release builds instantiate.

Built so far: HarnessTimers.qml holds most harness timers and is compiled only into test-harness builds (desktop/build.rs, Main.qml createHarnessTimers); coverage's exclusions and their reasons are listed in docs/testing/coverage.md (TASK-0529); some logic already moved out of backend_qobject.rs into tested modules (TASK-0536).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Backend is split into domain QObjects (account, chat, calling, calendar, files, settings, app host) or a written plan says which parts move first and why, with a measured QML rebuild time before and after
- [x] #2 Logic in backend_qobject.rs that isn't Qt glue moves into functions with unit tests, and backend_qobject.rs leaves COVERAGE_IGNORE or the coverage doc says which parts stay excluded and why
- [x] #3 Main.qml's remaining test-harness blocks and *ForTest helpers move to HarnessTimers.qml (or another harness-only file), so a release build instantiates none of them; startup time measured before and after
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Baseline: QML rebuild after a one-property Backend change (testpc2, debug harness, -j 6), startup and idle RAM (docs/perf/benchmarks.md).
2. AC #3 (PR #309): Main.qml harness blocks and *ForTest helpers into harness-only QML; startup before/after.
3. AC #1: design note docs/desktop-backend.md; one domain QObject per PR (calendar, settings, files, app host, chat, calling; account stays on Backend as the core), each reached by its own QML id (no per-binding hop), slots in backend_domain.rs for cross-domain calls.
4. AC #2: each domain PR moves its non-glue logic into backend_<domain>_logic.rs with unit tests; the glue files are listed in COVERAGE_IGNORE with reasons in docs/testing/coverage.md; backend_qobject.rs leaves the list once empty.
5. Rebuild time: measured after the calendar move (4% less); qmlcachegen is ~60% of the build script and independent of the backend, so a build PR skips it when no QML changed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC #3 (PR #309): Main.qml's remaining harness blocks (73 objects), *ForTest helpers and k* aliases moved to HarnessTimers.qml and a new harness-only HarnessTests.qml; main_qml_harness.test.mjs guards it; CI's release check looks for the harness files. Release builds create none of them.
- Startup (linuxlt, release+harness, ost_bench --suite chats, 5 cold + 5 warm, alternating): cold chat list 1858 → 1844 ms, cold interactive 1908 → 1910 ms, warm chat list 1112 → 1097 ms, warm interactive 1178 → 1163 ms (noise); Main.qml created 170–200 ms sooner (qml_ready cold 1508 → 1310, warm 851 → 680 ms); QML objects at idle 18,251 → 18,171.

- Calendar domain (PR 2/n): CalendarBackend (calendarBackend) with the calendar's 6 properties, 7 invokables and 1 signal; slots for cross-domain calls (backend_domain.rs); calendar logic tested in backend_calendar_logic.rs.
- Rebuild after a one-property change (testpc2, debug harness, -j 6, median of 3): before (Backend) 396 s whole, 284.5 s build script, 111.3 s rustc; after (CalendarBackend) 380 s, 271.8 s, 104.8 s. qmlcachegen is 169–187 s of the build script (741 runs, sequential).

- Build (PR #311): qt-build-utils vendored with its QML step changed: one qmlcachegen check, outputs kept when a fingerprint of qmlcachegen's inputs is unchanged, compiled on NUM_JOBS threads otherwise. One-property change to Backend, testpc2 debug harness -j 6, median of 3: 396 s → 240 s whole (−39%), build script 284.5 → 125.2 s.

- Settings domain: SettingsBackend (settingsBackend): settings, policies shown with them, theme, read receipts, translation and Editor settings, the update check; 546 QML references; logic (what a change touches, how it shows before the service answers) in backend_settings_logic.rs with tests.

- Files domain: FilesBackend (filesBackend): OneDrive, channel files, downloads and Save as, opening files; logic in backend_files_logic.rs with tests.

- App host domain: AppHostBackend (appHostBackend): TeamsJS and Loop hosts, media gate, Store, apps' details and permissions, tabs; moved as is (no check changes).

- Chat domain, first parts: ChatBackend (chatBackend): search and people (suggestions, results page, find in chat, people pickers, Go to, contacts), then activity and message reminders.

- Chat (search, people, activity, reminders) and Calling parts 1-2 (devices and media; the call's 107 properties) on one PR. Live on linuxlt (OST Test 3, no camera): perf suite incl. echo-bot call (call_connect 3.4 s), calendar windows, settings, Planner window, `--test-call-test` (connecting → connected through callBackend.callState), quick views. A check that every `backend.X`/`<domain>Backend.X` in QML resolves found the e2ee names (cxx-qt spells call_e2ee callE2Ee) and 22 calls that never resolved on main either (TASK-0595).

- Calling, third part (the call engine): 154 invokables, 25 signals and callsJson move to CallBackend with their state (CallRust) and helpers; backend.rs's call handlers and the impl files call_waiting.rs, presenting.rs, content_share.rs, other_device.rs, room_remote.rs and better_together.rs take CallBackend's thread. Calling reads the core through core_* functions (backend.rs) and writes to the chat side only with with_core; share_action/share_done went to FilesBackend, the clip recorder's file calls stay on Backend.

- Chat, the rest: the chat list and its sections, the open chat's messages, compose and drafts, scheduled messages, chat/channel/thread windows, channels and teams, communities, custom emoji, link previews, message clips and Trouter's chat pushes move to ChatBackend (122 invokables, 16 signals, 38 properties, ChatRust). Backend keeps the account and the app's shell (docs/desktop-backend.md); the core hands the chat list and pushes to CHAT, chat reads the account through core_* and writes to it with with_core.

- Wrap-up: the chat list's and spatial audio's decisions in tested functions (backend_chat_logic.rs, backend_calling_logic.rs); backend_qobject.rs (the account and app shell, ~5,100 lines) stays in COVERAGE_IGNORE with its reason in docs/testing/coverage.md.
- Performance (docs/perf/benchmarks.md, 'The Backend split'): the split alone cost 10-33 ms of cold start and 10-15 MB of idle code pages against the pre-split build. Release builds now link with one codegen unit and an Intel PT-profiled function order (desktop/link-order.txt.gz, lld --symbol-ordering-file, probed in build.rs). Rotated on linuxlt against the pre-split build: cold chat list 1846 vs 1974 ms (-128 ms, every round), idle 254/226 vs 278/249 MB median (lower in 3 of 4 pairs, level in 1).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The desktop backend is split into domain QObjects: calendarBackend, settingsBackend, filesBackend, appHostBackend, chatBackend and callBackend, with Backend keeping the account and the app's shell (docs/desktop-backend.md). Harness code is out of Main.qml; a one-property change rebuilds in 240 s instead of 396 s (qmlcachegen runs only when QML changes). Each domain's non-glue decisions are in tested backend_<domain>_logic.rs files; the glue files and why they stay out of the coverage figure are in docs/testing/coverage.md. A test checks every backend member QML uses resolves. Release builds use one codegen unit and a profiled function order, so the split ships faster to start (-128 ms cold) and lower at idle than the pre-split build.
<!-- SECTION:FINAL_SUMMARY:END -->
