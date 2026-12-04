---
id: TASK-0534
title: 'Coverage: people, presence, search, settings and remaining API tests'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T05:58:00Z'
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
- [ ] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [ ] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Branch task-0534-coverage-people from origin/task-0529-coverage-harness.
2. Per file, add a `net_tests` child module (two-line hook) driving the request code through MockServer: URLs, headers, bodies, parsing, paging, 4xx/5xx/429, empty fields.
3. Groups: directory/presence/ecs/me/mod/blurhash/events_tz; search/autosuggest/find; preferences/personal_settings/contacts/tfl_people/profile; biometric/devices/ddv/call_*/active_calls/room_remote/better_together/updates/regional.
4. Build+test on the build boxes, measure with covcheck, iterate to >= 80% lines per file.
5. One PR against main stacked on the harness PR; CI + Codex clean; DRY merge check.
<!-- SECTION:PLAN:END -->
