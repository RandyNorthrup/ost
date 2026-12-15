---
id: TASK-0818
title: >-
  QML unit tests stub the Rust backends with typed stand-ins made from the
  bridges
status: In Progress
assignee:
  - '@lint-debt-agent'
created_date: '2026-12-15T05:04:00Z'
updated_date: '2026-12-15T05:06:00Z'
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
- [x] #1 qmltestrunner gets a com.ost.desktop module whose types are stand-ins for every bridge object, made from desktop/src on each run
- [x] #2 Each stand-in has exactly the real type's properties, signals and methods, with the same names and parameter types; a test fails when they differ
- [x] #3 A test can set a stand-in's properties, emit its signals, see the calls made to it and choose what a method returns
- [x] #4 A QML test makes every stand-in
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. backend_qmltypes.py --mocks: a QML-only com.ost.desktop with a stand-in per bridge object, from the same parse as the lint description.
2. tools/ci/qml-tests.sh: make it in target/ each run and pass -import.
3. Tests: members and types equal the description (Python); a QML test makes every stand-in and uses each feature.
4. One existing test (join by code) moved to the stand-in; the testing guide updated.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Stand-ins made for all 14 bridge objects (7 backends, 7 item types); Qt's qml tool and qmltestrunner (laptop, Qt 6.11) load them all.
- test_qmllint.py: stand-in members equal the description's for every object, parameter and return types included; all QML tests pass (8 files) with the module on the import path.
- No drift: the stand-ins come from the same parse of desktop/src as the lint description, which CI's Build and test checks against the build's plugin.qmltypes (#408).
<!-- SECTION:NOTES:END -->
