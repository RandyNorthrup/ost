---
id: TASK-0957
title: >-
  Chat: a thread's bot-mention suggestion lands only in the thread it was made
  for
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T01:09:00Z'
updated_date: '2026-12-26T22:58:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. ThreadsPane.qml pendingSuggestion is applied to whichever thread is visible within about 6 s, with no check of the root id, so its text and quote can land in another thread's reply box (not sent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The suggestion is applied only to the thread (root id) it was made for
- [x] #2 Test with a thread switch before it applies
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that presses a bot-mention button and opens another thread before its text goes in
2. The suggestion keeps its thread's key and goes in only there
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: ThreadsPane.qml keeps the suggestion with the key of its thread (channel and root id). While another thread is open it doesn't go in; back in its own within the 6 s it does, then it is dropped.

AC #2: desktop/tests/tst_threads_pane_suggestion.qml, 4 tests. On main's file 2 fail: the other thread's reply box, in the same channel and in another one, holds `Please change it` where it should be empty. With the fix all pass, here and on GitHub's Qt 6.10 (run 52019161998).

Not checked live in OST.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The text of a bot-mention button pressed in a Threads channel goes into that thread's reply box only, not into the thread you opened meanwhile.
<!-- SECTION:FINAL_SUMMARY:END -->
