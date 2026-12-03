---
id: TASK-0485
title: Reopening a chat after Mark as unread marks it read again, as Teams
status: Done
assignee:
  - '@claude-q17'
created_date: '2026-12-03T11:34:00Z'
updated_date: '2026-12-03T13:41:00Z'
labels:
  - bug
  - desktop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0457: after Mark as unread on a message, opening another chat and then this one again leaves it unread in OST (mark_current_read skips a message id it already marked). In Teams, opening the chat again marks it read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After Mark as unread, reopening the chat marks it read again (chat list bold/badge clears, read horizon updated)
- [x] #2 A test covers the repeated mark-read after mark-unread
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find why a reopen doesn't mark read (mark_current_read skips a message id it already marked).
2. Forget the chat's mark when it is opened (select_chat), keep it across reloads and refocus (so Mark as unread stays while you stay).
3. Unit test for the rule; live check with --open-perf-keyed --open-perf-own.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: mark_current_read kept the last message id it marked per chat and skipped that id from then on. After Mark as unread (which moves the read horizon back), reopening the chat ended on the same newest id, so nothing was sent and the chat stayed unread for the service and other clients.
- Fix: ReadMarks (backend.rs). select_chat forgets the chat's mark, so an open marks it read again. Reloads of the open chat and the window coming back to the front still don't re-mark, so Mark as unread stands while you stay in the chat.
- Test: backend::read_marks_tests::a_reopen_marks_read_again_after_mark_as_unread (CI Desktop tests: ok).
- Live check, linuxlt, test2, `--assume-focused --open-perf-keyed --open-perf-own` (it marks someone else's newest message unread, opens another chat, then this one again):
  - before: no "marked read" on that reopen, nor on any reopen of a chat already marked;
  - after: "marked read" on every open, including that reopen; the open still lands on "Last read".
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Reopening a chat after Mark as unread marks it read again, as Teams does.

Cause: mark_current_read remembered the last message it marked per chat and never sent that id again, so the reopen after Mark as unread sent nothing.

Fix: opening a chat forgets its mark (ReadMarks::reopened in select_chat). Reloads and refocusing still don't re-mark, so Mark as unread stands while you stay in the chat.

Tests:
- Unit test read_marks_tests.
- Live check on linuxlt (test2): the reopen after Mark as unread now logs "marked read"; before it didn't.
<!-- SECTION:FINAL_SUMMARY:END -->
