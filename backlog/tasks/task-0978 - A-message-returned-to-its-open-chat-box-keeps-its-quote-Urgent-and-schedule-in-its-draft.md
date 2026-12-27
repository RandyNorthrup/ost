---
id: TASK-0978
title: >-
  A message returned to its open chat box keeps its quote, Urgent and schedule
  in its draft
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T10:38:00Z'
updated_date: '2026-12-26T23:42:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the Codex review of #864 (the v0.6.1 merge into main); shipped in v0.6.1. A message with pictures whose upload fails while its chat is open comes back in the box through compose_returned (ChatBackend::rich_failed), in QML only: the chat draft does not get its quote, importance or schedule. draft_options_from_box only updates a draft that already carries options, and the box autosave has usually removed the original draft by then, so after switching chats or a restart the text and pictures come back without them, and a scheduled message sends at once (sent early) and loses its quote. The closed-chat path is fine (returned_draft). For 0.6.2, with a table of every path that puts a message back in a box (picture upload failed, send failed, refused Send, quick message, new chat first message, clip) against chat open or closed, after switching chats and after a restart.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A message whose pictures could not upload while its chat is open keeps its quote, importance and schedule in its draft: after switching chats and after a restart they are back with it
- [ ] #2 Every path that puts a message back in a box keeps its schedule and quote, open or closed, after switching chats and after a restart, or the box says it lost them
- [ ] #3 A message that was scheduled and lost its time never goes out at once without the user seeing it: the box says the schedule was lost
- [x] #4 A test per fixed path, each with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing sweep 2026-12-24: #1 and #4 on main (309bd4646, d5ce40ee9): backend_net_tests.rs::an_open_chats_returned_message_keeps_its_options_in_its_draft, tst_compose_send.qml::test_a_refused_messages_options_are_kept_in_its_draft, tst_box_kept_with_its_chat.qml; drills on PR #870. Not proven: #2, a quote alone with no draft is dropped silently (keep_draft_options needs a draft, backend_chat.rs:11087-11097); #3, a message with files and a schedule goes at once while the box shows its time (ComposeSend.qml:39 sets scheduleAt 0 with files; ComposeBox.qml:3458-3467), with no word (reported to the coordinator 2026-12-24).

Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #2 NOT BUILT: keepOptions/options_into_drafts keep nothing when the chat has no draft (a quote alone returns '' silently; test_a_schedule_with_no_draft_to_keep_it_is_said asserts the silence for Urgent). #3 partly fixed (filesWithSchedule/windowSchedule refusal b3663b65a, tested; main-window refused path says so) but keepOptions' result is dropped on a chat switch (Conversation.qml:1783), in saveDraft (1887) and on a refused thread reply (7832): files + schedule, no text, switch away and back, Send sends the files at once.

meetx, 2026-12-25: found on v0.6.6 and 0.6.7. Files (or a card) plus a schedule with no text: a chat switch kept the files in KeptBoxes but dropped the time, because options_into_drafts keeps options only in an existing draft. Back in the chat, Send sent the files at once. This has happened since v0.6.2; from v0.6.4 the filesWithSchedule refusal no longer caught it. Fixed for 0.6.8 on rel068-0978 (d18992362): BoxCard.leaveOptions keeps the quote, delivery option and time with the kept box, and arriveBox restores them with the draft's own winning. A time that passed while away is restored and refused at Send. Tests: tst_box_keeps_its_time_over_a_switch (a real Conversation on the mock backends) and box_card.test.mjs. Red drills d1-d4 were RED via drill-verdict. Carried to main on task-0978-fwd. Its changelog comes with 0.6.8's merge-back.

Built so far (#1010): forward of 0.6.8's f54df1c73 (ci, 2026-12-26): a box with files or an app's card and a time but no text keeps its quote, delivery option and time over a chat switch in the same kept entry as its files (BoxCard.leaveOptions), so back in the chat Send refuses files with a schedule instead of sending them at once; a time that passed while away doesn't send at once. Tests: tst_box_keeps_its_time_over_a_switch.qml (5), box_card.test.mjs "a box's quote, delivery option and time leave with it", backend_net_tests.rs's order check. This is one more path for #2 and #3 (a chat switch, an open box); after a restart and the other paths they stay open. On main only (Codex on #1010): a draft that held those options at leaving and is still there is right about them as a whole, so a time or quote another view of the chat cleared stays cleared; a draft that came later (another device's, its text alone) or one that is gone takes nothing away, and the options come back with the files (tst_box_keeps_its_time_over_a_switch.qml: test_a_drafts_cleared_time_and_quote_stay_cleared, test_a_later_draft_without_options_keeps_the_boxs_time, test_text_files_and_a_time_come_back_whole, test_a_gone_draft_leaves_the_time_with_the_files). 0.6.8 still restores them over a held draft's cleared ones (at worst a refused Send or a quote back in the box); no hotfix for that alone.
Codex on #1010, second round (ci, 2026-12-26): the kept box's options were restored as if a draft had brought them, so another device's draft arriving later (onDraftArrived → loadDraft) cleared them with it and the files went at once; and the kept quote came back without the meeting's masking. Now arriveBox restores them as the box's own (sendOptionsFromDraft as loadDraft left it), writes them into a draft there on return that didn't hold them (keepOptions), and takes the quote through ChatBackend.shownQuote (identity_mask::shown_quote_json, right at every moment). A kept box's card (the user's own picked card) and its files' reshared and conflict records name no one in the chat, so they need no masking.

A time set in a box with files and no text, path by path (Conversation.qml):

| Path | The box's time |
|---|---|
| Leaving the chat (onChatIdChanged, leaveBox) | Cleared from the box on purpose: it goes with the kept box, and with the chat's draft when there is one |
| Back in the chat (arriveBox) | Kept: back from the kept box, unless a draft that held it at leaving is still there; then the draft's, cleared only if it was cleared there |
| Another device's draft arriving (onDraftArrived → loadDraft, the box unchanged) | Kept: the box's own options never count as a draft's, so loadDraft doesn't clear them; a draft's own go and come back from the new draft, which keeps this device's (taken_draft) |
| A held first message back (restoreFirstMessage) | Kept: restoreSendOptions never clears; the message's own time takes its place only if it has one |
| A returned message, nothing typed since (returnToBox) | Kept, or the returned message's own time in its place; never cleared |
| A returned message after text typed since (returnToBox) | Kept: the box's own stay |
| Teams' "Saved draft": Use this version or Discard (onConflictResolved) | Kept: saveDraft first writes the box's options into the draft; the version taken keeps this device's (taken_draft); Discard leaves the local draft; then onDraftArrived as above |
| A draft that held it, cleared in another view (loadDraft) | Cleared on purpose |
| OST started again | Not kept: kept boxes are in memory; the box said so when the chat was left ("Its scheduled time stays only while this chat is open") |

Tests (tst_box_keeps_its_time_over_a_switch.qml): test_a_draft_arriving_after_the_return_keeps_the_boxs_time, test_a_second_draft_arriving_keeps_the_boxs_time (Send refuses in both), test_the_kept_quote_comes_back_as_the_chat_allows_now; backend_identity_mask_tests.rs: a_kept_boxs_quote_is_masked_as_its_chat_is_now. 0.6.8 has the first case too (its arriveBox is the same), a narrow window: a known gap for a 0.6.9 if one comes.

State check 2026-12-26 (main 169e81628): #2 and #3 still open after #1010.
- #2: a quote or delivery option alone, with no draft, is dropped without a word when the chat is left or OST restarts (ComposeSend.qml keepOptions returns words only for a time; tst_compose_send.qml test_a_schedule_with_no_draft_to_keep_it_is_said asserts that silence).
- #3: over a chat switch a message with a lost time no longer goes at once (tst_box_keeps_its_time_over_a_switch.qml), but the sentence keepOptions gives for a lost time is only used at Conversation.qml:7949; the calls at 1811, 1925, 1950, 7546 and 7928 drop it.
Needs code and tests, no slot.
<!-- SECTION:NOTES:END -->
