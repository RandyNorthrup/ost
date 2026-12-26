---
id: TASK-1119
title: A failed tab read on a refresh keeps the tabs shown and says so
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-24T20:35:00Z'
updated_date: '2026-12-25T22:31:00Z'
labels:
  - desktop
  - tabs
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a conversation's tabs are refreshed (a tab renamed, removed or added) and the read of the thread's own tabs fails (throttled, offline, a refused token), OST answers "tabs": [] with the error. The strip then loses every tab, and an open app's page closes with its tab. That was already so before #953 (tabs_load_into and channel_tabs_load on main be65f3dcb). A refresh should keep the tabs last shown for that account's conversation and show the error. A first load with nothing shown still shows the error alone.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A refresh whose thread read fails keeps the tabs last shown for that conversation, and an open app's page stays open
- [ ] #2 The error is shown, as Teams shows a failed tab read (its wording and place checked live)
- [x] #3 A first load whose read fails still shows no tabs and the error
- [x] #4 Tests cover a failed refresh and a failed first load in the chat and channel slots, with a red drill for each
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. TabAnswers keeps the text last shown per slot; a failed answer for the same account and conversation returns that text with the error added.
2. A first load (nothing shown) still answers the error alone.
3. Tests in backend_tab_answers_tests.rs for a failed refresh and a failed first load, chat and channel slots; a red drill with the keep taken out.
4. #2 needs a live look at how Teams shows a failed tab read.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (branch task-1119-tabs-keep, 39a07b58d on main 83c5ac166, local only; PR after the release):
- TabAnswers keeps each slot's last shown whole answer; an error for the same account and conversation answers those tabs again with the error added; a first load, another conversation or account, or after forget: the error alone.
- harness-tests tab_answers: run 51753184548, 5 ran, BASE OK.
- Drill 1 (the keep taken out): run 51753262844, RED a_refresh_whose_read_fails_keeps_the_tabs_shown_with_the_error.
- Drill 2 (kept for any conversation): run 51756139920, RED a_first_load_whose_read_fails_shows_no_tabs_and_the_error.
- Both tests run the Conversation slot as chat and channel and the Meeting slot.
- #1: the answer keeps the tabs (Conversation.qml shows r.tabs whatever r.error says), but the open app page staying open is not seen yet; #2 needs the live look.

#1 seen (3eea09f07, desktop/tests/tst_tabs_kept_on_error.qml, local qmltestrunner 4/4, log ~/.cache/ost-agents/meetx/t1119-qbase.log): with an app tab open, the same tabs again with "error" added keep the page (the same object, no page made again, hostedTabLoadsForTest), the tab chosen and the strip's tabs; an answer without that tab closes the page. Drill (the error answer without the tabs, as before the fix): drill-verdict RED test_a_failed_read_again_keeps_the_open_page (t1119-qdrill.log). The PR's CI runs it again.

Built so far (#984): a failed tab read on a refresh keeps the tabs shown (TASK-1119 #1); #2 (Teams' wording for a failed read) stays open.
<!-- SECTION:NOTES:END -->
