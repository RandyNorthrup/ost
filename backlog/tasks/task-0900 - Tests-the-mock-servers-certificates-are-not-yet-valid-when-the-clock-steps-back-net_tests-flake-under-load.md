---
id: TASK-0900
title: >-
  Tests: the mock servers' certificates are "not yet valid" when the clock steps
  back (net_tests flake under load)
status: To Do
assignee: []
created_date: '2026-12-19T05:51:00Z'
labels:
  - tests
  - ci
  - flake
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
api::*::net_tests (and once calling::incoming::net_tests) failed in a full parallel test run on the MacBook VM, different ones each run, all passing alone (call bar agent, 2026-12-19). Every failure is the TLS handshake to the test's own MockServer: client error (Connect), certificate verify failed: certificate is not yet valid. src/test_support.rs issues its authority and leaf certificates valid from now (Asn1Time::days_from_now(0), to the second), so a wall clock that steps back by a moment between issuing and the handshake (a VM's, kept in step with its host under load) makes them not yet valid, and every test handshaking in that moment fails. src/calling/turn_loopback_tests.rs does the same for its relay. Built so far: nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The mock servers' certificates (test_support's authority and leaves, the TURN loopback relay's) are valid from well before now, so a clock that steps back can't make them not yet valid; a test proves an issued certificate verifies at a time before it was made
- [ ] #2 Red drill: the test fails with the old validity; the full parallel run that failed on the MacBook VM passes repeatedly with the fix
<!-- AC:END -->
