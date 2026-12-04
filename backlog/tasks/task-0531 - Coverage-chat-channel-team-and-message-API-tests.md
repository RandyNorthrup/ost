---
id: TASK-0531
title: 'Coverage: chat, channel, team and message API tests'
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
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/chat.rs, chat_sync.rs, channels.rs, teams.rs, team_create.rs, messages.rs, msgactions.rs, outbox.rs, activity.rs, drafts.rs, chat_notes.rs, custom_emoji.rs, emoticons.rs, link_unfurl.rs, url_preview.rs, smart_replies.rs, quick_views.rs, teams_strings.rs, translation.rs, reader_text.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [x] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Per source file, a `#[cfg(test)] #[path = "<stem>_net_tests.rs"] mod net_tests;` hook and the tests in src/api/<stem>_net_tests.rs, driving the request code through the local HTTPS MockServer (URLs, headers, bodies, parsing, paging, 4xx/5xx/429).
2. Biggest files first: channels, chat, msgactions/messages, teams/outbox/activity/teams_strings/team_create, then the small chat-area files.
3. Folded into the TASK-0530 branch (one PR for both): one batched clippy + tests + coverage run at a time on the build boxes, fix until green.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Tests written by the first chat-area helper (stopped at the usage limit before compiling); folded into branch task-0530-coverage-calendar with TASK-0530 (one PR for both, coordinator 2026-12-04).
- chat.rs: a cfg(test) seam in kept_names_path() so tests keep chat-names.json in a folder of their own, never the profile's.

- Compiled, fixed (one Debug-bound unwrap_err) and run with TASK-0530's tests: all pass; clippy -D warnings clean.
- Coverage (cargo-llvm-cov, testpc1, filter api::): every chat-area file at 88% or more lines; teams_strings.rs 73.7% -> 88.3% is the lowest; messages.rs 85.2% -> 94.2% (413 missed of 7102: rendering branches).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat, channel, team and message API request code tested against the local HTTPS test server (TASK-0529 harness), in one PR with TASK-0530.

Changes:
- New test modules src/api/{activity,channels,chat,chat_notes,chat_sync,custom_emoji,drafts,emoticons,link_unfurl,messages,msgactions,outbox,quick_views,reader_text,smart_replies,team_create,teams,teams_strings,translation,url_preview}_net_tests.rs with the two-line hook per source file.
- chat.rs: a cfg(test) seam in kept_names_path() keeps the tests' chat-names.json in a folder of their own (production unchanged).

Coverage (lines, before -> after): channels 43.7 -> 99.5, chat 52.3 -> 97.1, messages 85.2 -> 94.2, msgactions 40.4 -> 99.8, teams 48.7 -> 99.9, outbox 75.9 -> 94.2, activity 67.3 -> 95.1, teams_strings 73.7 -> 88.3, team_create 56.9 -> 99.5, chat_sync 61.6 -> 97.6, link_unfurl 76.2 -> 94.8, emoticons 71.1 -> 95.7, custom_emoji 42.6 -> 99.2, quick_views 81.4 -> 99.0, url_preview 66.6 -> 93.8, drafts 73.5 -> 96.0, chat_notes 69.8 -> 100, smart_replies 86.0 -> 99.3, reader_text 89.9 -> 100, translation 96.4 -> 100.

Tests: cargo test/llvm-cov -p teams-cli --lib api:: (1253 passed); clippy -D warnings clean.
<!-- SECTION:FINAL_SUMMARY:END -->
