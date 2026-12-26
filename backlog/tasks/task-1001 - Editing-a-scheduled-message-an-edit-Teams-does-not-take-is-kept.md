---
id: TASK-1001
title: 'Editing a scheduled message: an edit Teams does not take is kept'
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T16:42:00Z'
updated_date: '2026-12-26T11:04:00Z'
labels:
  - compose
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Saving the edit of a scheduled message sends it to Teams' drafts. When that request fails (offline, throttled, refused), OST shows "Failed to edit scheduled message" and the edit box has already closed: the edited text is gone, though the message stays scheduled as it was.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An edit of a scheduled message that Teams does not take comes back in its edit box (in a chat, the threads pane, a thread window and a channel post), with its text, pictures, quote and time as edited
- [ ] #2 The scheduled message stays as it was until an edit is taken
- [x] #3 A test fails the request (offline and 429) and finds the edit back in its box
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: not on main or release/0.6.4: a refused edit only sets "Failed to edit scheduled message" (backend_chat.rs:8472-8474); the edit is lost. No test.

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 NOT BUILT: edit_scheduled's Err arm only sets a status; the edit box closes at Done; edit_drafts.rs EditBack (the kept-edit work) isn't used for scheduled edits. #2 NO TEST (one PUT, fe743c259); live: OST Test 1 edits a scheduled message offline, OST and Teams web still show the old text and time. #3 NOT BUILT.

meetx, 2026-12-25: found on v0.6.0 to 0.6.7. A refused, throttled or offline scheduled edit closed its box at Done and left only the status line 'Failed to edit scheduled message', so the words were gone. Fixed for 0.6.8 on rel068-0978 (6a47ac42d). The edit is kept in edit_drafts.rs as an EditBack, by its row id 'scheduled:<id>' with its conversation. Edit brings it back, the kept time only while it's still ahead. The toast uses Teams' title. If the message goes first, the words go back to the chat's box with the delivery option and no time; 'gone' means emptied in the drafts list, or a whole list lacks it after its own time, and a 404 decides nothing. Deleting the message in OST drops the kept edit. Rust tests in edit_drafts_tests, QML tests in tst_compose_edit_draft. Red drills r1-r8, d5 and d6. Known limit: an answer lost after the service saved the edit (a timeout) leaves the edit kept even though it was saved; nothing is sent twice by itself. Open: a file added in a scheduled edit is silently not sent, and a scheduled message Teams made with files would lose them in any OST edit (edit PUTs a whole body without properties.files). Asked the coordinator.

Backlog collection 2026-12-25 (meetx): not a duplicate of TASK-0999 (the first schedule send failing); this one is an edit of an already scheduled message. Both stay.

Built so far (#1011): forward of 0.6.8's f88201a93 and its review rework (ci, 2026-12-26): a scheduled message's edit that isn't saved (refused, throttled, offline) is kept as the message's edit draft (edit_drafts) by its row id, and Edit on it brings back its words, pictures, quote and time; the notice keeps Teams' words and says how to get it back. If the message goes out or is deleted first, the kept words go back into its chat's box as a draft with no time and the person is told; the message counts as gone only when the drafts list shows it emptied or a whole list lacks it after its time (a 404 decides nothing). Tests: edit_drafts_tests.rs (an_edit_not_saved_is_kept_until_saved_cancelled_or_signed_out with a scheduled message refused with 429 and offline, a_gone_scheduled_messages_edit_comes_back_as_a_draft_with_no_time, a_scheduled_edits_time_goes_with_what_done_sent, a_scheduled_message_is_gone_only_when_the_list_says_so, only_gone_scheduled_messages_edits_are_taken), drafts_net_tests.rs (the drafts list read), tst_compose_edit_draft.qml (the kept edit comes back with its time; a passed time keeps the message's own). Open: #1's threads pane, thread window and channel post are not checked one by one, so the criteria stay unticked.

State check 2026-12-26 (main 574489ec3): #3 ticked: desktop/src/edit_drafts_tests.rs an_edit_not_saved_is_kept_until_saved_cancelled_or_signed_out fails the scheduled edit's request with 429 and with no network and finds the edit kept by its row with its time (scheduleAt), and desktop/tests/tst_compose_edit_draft.qml test_a_scheduled_messages_kept_edit_comes_back_with_its_time finds a kept edit back in its box with its time; both on main, red-drilled on 0.6.8 (r1-r8, d5, d6). #1 open: the chat's box is tested; the threads pane, a thread window and a channel post aren't checked one by one. #2 open: no test reads the scheduled row after a refused edit (still its old text and time); the live check of 2026-12-25 (offline edit, OST and Teams web kept the old text and time) was before the fix.
<!-- SECTION:NOTES:END -->
