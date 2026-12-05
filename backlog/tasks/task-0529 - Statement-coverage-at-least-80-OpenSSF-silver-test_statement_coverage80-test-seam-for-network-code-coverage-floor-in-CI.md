---
id: TASK-0529
title: >-
  Statement coverage at least 80% (OpenSSF silver test_statement_coverage80):
  test seam for network code, coverage floor in CI
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:54:00Z'
updated_date: '2026-12-05T00:48:00Z'
labels:
  - testing
  - ci
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The OpenSSF silver badge row test_statement_coverage80 needs statement coverage of at least 80%. The Coverage workflow (cargo-llvm-cov, #215) measured 51.5% of the Rust lines (189,410 lines, 91,906 missed) on 2026-12-04. This task is the umbrella and the shared groundwork: a local HTTPS test server that the shared HTTP clients reach in tests (so the real request code runs against chosen answers), tests for the authenticated client and the sign-in/token code, the coverage floor in the Coverage workflow, and docs/testing/coverage.md with every exclusion and its reason. The per-area tests are in the tasks that depend on this one.

Built so far: the Coverage workflow (.github/workflows/coverage.yml, TASK-0517) reports the numbers but fails on none.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tests can drive the real Graph/Teams request code against a local HTTPS server with chosen answers, without touching the user's profile, keyring or the network
- [x] #2 api/client.rs and the auth token code (oauth refresh, minted tokens, Skype token) are tested for success, throttling, expiry and error answers
- [x] #3 The Coverage workflow fails when line coverage drops below its floor; the floor is the coverage reached and at least 80%
- [x] #4 docs/testing/coverage.md says how coverage is measured and lists every exclusion with its reason (hardware, portals, live network only)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure the baseline per file (Coverage workflow artifact; linuxlt cargo-llvm-cov: 51.58%).
2. Test seam for network code: a local HTTPS server with its own CA (SNI-issued certificates), the shared clients routed to it per test thread, the profile replaced by a per-thread test config (all cfg(test)).
3. Tests for api/client.rs and auth/oauth.rs on it.
4. Area tasks 0530-0537 (one PR each, stacked on this one), run in parallel.
5. Coverage workflow: floor gate and ignore list; docs/testing/coverage.md.
6. Once the area PRs are up: measure everything together, settle the exclusions, raise the floor.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Harness (src/test_support.rs) and client/oauth tests: 35 tests pass on GitHub Actions (run 47278506224).

- Area work merged: #226 (calling), #227 (API files/apps/people), #228 (API calendar/chat); #236 fixed the calling tests after #232's SDES change.
- Randy's option 2 (via the coordinator): the cxx-qt `impl qobject::Backend` block moved unchanged into desktop/src/backend_qobject.rs (#234; its private methods became pub(super), the same reach they had); the Coverage workflow leaves it and 14 device/portal/live-call calling files out (COVERAGE_IGNORE) and reports both figures.
- CI run 47451514406 (#234): 84.37% with those files left out, 72.53% with nothing left out. Floor 84%. TASK-0536/0537 (engine, TUI, vfx, desktop) are still to land and raise both.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Statement coverage of the Rust code went from 51.5% (2026-12-03) to 84.37% of the code that can run in CI, 72.53% with nothing left out (2026-12-05, CI run 47451514406). The Coverage workflow keeps it with a floor of 84% on the first figure.

- #222: a local HTTPS test server for the network code (src/test_support.rs, cfg(test)). The shared HTTP clients reach it per test thread with their real settings, the profile is replaced by a per-thread test config, and it has minted tokens and WebSockets. Plus tests for api/client.rs and auth/oauth.rs.
- #226, #227, #228 (TASK-0530..0535): request, parsing and state-machine tests for the API and calling areas.
- #234: backend's QObject invokables moved unchanged into backend_qobject.rs. The workflow leaves that file and the device/portal/live-call files out of the floored figure, reports both figures, and fails below the floor. docs/testing/coverage.md lists every left-out file with its size and reason.

Left out: backend_qobject.rs (23,005 lines, Qt thread with a signed-in account) and 14 calling files (7,951 lines: cameras, audio devices, headsets, Bluetooth, portals, the live test call). That's 16% of the measured lines.
<!-- SECTION:FINAL_SUMMARY:END -->
