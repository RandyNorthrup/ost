---
id: TASK-0885
title: 'Start-up test: group chats named from kept names read no threads'
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-18T18:13:00Z'
updated_date: '2026-12-19T01:33:00Z'
labels:
  - performance
  - tests
  - 0.6.1
dependencies: []
references:
  - src/api/chat.rs
  - src/api/chat_net_tests.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's 2026-12-18 17:58 UTC re-measure read all 18 untitled group chats' threads at start (OST Test 2); the 2026-12-17 21:38 UTC start read none. Cause: the receiver's refresh token was refused at 17:59:35 UTC ("The sign-in ended … signed out") and clear_stored_sign_in removed chat-names.json and chat-list.json before the desktop renewed the sign-in silently, so the start was cold. No test holds that a start whose kept names are on disk reads no group chat's thread for its name.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test loads kept chat names from disk (as a start does) and lists the chats: untitled and named group chats whose roster versions match are named with no thread read and no short-profile read for kept profiles
- [x] #2 The same test shows a changed roster version reads that chat's members again, and only that one
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A start whose chat names are kept on disk is now held to read no group chat's thread: step 8 of the_chat_list_as_teams_lists_it loads a kept file (an untitled and a named group chat, their members and profiles) as a start does and lists: no thread or short-profile read, the untitled chat named and the named one's member line from the kept members; a changed roster version reads that chat alone.

Why: TASK-0849's 2026-12-18 17:58 UTC re-measure read all 18 untitled group chats at start; the cause was a refused refresh token deleting chat-names.json (the subject of a separate task), and nothing held the property.

GitHub: clippy clean, 4460 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
