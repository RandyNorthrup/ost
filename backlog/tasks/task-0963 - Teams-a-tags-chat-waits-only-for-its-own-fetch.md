---
id: TASK-0963
title: 'Teams: a tag''s chat waits only for its own fetch'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T01:12:00Z'
updated_date: '2026-12-27T02:38:00Z'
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
3. Codex on the PR: the same tag may be asked for twice at once, so each fetch has its own number, which the answer repeats
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: a failed fetch ends the wait of the chat that asked for it. Each fetch of a tag's people has a number of its own (discover_ids.js, the counter Discover's requests use), and the answer repeats it, failed or not (channel_action_outcome, desktop/src/backend.rs): the chat and the tag's page each take their own answer only, also when both asked for the same tag. The first version told answers apart by the tag alone, so the page's failed fetch ended the chat's wait (found by Codex on #1098). Showing another team's tags before the answer ends the wait too. Teams 26334 fetches for each press by itself, so a failed one leaves nothing waiting there either.

New chat's To line and the tag dialog ask with the tag's id alone, as before; their answers carry no number and the tag view passes them over.

AC #2: desktop/tests/tst_tags_view_chat.qml, 8 tests, 10 cases with the harness's own two. On main's file 3 fail: opening the tag's page after a failed fetch, or after coming back from another team's tags, opens a chat (`[Ana,Bo]` for `[]`), and the page's own answer opens the chat. On the first version 3 fail: the same tag's page failing, Chat with group picked twice, the page's answer first. Without the reset for another team's tags its one test fails.

The backend's half: a_tags_people_name_the_request_they_answer (desktop/src/backend.rs). With the number left out of the answer it fails, and no other test does. The desktop's tests (1199), clippy as CI runs it, the QML lint and all QML tests pass in a container (Qt 6.10.2).

Not checked live in OST.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chat with group on a tag waits only for its own fetch: after one that failed, opening the tag's page shows its people and opens no chat.
<!-- SECTION:FINAL_SUMMARY:END -->
