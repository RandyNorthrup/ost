---
id: TASK-0442
title: 'Post view: deleted replies show Teams'' tombstone row'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:49:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported 2026-12-02 by the day's agents: Teams shows "This message has been deleted." rows in a channel post's thread (for example TASK-0420's post "OST TEST 420 post for reply compose tests" in OST Test Team > OST test channel), and OST's post view (See details, thread windows) doesn't.

Teams 26304 on winpc (ost-test1, a 588 wide pop-out of that post, 2026-12-02): the thread ends with reply 1796163819669 as a tombstone row: 38 tall, the italic 14/20 "This message has been deleted." 48 in and 9 down, no picture, name or time.

Built so far: tombstones are kept for post threads (api::messages::keeps_tombstones, load_thread) and PostThread draws a tombstone row (TASK-0409, TASK-0416/0418).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A deleted reply in a post's thread shows as Teams' tombstone row in the post view and a thread window, checked side by side with Teams on the TASK-0420 thread
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the tombstone rows in Teams' thread (winpc pop-out, CDP) and what the service returns for that thread.
2. Find why OST's post view has no row for them.
3. Fix, unit test, live check against Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (ost-test1, my own 588 x 493 pop-out of the TASK-0420 post "OST TEST 420 post for reply compose tests", OST test channel), read over CDP: the thread ends with reply 1796163819669 as "This message has been deleted." (38 tall, italic 14/20, 48 in and 9 down, no picture, name or time). Its React props: a ReplyChainMessage from OST Test 1 with draftId 1796163819669, scheduledSendTime 2026-12-02T16:00Z and deleteTime: the scheduled reply TASK-0424 made in Teams and then deleted. The main window's posts list shows it too ("Open 11 replies" counts it).
- The service doesn't have it: the reply chain and the channel, read raw as OST Test 3 and as ost-test1 (examples/raw_messages on testpc1), have no message 1796163819669, while they do return every server tombstone (OST shows those already, TASK-0409/0410). Teams keeps its own copy of a deleted scheduled reply in the thread. Confirmed by scheduling a reply in my pop-out ("OST TEST 442 scheduled reply in a narrow window") and deleting it with ··· Delete: a second tombstone row (1796202811578, again a draftId with deleteTime) took its place, no Undo.
- Fix (backend): cancelScheduled keeps a channel reply's tombstone (deleted_drafts: draft_tombstone from the scheduled entry, id = the draft id, which is when it was made, as Teams' copy has it), and with_lies / with_thread_lies add it to the channel's list, the channel window and the post's thread in its place by id (with_deleted_drafts). For the session only (Teams keeps it in its local store). Unit test a_deleted_scheduled_reply_leaves_its_tombstone_in_its_thread.
- Live (testpc1 WSL, this branch's harness build, OST Test 3, --post-view-check=schedule): scheduled "OST TEST 448 scheduled reply in a narrow window" on the TASK-0420 post, cancelled it (SC after []), then the 588 x 493 thread window, the post view and the posts list each end with the tombstone row: 38 tall, text 9 down, mine, no Undo (pvcheck-window-after.png), as Teams' row.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The rows Teams shows as "This message has been deleted." in TASK-0420's thread are scheduled replies that were deleted: Teams keeps its own copy of a deleted scheduled reply in its thread (a ReplyChainMessage with draftId and deleteTime). The service never returns it, which is why OST's post view had no row. Every server tombstone already showed.

Changes:
- backend: cancelScheduled keeps a channel reply's tombstone for the session (deleted_drafts, draft_tombstone); with_lies and with_thread_lies add it to the posts list, channel windows and the post's thread in its place (with_deleted_drafts). No Undo, as in Teams.
- Unit test a_deleted_scheduled_reply_leaves_its_tombstone_in_its_thread; harness --post-view-check=schedule.
- Spec: messages-and-composer (scheduled messages).

Checked side by side with Teams 26304 on winpc (my 588 x 493 pop-out): after cancelling a scheduled reply OST's thread window, post view and posts list end with the 38 px tombstone row, as Teams' do.

Not verified: how long Teams keeps the row (it is in Teams' local store; the one TASK-0424 left was still there the next day). OST keeps it for the session. A deleted scheduled post (not a reply) wasn't checked in Teams, so OST leaves none.
<!-- SECTION:FINAL_SUMMARY:END -->
