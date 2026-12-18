---
id: TASK-0880
title: >-
  Group chat names: a member read that finds none is not repeated on every chat
  list read
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-17T19:53:00Z'
updated_date: '2026-12-18T16:27:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - src/api/chat_net_tests.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-measure (2026-12-17 19:05 UTC, OST Test 2 receiving a 5-minute scripted burst, a build without TASK-0868) read one named group chat's thread (19:eba7...@thread.v2) after each of its 6 chat list reads: the read for the chat names found no members, and generated_titles keeps only a read that found some, so the next list read asked again. TASK-0868 (on main since) no longer reads named chats' members for the list, but an untitled group chat whose read finds no members, or that the service refuses (403 or 404: a chat you left stays listed), is still read again on every list read. Teams 26304 reads no thread during the same burst.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A group chat whose member read for its name finds no members, or is refused (HTTP 4xx other than 429), is not read again by the chat list while its roster version is unchanged, for a while (a TTL)
- [x] #2 A changed roster version, or the TTL passing, reads it again; a throttled read, a server error or a failed connection is still asked again at the next list read
- [x] #3 A test covers the empty and refused reads across list reads, the roster change and the TTL
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- generated_titles keeps a member read that found no members, or was refused (HTTP 4xx other than 429), in TITLE_MEMBERS_MISSING with its roster version; the list skips the chat while the roster is the same, for TITLE_MISSING_TTL (10 min). A 429, a 5xx or a failed connection is asked again at the next list read.
- The measured re-read (19:eba7, a named group) came from a build without TASK-0868, which already stops named chats' member reads for the list; this covers untitled chats.
- Test: the_chat_list_as_teams_lists_it step 8 (empty and 403 read once across two list reads; a 500 asked again; a roster change and an expired TTL read again once).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A group chat member read that finds no members, or that the service refuses (HTTP 4xx other than 429: a chat you left stays listed), is kept for 10 minutes with its roster version, so the chat list no longer reads that chat's thread on every list read. A changed roster or the TTL passing reads it again; a throttle, a server error or a failed connection is asked again at the next list read as before.

Why: TASK-0849's 2026-12-17 19:05 UTC re-measure read one group chat's thread after each of 6 list reads (a build without TASK-0868, which stopped named chats' reads); untitled chats still had the same loop.

Tests: the_chat_list_as_teams_lists_it step 8 (empty and 403 read once across two list reads; a 500 asked again; a roster change and an expired TTL read again once). GitHub: clippy clean, 4426 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
