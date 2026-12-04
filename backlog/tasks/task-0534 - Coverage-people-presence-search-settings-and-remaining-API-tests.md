---
id: TASK-0534
title: 'Coverage: people, presence, search, settings and remaining API tests'
status: To Do
assignee: []
created_date: '2026-12-04T05:55:00Z'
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
