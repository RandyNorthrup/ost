---
id: TASK-0530
title: 'Coverage: calendar, events and meeting API tests'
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
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/calendar.rs, events.rs, event_form.rs, event_highlights.rs, meeting_notes.rs, meeting_options.rs, breakout_rooms.rs, channel_meetings.rs, attendance.rs, live_share.rs, places.rs, rooms.rs, recaps.rs, podcast.rs, playlists.rs, video_clips.rs, scheduled.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [ ] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a net_tests module per file (src/api/<file>_net_tests.rs, two-line hook) driving the request code through test_support::MockServer: URLs, headers, bodies, parsing, paging, 4xx/5xx/429.
2. Start with calendar.rs, events.rs, event_form.rs, recaps.rs; then the smaller meeting files.
3. Compile and run on the build boxes; measure with covcheck.sh; iterate to 80% per file.
4. PR against main stacked on the harness PR; CI + Codex clean.
<!-- SECTION:PLAN:END -->
