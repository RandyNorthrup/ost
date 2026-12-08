---
id: TASK-0589
title: >-
  Backend split into domain QObjects, harness code out of Main.qml,
  backend_qobject.rs under test (Q25 overall #21)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-08T00:05:00Z'
updated_date: '2026-12-08T15:08:00Z'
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
- [ ] #1 Backend is split into domain QObjects (account, chat, calling, calendar, files, settings, app host) or a written plan says which parts move first and why, with a measured QML rebuild time before and after
- [ ] #2 Logic in backend_qobject.rs that isn't Qt glue moves into functions with unit tests, and backend_qobject.rs leaves COVERAGE_IGNORE or the coverage doc says which parts stay excluded and why
- [x] #3 Main.qml's remaining test-harness blocks and *ForTest helpers move to HarnessTimers.qml (or another harness-only file), so a release build instantiates none of them; startup time measured before and after
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC #3 (PR #309): Main.qml's remaining harness blocks (73 objects), *ForTest helpers and k* aliases moved to HarnessTimers.qml and a new harness-only HarnessTests.qml; main_qml_harness.test.mjs guards it; CI's release check looks for the harness files. Release builds create none of them.
- Startup (linuxlt, release+harness, ost_bench --suite chats, 5 cold + 5 warm, alternating): cold chat list 1858 → 1844 ms, cold interactive 1908 → 1910 ms, warm chat list 1112 → 1097 ms, warm interactive 1178 → 1163 ms (noise); Main.qml created 170–200 ms sooner (qml_ready cold 1508 → 1310, warm 851 → 680 ms); QML objects at idle 18,251 → 18,171.
<!-- SECTION:NOTES:END -->
