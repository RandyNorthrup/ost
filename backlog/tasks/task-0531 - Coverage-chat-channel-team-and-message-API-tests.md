---
id: TASK-0531
title: 'Coverage: chat, channel, team and message API tests'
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
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/api/chat.rs, chat_sync.rs, channels.rs, teams.rs, team_create.rs, messages.rs, msgactions.rs, outbox.rs, activity.rs, drafts.rs, chat_notes.rs, custom_emoji.rs, emoticons.rs, link_unfurl.rs, url_preview.rs, smart_replies.rs, quick_views.rs, teams_strings.rs, translation.rs, reader_text.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The area's request code is tested against recorded-style answers: URLs, headers and bodies sent, parsing of the answers, paging, throttling and error answers
- [ ] #2 The area's files reach at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->
