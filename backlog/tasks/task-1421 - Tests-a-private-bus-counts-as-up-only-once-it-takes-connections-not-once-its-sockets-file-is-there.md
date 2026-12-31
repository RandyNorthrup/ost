---
id: TASK-1421
title: >-
  Tests: a private bus counts as up only once it takes connections, not once its
  socket's file is there
status: Done
assignee:
  - '@tests-agent'
created_date: '2026-12-31T03:23:00Z'
updated_date: '2026-12-31T04:38:00Z'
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
- [x] #1 Every private bus the tests and tools/coverage start counts as up only once a connection to it succeeds; no fixed sleep and no second try of a test
- [x] #2 With a dbus-daemon that listens late the fixtures' tests pass; with the old wait they fail with ConnectionRefused
- [x] #3 The fixtures' tests pass many times in a row under load
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One helper in src/test_support.rs that says whether a bus takes connections at a socket, used by both Rust fixtures; its own test binds first and listens later.
2. The same question in fixtures.sh and in the two mocks' own tests.
3. A stand-in for dbus-daemon that listens 1.5 s after it has made its socket: every fixture with the old wait and with the new one.
4. The fixtures' tests many times under load.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests and their tools only, 31 December 2026.
- #1: test_support::bus_listens asks for a connection to the bus's socket. Both Rust fixtures wait for that (src/calling/global_shortcuts_fixture_tests.rs, desktop/src/message_bus_fixture_tests.rs), and fixtures.sh, test_mock_portal.py and test_mock_secret_service.py ask the same. The time each waits at most is as before. desktop/packaging/stand_in_bus.py gives its socket its name only once it listens and needed nothing.
- #2: with the real dbus-daemon made to listen 1.5 s after it has made its socket, all 28 engine tests and 8 desktop tests on a private bus pass. With the old wait, 26 and 5 of them fail: 25 of the engine's with this task's message, and the new test a_bus_is_up_once_it_listens_not_once_its_socket_is_there. The two mocks' own tests and fixtures.sh pass with the new wait and fail with the old one, on a refused connection.
- #3: 25 times in a row beside two busy loops a core, the 36 tests and the two mocks' own tests: none failed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The tests that start a message bus of their own wait until it takes connections. Before, they waited for its socket's file, which is there a moment earlier, and one that connected in between failed.
<!-- SECTION:FINAL_SUMMARY:END -->
