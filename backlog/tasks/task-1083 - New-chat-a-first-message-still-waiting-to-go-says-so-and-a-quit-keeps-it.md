---
id: TASK-1083
title: 'New chat: a first message still waiting to go says so, and a quit keeps it'
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-24T07:06:00Z'
updated_date: '2026-12-26T23:51:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A New chat form's second and later messages wait in Main's in-memory queue for the chat's box (Conversation.sendKept): one with a clip until the box holds nothing of yours, the others while you write in the box. Nothing on screen says that a message you already pressed Send on hasn't gone, and a quit loses the queue.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While any first message waits for a chat, that chat shows a line above its compose box, A message is waiting to be sent, gone once none waits
- [ ] #2 On quit, messages still waiting go into the New chat form's draft or the chat's draft (with their files and clip) instead of being lost; checked with a restart
- [ ] #3 QML tests for the line and for the quit path, each with a red drill
- [ ] #4 Messages restored after a restart are held, never sent by themselves: when their chat is open and its box is empty, the first goes into the box and goes only when you press Send, then the next; the chat's own draft is never touched
- [ ] #5 Held messages show their own line above the compose box (e.g. A message wasn't sent before OST closed) while any is there
- [ ] #6 A QML test of the restart: zero sends without a press, red when restored messages are queued to send
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Part 2 (#2, #4-#6), main only, its own PR after #1's. Design agreed with the coordinator 2026-12-25.

1. Store: a file of its own, `held`, beside drafts.json in the profile's state folder (owner-only, written whole and atomically, with the account MRI checked as for the outbox and drafts). Not in drafts.json: it is read as chat id -> Draft, and an entry of another shape would fail an older version's whole read on a downgrade. Registered in three places: PROFILE_STATE_STEMS (profile removal, sign-out), the start sweep's own files (backend.rs clean_up_account_files), and account_files.rs all_profiles_state (the old shared folders' sweep: names starting "held" too). A held file that can't be read stops the sweep as drafts and outbox do (state_text None); tested.
2. Items: an id, text, html, media, importance, files (local paths), cloud lines, the clip (path, thumb, size, spec; id and url once stored), written_ms, the account, and where it goes: a chat id, or for a chat not made yet its people and topic. Written on every change, not only at quit.
3. What becomes an item: Main's firstMessages queue; NewChatFirstMessages.waiting and .held (no chat yet); FirstMessageClip's held first message with send, and ClipBoxes.discardAll's keep box (a clip whose Send was pressed while it was being stored: TASK-0973 #5).
4. Clips: a held item's recording isn't deleted at quit, and the sweep keeps it because the held file names it. Missing at restart: the item comes back without its clip and says so; text and files stay. A local file gone at restart is named in the box; the item stays held.
5. Restart: nothing goes by itself. An item with a chat: when that chat is open and its box is empty, the first item goes into the box and goes only at Send, then the next; a chat with its own draft keeps it untouched, and the item waits behind it. Line over the box while any is held: "A message wasn't sent before OST closed", read out once. An item with no chat yet goes back into the New chat form with its people and topic, as givenBack does; no chat is made by itself. If that chat was made just before the quit, sending again from the form can make a second group chat with the same people (a 1:1 opens the same chat).
6. In the box: the item is marked as in the box; its text is then also saved as the chat's draft as you type. After a crash such an item comes back once: files, clip and pictures from the item, the text from the chat's draft if there is one, else the item's.
7. Handover, so nothing goes twice: a text or clip message goes through the outbox. Its entry is written with the item's id, then the item is deleted; at start every item whose id the outbox holds is dropped. Files go without the outbox (send_files_in uploads and posts directly): such an item is deleted when the post succeeds. A crash after the post and before that leaves it held, shown in its box, never sent by itself; a crash before the post brings it back whole (the same question as for any file send in a crash).
8. Sign-out: the held file goes with the profile's state files (sign-out here, a teams-cli logout seen at start), recordings with the account's folder; nothing is written after a sign-out (the drafts' seal). Another account's file is left alone.
9. Tests (QML and Rust), each with a drill:
   - #6: a restart with an item for the open chat and an empty box, zero sends without a press; drill: items fed back into the send queue.
   - A chat with its own draft: untouched, the item waits.
   - A crash with the item in the box: exactly one message comes back, the last typing included.
   - The outbox handover: an item with an outbox entry is dropped at start, one without isn't.
   - A chat not made yet goes back to the form.
   - The sweep stops on an unreadable held file and keeps a recording it names.
   - Sign-out removes the file.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decided with the coordinator (2026-12-24, plan on 0.6.5's send paths): #1's line counts only Main's queue (firstMessages.queues), not a message held for its clip (the clip card shows its own state). #2's waiting messages are kept as a stored list per chat in the account's drafts file (text, formatting, pictures, files, cloud files and the clip with its recording), never in the chat's own draft, under the account they were written in. After a restart they are held (#4, #5): someone who quit yesterday doesn't expect a message to go out when OST starts. Built after the 0.6.5 merge-back.

- #1 built (2026-12-25): "A message is waiting to be sent" over the open chat's compose box while Main's queue holds any for it, gone once none does; a screen reader hears it once as it comes. Teams has no such line, as it keeps no such queue. tst_first_message_waiting_line.qml, four drills red. #2 and #4-#6 come after the merge-back.

- Part 2 design decided (2026-12-25, coordinator): the kept list goes in its own `held` file beside drafts.json, not in the drafts file as the note above says: drafts.json is read as chat id -> Draft, and an entry of another shape would fail an older version's whole read on a downgrade. The plan has the rest.

- 2026-12-25, part 2 on task-1083-held (local, under review): the account's held file (held.json, owner-only, swept and removed with the other state files) keeps what waits in a run, written on every change. After a restart nothing is sent by itself: a chat's held messages go into its box one at a time (never over the chat's own draft, one that arrives later included), and only Send sends them, under the item's own id as the client message id, so the outbox's copy lets it go. A message for a chat not made yet is shown in the New chat form ("This message wasn't sent before OST closed.") and stays held until it's sent or deleted there.
- Known and accepted: files that were being posted when OST died may already have gone and still come back as not sent (a separate task covers that).

2026-12-26 (finisher), #1: branch task-1083-waiting-line-r1, rebased onto main 07b85002e (one conflict in Main.qml's Conversation, both properties kept).
- tst_first_message_waiting_line.qml: 4 passed. Three of its four drills run again on the rebased branch, each red at its predicted assert (any chat's queue, typing row on the line, no line). The fourth (announced on every change) was red on the branch before the rebase only.
- All 172 QML test files on GitHub (Qt 6.10.2) passed (run 52022686446), on a test tree with this and three other finished branches merged. No Rust line changed. qmllint: no category higher than on main (this machine's).
- #1 stays open for a look in the real window: the test uses the real Conversation with a queue handed to it; Main.qml's line that hands it the queue is read, not tested.
- #2 and #4-#6 come on a branch of their own.

- Built so far (#1086): #1, the line over the box, and the line's half of #3. #1-#6 stay open: #1 for the look in the real window, #3 for its quit half, #2 and #4-#6 for the second part.
<!-- SECTION:NOTES:END -->
