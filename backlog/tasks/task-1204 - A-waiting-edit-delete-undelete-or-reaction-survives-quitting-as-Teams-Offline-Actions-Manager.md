---
id: TASK-1204
title: >-
  A waiting edit, delete, undelete or reaction survives quitting, as Teams'
  Offline Actions Manager
status: In Progress
assignee:
  - '@close-out-agent'
created_date: '2026-12-26T08:23:00Z'
updated_date: '2026-12-31T20:38:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 keeps a person's message actions that are still waiting (an edit, a delete, an undelete, a reaction added or removed) in its Offline Actions Manager: IndexedDB "offline-actions-manager" v4, store OAMData, up to 10 tries across sessions and 48 h before it gives up; a 429 counts as retryable. So a waiting edit or delete still reaches the server after Teams is quit and started again. OST waits a hold out for these actions within one run only (TASK-1179); at quit a waiting one is gone. OST already keeps a waiting cancel of a scheduled message across starts (desktop/src/scheduled_cancels.rs, TASK-1178) and its unsent messages in the outbox's offline queue (src/api/outbox.rs). Teams' texts for these rows: "Failed to edit." / "Edit failed", "Failed to delete." / "Delete failed".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One store and one runner with TASK-1178's kept scheduled cancels, not a second one beside it; the plan says whether OST's unsent messages (the outbox's offline queue) belong in it, and why
- [x] #2 The store is bound to the account by object id, kept in the profile with mode 0600, and gone at sign-out and when the account is removed
- [x] #3 Per message, edit, delete and undelete never overtake each other; a later action replaces an earlier waiting one of the same kind
- [x] #4 Before a kept edit or delete is sent at the next start, the message is read: changed or deleted elsewhere meanwhile drops ours, never overwriting newer text
- [x] #5 A kept action expires after 48 h as Teams'; a dropped one shows its row as failed with Teams' words (an edit's text still reachable), not nothing
- [x] #6 OST_* tests with two starts in a row, and with another account signing in between (nothing of the first account's is sent), each red-drilled
- [ ] #7 Looked at against the service with two test accounts: quit in a hold with each of the four waiting and start again; the same with an edit made on another client in between; what the service does with the edit time OST judges by
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One store for what waits (user-actions.json): scheduled cancels join it as entries of their own; unsent messages stay in the outbox's queue (files, a row with Retry, their own order per chat).
2. At the next start one runner takes the entries of this account in the order of the presses: reads the message, judges by its edit time, sends, or drops and says so.
3. The failed rows in a chat and in a channel, with the text of an edit back in its box.
4. Tests with two starts in a row and another account in between, each rule red-drilled; then a live look.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1643): an edit, a delete, an undelete or a reaction that still waited at a quit goes at the next start.
- #1: one store and one file, user-actions.json. A scheduled message's waiting cancel is an entry of it and goes through the same runner; an earlier version's scheduled-cancels.json is taken over once and removed. OST's unsent messages stay in the outbox's queue: they carry files, have a row of their own with Retry, and keep their order per chat, while an entry here changes a message the service already has and is judged by reading it.
- #2: kept with the account's id, mode 0600, gone at sign-out, when another account signs in and with teams-cli logout.
- #3: per message in the order of the presses, and before anything pressed on it since. An edit pressed while another of its message still waits takes its place: one request, with the new text. It doesn't when that one is on its way, has a file still to upload, or went out in an earlier run without an answer.
- #4: the message is read first. As wanted already: nothing goes. Changed or deleted elsewhere since the press (by the edit time the service gives): ours is dropped. Not readable: it keeps waiting, and that counts as no try. An edit of ours hands on the edit time it left to what was pressed after it.
- #5: 48 hours and at most ten failed tries (as Teams counts them: a try includes the repeats after a 429), with a rest of a minute after one, doubling to an hour. What is dropped is said once; its row says "Edit failed" or "Delete failed" in a chat, "Failed to edit." or "Failed to delete." in a channel, and an edit's text is back in its edit box.
- #6: the tests start twice in a row and with another account in between (desktop/src/user_actions_left_tests.rs).
- As before: a pin, a rename, a forward, adding or leaving are only told at the next start, not sent. So is an edit with a file still to upload.
- Limits: while what an earlier run left on a message can't go, a new press on that message fails too, so that nothing overtakes it. The failed rows go by the message's id alone, without the chat, as the mark of a refused delete does: two messages with the same id in two chats would both say it. Two OST processes of one profile can still overwrite each other's file.
- After Codex's second finding (a kept edit was judged by one read and built from the next) the replay passes on the edit time it judged by: a second read that differs, or a deleted message, writes nothing. The span between that last read and the write stays: no condition is known that the service takes there.
- Runs in the cloud: kept-edit-main (2026-12-31, the pull request's own head 0edb1a95a9): fmt, check, both clippys and all 7,568 tests of the engine, the desktop and the video effects green, 60 of them for the kept actions. Drills: eight on an earlier main (2026-12-28) and two for the two checks before the write (kept-edit-1231b), each red in the tests that were named before.
Still open, #7, a live look with Test 5 (OST that quits and starts again, and Teams desktop beside it) and Test 4 (the other person):
- quit in a hold with each of the four waiting, start again: one request each, nothing said;
- the same with an edit made on another client in between: ours dropped and said, the newer text untouched, the row's words in a chat and in a channel;
- does the service give back the edit time OST sent with an edit;
- does a delete or an undelete leave a message's edit time alone;
- does a reaction leave it alone, somebody else's too? If one of these three doesn't hold, a kept edit or delete is dropped and said where it could have gone.
<!-- SECTION:NOTES:END -->
