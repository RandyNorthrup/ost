---
id: TASK-0842
title: 'Typed backend reads through a Backends singleton: measured, shelved'
status: To Do
assignee: []
created_date: '2026-12-15T18:35:00Z'
labels:
  - qml
  - lint
  - perf
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Experiment after #408/#621/#623 (TASK-0664's follow-up): could the files read the Rust backends typed (qmllint checking every member, qmlcachegen compiling the reads) through a QML singleton instead of Main.qml's ids (backend, chatBackend, …)? Three designs were built and measured against main on winpc (release + test-harness builds, the measurement-only --create-bench hook, binaries copied in under wslbuild.winpc). Each left something slower than main, and the payoff would have been lint coverage, not speed, so it is shelved.
<!-- SECTION:DESCRIPTION:END -->
