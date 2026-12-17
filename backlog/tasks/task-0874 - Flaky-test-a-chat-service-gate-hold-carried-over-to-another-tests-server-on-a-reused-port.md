---
id: TASK-0874
title: >-
  Flaky test: a chat-service gate hold carried over to another test's server on
  a reused port
status: Done
assignee: []
created_date: '2026-12-17T15:20:00Z'
updated_date: '2026-12-17T16:13:00Z'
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
- [x] #1 A chat-service gate held for one test server is not seen by a later test server on the same address
- [x] #2 The leftover-hold condition, forced deterministically on the commit before #694's forget_test_server, on main without this fix and on this fix, fails the channel files test where a gate can be shared and passes with the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Forced repro (Flake repro run 50094818471, one job, three commits in turn; scratch patch: MockServer::start told a port, two scratch tests running a_channels_file_goes_to_the_channels_folder's body after a 144 s hold): (1) test A's server holds and stops, test B's server gets A's freed port: 053049528 FAILED, 6ba75e54d (main) passed, fix passed. (2) a new route at the held address without the first server stopping: 053049528 FAILED, main FAILED, fix passed. The failure each time: HTTP 429 throttled, the chat service asked to wait 143 s more, as in the CI flake. #694's forget_test_server closed the CI case on main; this makes the gate one route's alone whatever route-setting path a test takes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat-service gates in tests are keyed by the test route's own id as well as its address (test_route::id), so a hold left by one test server never reaches another, even on the same port. Test: a_gate_is_one_test_servers_alone. Not user-facing (test-only code), no changelog fragment.
<!-- SECTION:FINAL_SUMMARY:END -->
