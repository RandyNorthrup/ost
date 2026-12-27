---
id: TASK-1236
title: >-
  The Diagnostic Data Viewer's connection goes straight to the address you
  entered
status: In Progress
assignee: []
created_date: '2026-12-27T00:52:00Z'
updated_date: '2026-12-27T02:27:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The viewer's HTTP client takes a proxy from the environment (HTTP_PROXY), so with one set the connection and the events don't go straight to the address the user entered, as the comment in src/api/ddv/wire.rs says they do. The tests against the viewer's stand-in also fail behind such a proxy. Built so far: the client refuses redirects, and plain HTTP goes only to a loopback address (TASK-0314).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The connection and every event go straight to the address the user entered, whatever proxy the environment names; a test with a proxy in the environment shows that the proxy gets no connection
- [x] #2 Red drill: without the change that test fails because the proxy was asked
- [ ] #3 The engine's tests pass with HTTP_PROXY set for the whole run
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: the_viewer_is_reached_without_the_environments_proxy (src/api/ddv_net_tests.rs) makes the connection and sends one event in a process of its own with HTTP_PROXY set: the viewer's stand-in gets all three requests, the proxy none.

AC #2, cloud run 2026-12-27 on 445c4292f: without no_proxy() that test alone is red, "the proxy was asked", with the three requests it got.

AC #3, open until TASK-0657.13 is on main: the run with a proxy in the environment passed (4,787 engine tests, 0 failed, the proxy asked 0 times) with this fix and TASK-0657.13's commit for the plain-HTTP test servers together. Without that commit ten tests still ask the proxy.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Diagnostic Data Viewer's client uses no proxy: the connection and the events go straight to the address the user entered. A test in a process of its own, with a proxy in the environment, shows that the proxy gets nothing.

Open: #3 is met once TASK-0657.13 is on main too.
<!-- SECTION:FINAL_SUMMARY:END -->
