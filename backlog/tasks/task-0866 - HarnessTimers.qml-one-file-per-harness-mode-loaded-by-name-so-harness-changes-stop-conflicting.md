---
id: TASK-0866
title: >-
  HarnessTimers.qml: one file per harness mode, loaded by name, so harness
  changes stop conflicting
status: To Do
assignee: []
created_date: '2026-12-17T10:43:00Z'
labels:
  - harness
  - test
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/qml/HarnessTimers.qml is the second-biggest merge-conflict hotspot after CHANGELOG.md's Unreleased section (2026-12-17, coordinator): every harness mode (--*-test, --cal-*, --webauthn-*...) adds its Timer and state to the same file, usually at the same spot. On main it's 22,803 lines holding 480 Timers, and 97 commits touched it in the week to 2026-12-17. Main.qml creates it whole (createHarness("HarnessTimers.qml"), only in test-harness builds and not for a --perf-* only run) in Main.qml's own context, so its blocks use the window's ids, properties and functions.

Built so far: the harness already lives outside Main.qml (TASK-0589), split into HarnessTimers.qml (the --*-test runs' timers), HarnessTests.qml (the QtTest-driven checks' loaders) and HarnessScript.qml; desktop/build.rs lists them for test-harness builds only, and desktop/tests/main_qml_harness.test.mjs keeps harness blocks out of Main.qml. Nothing splits HarnessTimers.qml by mode yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each harness mode's timers, connections and state live in a file of their own (for example desktop/qml/harness/<mode>.qml), and adding a mode adds a file instead of editing a shared one
- [ ] #2 Main.qml (or one small loader) creates only the files whose launch flags the run has, by name, still in Main.qml's context so the blocks keep seeing the window's ids, properties and functions; a run with no harness flag creates none
- [ ] #3 Release builds still contain none of the harness files (desktop/build.rs, the release-build check in CI), and the harness files' list needs no hand-kept registry that every mode edits (or one line per mode at most)
- [ ] #4 Every existing harness mode works as before: the CI runs that use the harness (Build and test's offscreen checks, the QML tests) pass, and a sample of live harness runs (a calendar, a WebAuthn and a call mode) behave the same before and after
- [ ] #5 qmllint covers the new files with no new findings over the baseline, and docs/desktop.md's Test harness section says where a new mode goes
<!-- AC:END -->
