---
id: TASK-0900
title: >-
  Tests: the mock servers' certificates are "not yet valid" when the clock steps
  back (net_tests flake under load)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-19T05:51:00Z'
updated_date: '2026-12-19T06:47:00Z'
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
- [x] #1 The mock servers' certificates (test_support's authority and leaves, the TURN loopback relay's) are valid from well before now, so a clock that steps back can't make them not yet valid; a test proves an issued certificate verifies at a time before it was made
- [x] #2 Red drill: the test fails with the old validity; the full parallel run that failed on the MacBook VM passes repeatedly with the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: every failure in the call bar agent's MacBook VM runs (8 failed of 3,946 at 05:48; earlier runs other sets) was the TLS handshake to the test's own MockServer: 'certificate verify failed ... certificate is not yet valid' (reqwest prints the real host's URL; the mock's resolver still took it to the local server). test_support issued certificates valid from now (to the second), and the VM's wall clock steps back 0.33-0.40 s about every 10 s (133 steps over 2 ms in 22 min under load; chronyc: 3.9% slow, RMS offset 72 ms): a certificate made less than ~0.4 s before a step back was not yet valid for every test handshaking then. Not a port, timeout, sleep or shared mock (all per test; timeouts 10 s / 60 s): winpc (steady clock) never failed in 5 + 5 + 5 full runs pinned to 1-2 CPUs.
- Fix: test_support::cert_valid_from(), a day ago, for the mock authority and leaves and the TURN loopback relay; the production DTLS and throwaway certificates (tls.rs, webrtc_audio.rs) are checked by fingerprint, not date, and are unchanged.
- Red drill: the new test (a leaf verified against its authority as of ten minutes before both were made) fails with 'certificate is not yet valid' with the old validity, passes with the fix (winpc). Load drill on the MacBook VM (06:20-06:42 UTC, the failing command, -p teams-cli -p ost-vfx with audio/video/screencast): old main e7b949fa1 7 failed (6 'not yet valid'), the fix 3 runs 0 failed each (3,862 passed). All teams-cli lib tests pass on winpc; CI's clippy (ghbuild clippy, workspace + desktop) passes.
- The VM's clock is noted in the brief (MACBOOK VM CLOCK): wall-clock times there jump; measurements use monotonic clocks; its time setup should change (test-infra).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The net_tests flake on the MacBook VM was the mock servers' certificates being 'not yet valid': issued valid from now, they failed whenever the VM's wall clock stepped back (0.3-0.4 s every ~10 s). They're now valid from a day ago; a test proves a certificate verifies at a time before it was made, and the failing VM run went from 7 failures to 0 in three runs.
<!-- SECTION:FINAL_SUMMARY:END -->
