---
id: TASK-1236
title: >-
  The Diagnostic Data Viewer's connection goes straight to the address you
  entered
status: To Do
assignee: []
created_date: '2026-12-27T00:52:00Z'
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
- [ ] #1 The connection and every event go straight to the address the user entered, whatever proxy the environment names; a test with a proxy in the environment shows that the proxy gets no connection
- [ ] #2 Red drill: without the change that test fails because the proxy was asked
- [ ] #3 The engine's tests pass with HTTP_PROXY set for the whole run
<!-- AC:END -->
