---
id: TASK-0531
title: 'Coverage: chat, channel, team and message API tests'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T15:58:00Z'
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
- [ ] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [ ] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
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
<!-- SECTION:NOTES:END -->
