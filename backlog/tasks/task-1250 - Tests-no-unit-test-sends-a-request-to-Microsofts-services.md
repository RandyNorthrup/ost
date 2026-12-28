---
id: TASK-1250
title: 'Tests: no unit test sends a request to Microsoft''s services'
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T02:13:00Z'
updated_date: '2026-12-27T14:47:00Z'
labels:
  - tests
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
During the full ost-desktop and teams-cli unit test run on main, 5 connections go to amer.ng.msg.teams.microsoft.com (seen independently by two cloud runs, whose proxy refused them, 2026-12-27). On CI and the build boxes they would really go out (without a token, but still). A test's requests go to its own local server only on the thread that set it up (token_hosts::test_route is per thread), so a request made on another thread, or by a test with no server, goes to the real host.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The tests that sent them are found (named here) and send nothing outside the machine: answered by a test server, or no request made
- [x] #2 A unit test that asks for any host without a test server fails, naming the test and the host, before anything is resolved or sent; a red drill shows it
- [x] #3 If app code turned out to send where it shouldn't, that is fixed or has its own task
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find the tests: a run whose unrouted shared clients refuse and name the host, with a refusing proxy for the other clients.
2. Fix them: each request to a test server, "no network" as a server that stopped answering (MockServer::go_offline).
3. The guard in token_hosts::test_route, its own test and two drills; one cloud run.
4. One PR in wave 4.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found (2026-12-27, run nonet at main d11041c60): exactly 5 requests to amer.ng.msg.teams.microsoft.com, all from two desktop tests: failed_actions::tests::a_chat_not_hidden_or_unhidden_says_so (2, msgactions::set_chat_hidden) and failed_actions::tests::a_chat_or_message_not_marked_read_or_unread_says_so (3, msgactions::mark_unread and messages::latest_message). Their helper fails_as dropped its "offline" test server before either request, which leaves the thread no route, so both its throttled and its no-network request went to the real chat service; the tests passed on its error. teams-cli's tests asked nothing; the clients outside the shared builder asked nothing (a refusing proxy logged none). Test code only: no app code sends where it shouldn't.

No message or data of a real account was involved: the requests carried the test configuration's made-up tokens, and in that run they were refused before any name was resolved; on CI and the build boxes they would have reached the chat service with those test tokens and been turned away there.

Built so far (#1138, on main since 2026-12-27): the fix, the guard (in every test binary cargo builds, never in a harness build), its test and two drills.

Evidence, cloud run 1250c at the pull request's head b1fb960d6 (predictions written before it): clippy green with and without the desktop's test-harness; 4734 + 1196 + 156 + 10 tests passed, none failed, and no "no network in unit tests" line in the whole log.
- #1: both tests' requests go to servers of their own now, the "no network" one to a server that stopped answering (MockServer::go_offline). Drill D2, the old fails_as: red only at the two tests, each stopped by the guard with its own name and the host.
- #2: auth::token_hosts::tests::a_request_no_test_server_answers_fails_its_test. A shared client taken where no test server routes it resolves no host: on the test's own thread it fails that test, on another thread it writes the same line and ends the run. Drill D1, the guard off: red only at that test.
- #3: no app code sent where it shouldn't, so there is nothing to fix and no task.

What the guard doesn't see, and what run nonet doesn't show: requests to a bare IP address, and sockets that aren't the shared HTTP clients (the trouter websocket when no test routes it, STUN/TURN and media sockets, tls::probe, the FFmpeg player). Run nonet watched only the shared clients (its resolver) and clients that honour the proxy variables (its refusing proxy saw none); it ran with a network, not in a namespace without one, so whether a unit test opens one of those other sockets today is not known from it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Two desktop tests sent five requests a run to Teams' real chat service; each of their requests goes to a test server of its own now. A guard in every test build fails a test that asks for a host no test server stands for, and names the test, the host and the function that asked (#1138).
<!-- SECTION:FINAL_SUMMARY:END -->
