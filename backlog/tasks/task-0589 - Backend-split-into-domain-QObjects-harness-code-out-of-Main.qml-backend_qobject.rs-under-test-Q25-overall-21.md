---
id: TASK-0589
title: >-
  Backend split into domain QObjects, harness code out of Main.qml,
  backend_qobject.rs under test (Q25 overall #21)
status: To Do
assignee: []
created_date: '2026-12-08T00:05:00Z'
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
- [ ] #3 Main.qml's remaining test-harness blocks and *ForTest helpers move to HarnessTimers.qml (or another harness-only file), so a release build instantiates none of them; startup time measured before and after
<!-- AC:END -->
