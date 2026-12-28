---
id: TASK-0961
title: 'Teams: an added tab''s new-page mark stays with its channel'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T01:11:00Z'
updated_date: '2026-12-27T00:21:00Z'
labels:
  - teams
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Conversation.qml pendingNewPage stays true if you switch chat or channel before the tab add finishes, so the next channel's added tab is marked as a new page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The mark applies only to the tab added in the chat or channel it was asked in
- [x] #2 Test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that asks for a New page, switches channel and adds another tab there
2. The mark keeps the channel it was asked in; the answer, which names its channel, takes it
3. The same for the tab waiting to open
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: Conversation.qml keeps the channels a New page was asked in, not one flag. The add's answer names its channel and takes that channel's mark, also when another channel is open by then; a New page that failed gives its mark back. Beside it, the same mistake: a tab added just before you left its channel opened by itself when you came back later; leaving ends that now.

AC #2: desktop/tests/tst_conversation_added_tabs.qml, 5 tests. On main's file 3 fail: the list added in the next channel is marked (`[tab::list]` for `[]`), so is the one added after a failed New page, and the added tab opens on coming back (`List` for none). With the fix all pass, here and on GitHub's Qt 6.10 (run 52022331182, all QML tests). Rust tests: 6096 passed (run 52027084772).

Not checked live in OST.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
New page's mark goes only to the tab added in the channel it was asked in, and an added tab no longer opens by itself when you come back to a channel you left before it showed.
<!-- SECTION:FINAL_SUMMARY:END -->
