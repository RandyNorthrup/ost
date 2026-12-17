---
id: TASK-0874
title: >-
  Flaky test: a chat-service gate hold carried over to another test's server on
  a reused port
status: In Progress
assignee: []
created_date: '2026-12-17T15:20:00Z'
labels:
  - tests
  - flaky
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
api::files::net_tests::a_channels_file_goes_to_the_channels_folder failed now and then in CI. The chat-service gate (TASK-0728) is keyed by host, and in tests by the test server's address. A test that trips a throttle leaves a hold of up to 144 s on its server's address. When that server drops and a later test's MockServer gets the same loopback port, the later test's chat requests wait behind the old hold and time out. #694's forget_test_server clears a dropped server's gates, but a test that never drops its server, or a server that drops after the port is handed out again, still leaks. Keying each gate by the test route's own id as well makes the gate belong to one test server, whatever port it gets.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A chat-service gate held for one test server is not seen by a later test server on the same address
- [ ] #2 A 200-iteration loop of the api:: tests on GitHub fails no more often with the fix than without it, and never in the channel upload test
<!-- AC:END -->
