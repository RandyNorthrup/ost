---
id: TASK-0530
title: 'Coverage: calendar, events and meeting API tests'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T17:06:00Z'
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
- [x] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [x] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a net_tests module per file (src/api/<file>_net_tests.rs, two-line hook) driving the request code through test_support::MockServer: URLs, headers, bodies, parsing, paging, 4xx/5xx/429.
2. Start with calendar.rs, events.rs, event_form.rs, recaps.rs; then the smaller meeting files.
3. Compile and run on the build boxes; measure with covcheck.sh; iterate to 80% per file.
4. PR against main stacked on the harness PR; CI + Codex clean.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Tests in src/api/<file>_net_tests.rs (two-line hook per source file), driven through the harness's MockServer: Graph, the middle tier, the chat service, Outlook on the web (owa actions, ows settings), Azure AD minted/brokered tokens, and AugLoop's WebSocket (MockServer::websocket).
- Measured with cargo-llvm-cov on testpc1 (filter api::, 1253 passed): every file in the area at 90% or more lines (calendar 59.8% -> 98.1%, events 44.0% -> 96.8%, event_form 50.3% -> 98.8%, recaps 69.7% -> 95.5%, podcast 53.6% -> 99.0%, event_highlights 40.4% -> 90.1%, the meeting files 97-100%).
- Left: recaps custom_summary's Copilot hub WebSocket loop (tested to the refused token), event_highlights' remaining branches, a few unreachable lines (e.g. event_form create_drive_folder's 409 branch: graph_post already errors on 409). No exclusions proposed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Calendar, events and meeting API request code tested against the local HTTPS test server (TASK-0529 harness), in one PR with TASK-0531.

Changes:
- New test modules src/api/{calendar,events,event_form,event_highlights,live_share,recaps,podcast,meeting_notes,meeting_options,breakout_rooms,channel_meetings,attendance,places,rooms,playlists,scheduled,video_clips}_net_tests.rs; each source file only gains its `#[cfg(test)] #[path] mod net_tests;` hook.
- Assertions on URLs, query, headers (tokens, Prefer, x-owa-*, anchor mailbox), bodies; answer parsing; paging; personal vs work vs browser sign-in paths; 4xx/5xx/204/throttling and refusals.

Coverage (lines, cargo-llvm-cov, before -> after): calendar 59.8 -> 98.1, events 44.0 -> 96.8, event_form 50.3 -> 98.8, recaps 69.7 -> 95.5, meeting_notes 45.7 -> 98.8, breakout_rooms 45.6 -> 99.6, event_highlights 40.4 -> 90.1, live_share 41.4 -> 96.9, podcast 53.6 -> 99.0, places 57.2 -> 99.6, meeting_options 45.8 -> 99.2, playlists 54.6 -> 100, channel_meetings 57.2 -> 99.0, rooms 54.2 -> 100, attendance 57.8 -> 99.5, scheduled 77.4 -> 99.7, video_clips 72.0 -> 97.7.

Tests: cargo test/llvm-cov -p teams-cli --lib api:: (1253 passed); cargo clippy -p teams-cli --all-targets -D warnings clean.
<!-- SECTION:FINAL_SUMMARY:END -->
