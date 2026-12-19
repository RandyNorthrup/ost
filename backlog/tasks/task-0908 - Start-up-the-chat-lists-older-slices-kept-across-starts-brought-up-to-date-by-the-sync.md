---
id: TASK-0908
title: >-
  Start-up: the chat list's older slices kept across starts, brought up to date
  by the sync
status: To Do
assignee: []
created_date: '2026-12-19T10:01:00Z'
updated_date: '2026-12-19T10:10:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - src/api/chat_sync.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's AC run (2026-12-19 09:25 UTC, OST Test 2 on testpc2, main 827168e43 with #740 and #764): OST's start made 36 chat-service and CSA requests, Teams 26334's 8 (no conversations list at all: CSA discover and updates, three conversations, one read horizon). 12 of OST's were the chat list: CSA, the aggregator and the chat service's first slice, then 9 older slices (/v1/users/{me}/conversations backward links, pageSize 50) read at every start because they are kept only in the process for ten minutes. (The unread read-back's own list and its 4 slices, pageSize 100, are TASK-0902's.) Target with the other start-up tasks (TASK-0909, the 48: streams on demand, and the coverage agent's TASK-0902, unread state from the CSA sync): start-up requests no higher than Teams', idle 0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A start reads no older chat-list slice when they were kept by the last run of the same account: they are kept on disk (owner-only, the account named) and brought up to date by the sync delta
- [ ] #2 A chat changed while OST was closed (a new message, a rename, a member change, a hide, a chat made) shows as it is after the start
- [ ] #3 An explicit sign-out removes the kept slices with the other kept files (TASK-0886's rules), and another account's are never used
- [ ] #4 A test or coverage flow counts a warm start's chat-list requests, and covers a chat changed while OST was closed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Also at start (the same run): the list's first read cost three requests. CSA's /api/v1/teams/users/ME/conversations?view=mychats and the aggregator's /api/v2/users/ME/conversations?view=mychats were each followed by the next leg within 150 ms (list_chats_data falls through on an error; teams_cli::api::chat wasn't logged at debug, so the statuses aren't in the log), and the chat service's answered. Find out why the first two fail for OST Test 2, and ask only the leg that answers (or Teams' CSA delta, teams/users/me/updates, with TASK-0902).
<!-- SECTION:NOTES:END -->
