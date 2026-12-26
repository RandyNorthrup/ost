---
id: TASK-0978
title: >-
  A message returned to its open chat box keeps its quote, Urgent and schedule
  in its draft
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-22T10:38:00Z'
updated_date: '2026-12-25T22:30:00Z'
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
<!-- SECTION:NOTES:END -->
