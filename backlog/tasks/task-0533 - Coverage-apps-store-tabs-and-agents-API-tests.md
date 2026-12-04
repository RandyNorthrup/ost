---
id: TASK-0533
title: 'Coverage: apps, store, tabs and agents API tests'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T16:30:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/store_content.rs, store.rs, tab_add.rs, tabs.rs, app_details.rs, app_host.rs, app_bar.rs, app_places.rs, app_notifications.rs, manage_apps.rs, compose_apps.rs, compose_blocks.rs, compose_copilot.rs, knowledge_agent.rs, project_agent.rs, meeting_copilot.rs, bot_invoke.rs, discover.rs, hubble.rs, funstuff.rs, recommended.rs, engagement.rs, premium.rs, immersive.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [x] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a MockServer helper for minted tokens (middle tier, SharePoint) to the harness.
2. Per source file, add a net_tests module (two-line hook) driving the request code through the local HTTPS server: URLs, headers, bodies, parsing, paging, errors.
3. Start with the largest files (store_content, tab_add, app_details, tabs, knowledge_agent, app_host), then the rest.
4. Measure with covcheck; propose exclusions only for code that cannot run in CI.
5. PR stacked on the harness PR; CI and Codex clean.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-04: folded into the combined Group B branch task-0534-coverage-people (TASK-0532+0533+0534, one PR): the branch's test commits (own harness copies dropped for the harness's mint_tokens/MINTED_TOKEN/websocket) plus the stopped agent's uncommitted tests and cfg(test) cache seams.

- 2026-12-04: combined Group B (TASK-0532/0533/0534): 1393 api tests pass; covcheck: all 72 files of the three areas >= 80% lines (lowest biometric.rs 87.8%); missed 15,542 -> 928. CI clippy (-D warnings) fixed; no exclusions proposed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Network tests for this area's src/api files on the local HTTPS test server (one combined PR for TASK-0532, 0533 and 0534): URLs, headers, bodies, parsing, paging, error/throttle answers and requests that must not be sent. All 72 files of the three areas are at or above 80% line coverage (missed 15,542 -> 928). Test-only seams keep test state out of the user's profile and caches per test; release behaviour unchanged. Not covered: biometric's direct wss:// voice signature, real-time waits (sweeper, long timeouts, retry sleeps), process-wide caches tests can't reset. Possible product bug noted, not changed: list_rows::activity 'You + {0} commented' filled with 'you'.
<!-- SECTION:FINAL_SUMMARY:END -->
