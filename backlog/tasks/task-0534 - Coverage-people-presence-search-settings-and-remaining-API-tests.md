---
id: TASK-0534
title: 'Coverage: people, presence, search, settings and remaining API tests'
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
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/directory.rs, contacts.rs, tfl_people.rs, profile.rs, presence.rs, preferences.rs, personal_settings.rs, search.rs, find.rs, autosuggest.rs, biometric.rs, ecs.rs, devices.rs, call_delegation.rs, call_forwarding.rs, active_calls.rs, room_remote.rs, better_together.rs, ddv.rs and ddv/, me.rs, regional.rs, updates.rs, blurhash.rs, events_tz.rs, mod.rs, and any src/api file not named in the other coverage tasks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [x] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Branch task-0534-coverage-people from origin/task-0529-coverage-harness.
2. Per file, add a `net_tests` child module (two-line hook) driving the request code through MockServer: URLs, headers, bodies, parsing, paging, 4xx/5xx/429, empty fields.
3. Groups: directory/presence/ecs/me/mod/blurhash/events_tz; search/autosuggest/find; preferences/personal_settings/contacts/tfl_people/profile; biometric/devices/ddv/call_*/active_calls/room_remote/better_together/updates/regional.
4. Build+test on the build boxes, measure with covcheck, iterate to >= 80% lines per file.
5. One PR against main stacked on the harness PR; CI + Codex clean; DRY merge check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-04: combined Group B (TASK-0532/0533/0534): 1393 api tests pass; covcheck: all 72 files of the three areas >= 80% lines (lowest biometric.rs 87.8%); missed 15,542 -> 928. CI clippy (-D warnings) fixed; no exclusions proposed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Network tests for this area's src/api files on the local HTTPS test server (one combined PR for TASK-0532, 0533 and 0534): URLs, headers, bodies, parsing, paging, error/throttle answers and requests that must not be sent. All 72 files of the three areas are at or above 80% line coverage (missed 15,542 -> 928). Test-only seams keep test state out of the user's profile and caches per test; release behaviour unchanged. Not covered: biometric's direct wss:// voice signature, real-time waits (sweeper, long timeouts, retry sleeps), process-wide caches tests can't reset. Possible product bug noted, not changed: list_rows::activity 'You + {0} commented' filled with 'you'.
<!-- SECTION:FINAL_SUMMARY:END -->
