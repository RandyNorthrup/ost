---
id: TASK-1421
title: >-
  Tests: a private bus counts as up only once it takes connections, not once its
  socket's file is there
status: In Progress
assignee:
  - '@tests-agent'
created_date: '2026-12-31T03:23:00Z'
labels:
  - testing
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A Coverage run failed with "a connection to the private bus: ConnectionRefused" in global_shortcuts_fixture_tests.rs (run 52880492502, main at 38fd793e62). The fixture waits for its dbus-daemon until the socket's file exists. The daemon makes that file (bind) before it listens, so whoever connects in between is refused. A race in the tests' fixture, not in OST. The desktop app's bus fixture, tools/coverage/fixtures.sh and the two mocks' own tests wait the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every private bus the tests and tools/coverage start counts as up only once a connection to it succeeds; no fixed sleep and no second try of a test
- [ ] #2 With a dbus-daemon that listens late the fixtures' tests pass; with the old wait they fail with ConnectionRefused
- [ ] #3 The fixtures' tests pass many times in a row under load
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One helper in src/test_support.rs that says whether a bus takes connections at a socket, used by both Rust fixtures; its own test binds first and listens later.
2. The same question in fixtures.sh and in the two mocks' own tests.
3. A stand-in for dbus-daemon that listens 1.5 s after it has made its socket: every fixture with the old wait and with the new one.
4. The fixtures' tests many times under load.
<!-- SECTION:PLAN:END -->
