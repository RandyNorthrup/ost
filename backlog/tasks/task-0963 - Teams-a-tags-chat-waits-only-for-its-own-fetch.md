---
id: TASK-0963
title: 'Teams: a tag''s chat waits only for its own fetch'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T01:12:00Z'
updated_date: '2026-12-27T00:21:00Z'
labels:
  - teams
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. TagsView.qml pendingChat stays set when the fetch fails; at worst New chat opens later prefilled with that tag's people.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 pendingChat is cleared when its fetch fails
- [x] #2 Test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that lets a tag's fetch fail and then opens the tag's page
2. The failed answer names its tag and ends the wait for that tag; another team's tags end it too
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: a failed fetch ends the wait for that tag's chat. A failed answer didn't name its tag, so channel_action_outcome (desktop/src/backend.rs) adds it: another tag's failure doesn't end the wait. Showing another team's tags before the answer ends it too, as the answer isn't heard there. Teams 26334 fetches for each press by itself, so a failed one leaves nothing waiting there either.

AC #2: desktop/tests/tst_tags_view_chat.qml, 5 tests. On main's file 2 fail: opening the tag's page after a failed fetch, or after coming back from another team's tags, opens a chat (`[Ana,Bo]` for `[]`). With the fix all pass, here and on GitHub's Qt 6.10 (run 52022331182, all QML tests). Rust tests: 6096 passed (run 52027084772); a_tags_people_name_their_tag_failed_or_not fails without the tag's name in the answer (run 52023761682).

Not checked live in OST.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat with group on a tag waits only for its own fetch: after one that failed, opening the tag's page shows its people and opens no chat.
<!-- SECTION:FINAL_SUMMARY:END -->
