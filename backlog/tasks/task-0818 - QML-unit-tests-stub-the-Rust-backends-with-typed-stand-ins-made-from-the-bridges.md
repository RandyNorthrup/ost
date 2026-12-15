---
id: TASK-0818
title: >-
  QML unit tests stub the Rust backends with typed stand-ins made from the
  bridges
status: To Do
assignee: []
created_date: '2026-12-15T05:04:00Z'
labels:
  - qml
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The QML unit tests stand in for the Rust backends (backend, chatBackend, …) with plain QtObjects that name a few members by hand. That works only while the files read the backends untyped: a typed read (a ChatBackend property, or the Backends singleton TASK-0664's follow-up proposes) can't take a QtObject, and qmltestrunner can't load the real com.ost.desktop module. Give the tests a QML-only com.ost.desktop with a stand-in for each bridge object, made from the same Rust as the lint's type description (tools/lint/backend_qmltypes.py, #408), so a stand-in can't have a member the real type lacks or miss one it has.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 qmltestrunner gets a com.ost.desktop module whose types are stand-ins for every bridge object, made from desktop/src on each run
- [ ] #2 Each stand-in has exactly the real type's properties, signals and methods, with the same names and parameter types; a test fails when they differ
- [ ] #3 A test can set a stand-in's properties, emit its signals, see the calls made to it and choose what a method returns
- [ ] #4 A QML test makes every stand-in
<!-- AC:END -->
