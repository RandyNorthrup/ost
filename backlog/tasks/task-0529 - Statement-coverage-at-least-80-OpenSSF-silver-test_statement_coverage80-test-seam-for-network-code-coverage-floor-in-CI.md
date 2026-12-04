---
id: TASK-0529
title: >-
  Statement coverage at least 80% (OpenSSF silver test_statement_coverage80):
  test seam for network code, coverage floor in CI
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:54:00Z'
updated_date: '2026-12-04T06:20:00Z'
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
- [ ] #3 The Coverage workflow fails when line coverage drops below its floor; the floor is the coverage reached and at least 80%
- [ ] #4 docs/testing/coverage.md says how coverage is measured and lists every exclusion with its reason (hardware, portals, live network only)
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
<!-- SECTION:NOTES:END -->
