---
id: TASK-1112
title: >-
  One unsent message lives in one box: a chat's window and the main window never
  both hold it
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T16:40:00Z'
updated_date: '2027-01-01T01:34:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A chat open in its own window (the pop-out) and shown in the main window at the same time: the window's box saves the chat's draft (text, pictures, quote) and the main window's box loads that draft when it shows the chat, while the window still holds the message too (its files stay in the window only). The same unsent message is then in two boxes; two Sends put it out twice, or half in each. Seen offline in the box-split scenario on 18792afed and 2306640ee (the given-back message in the pop-out, then the main window opening the same chat); by the code it is in 0.6.0 and 0.6.4 as well (saveDraft has no window guard, loadDraft reads the chat's draft).

Rule: a chat's draft belongs to one box at a time. While the chat's window is open the main window's box does not load that draft, or it shows it and both boxes follow each other as Teams does. Check what Teams desktop does (the same chat in a pop-out and in the main window, text typed in one) in a Teams slot before building.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With a chat's window open, the main window showing that chat never holds a second copy of the window's unsent message (text, pictures, quote, files)
- [x] #2 What Teams desktop does with the same chat in a pop-out and in the main window is checked in a Teams slot; where OST differs on purpose, the task says how and why
- [x] #3 Sending from either box puts the message out once; a QML test covers the window-open case
- [x] #4 The chat's window opens: the unsent message in the main window's box moves into it whole (text, pictures, files, quote, importance, schedule); one the window can't hold whole stays in the main window's box and the window opens empty
- [x] #5 The chat's window closes: its unsent message moves back whole when the main window's box has none for the chat; else nothing is overwritten or lost, and the window's message can be got back (the window opened again, its own row in Drafts), also after a restart; tested
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Each of a chat's two boxes gets a draft of its own: the main window's under the chat's id, as before, the chat's own window's under "{chat};window" (backend_draft_boxes.rs has the rules for such a key).
2. The message moves whole as the window opens and closes (WindowBoxes.qml, move_draft): only into a box that has none, and not at all when it holds a clip or a Loop component.
3. A draft left in a closed window has its own row in Drafts, which opens the window; a start gives it to the main window if that has none for the chat.
4. A message that couldn't be sent is offered to the box it came from first.
5. Teams' one draft for the chat is the main window's, or the window's while the main window has none.
6. Tests: tst_chat_draft_one_box.qml (two real Conversations), chat_window_boxes.test.mjs, draft_keys.test.mjs, backend_draft_boxes_tests.rs; drills for each rule, predicted before the run.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Known from #976 (2026-12-26, coordinator): at a refused sign-in, boxesSaveDue has every chat box save whole (its draft and options). A chat's own window and the main window open on the same chat both do, in no fixed order, so the later write replaces the other's. One box per unsent message (this task) settles it; until then #976 leaves it as it is.

Decided 2026-12-27 (coordinator): one unsent message lives in one box, also where Teams shows it in two. This goes beyond Teams on purpose: a message sent twice helps nobody.

What Teams 26334 does, measured on 2026-12-27 05:50 UTC with the chat's window and the main window both open:
- While both boxes stay as they are, each keeps its own message: text typed in one, and a picture pasted in the chat's window, didn't show in the other (read at 1, 3 and 10 s). The window closed: the main window kept its own. Opened again: the window's text was back.
- It stores one draft per chat all the same. Once the main window's box was built anew (a right click on a message in it and Escape came before), it showed the window's text and picture, and its own text was gone; so it stayed while the window was closed and opened again. The box that saved last wins, and the other's message is lost. That is also how its code reads: one draft per chat, with nothing of a window in its key.

Corrected 2026-12-27: until then this note said the window's text and picture never reach the main window. They do, as above; the reading had been taken from the first minute only.

Measured on 2026-12-28 10:27 to 10:32 UTC (Teams 26334.1708, a test account's own chat), what the note of 2026-12-27 had left open: Teams shows the message in both boxes.
- Text typed in the main window, then the chat opened in a new window: the window shows it (read at 1, 3 and 10 s), and the main window keeps it too.
- More typed in the window: the main window's box, still open, keeps the older text. Once the main window has been to another chat and back, its box shows the window's text.
So Teams has one draft for a chat, each box reads it when it is made, and the box that saves last wins.

Where OST differs on purpose (#2, decided 2026-12-27, reworded 2026-12-28):
- How: one unsent message is in one box. It moves into the chat's window as that opens and back as it closes, so it never stands in both and is never sent twice. Typed in both, both texts are kept, each in its own box with its own draft.
- Why: in Teams the same message can be sent twice, and the box that saves last replaces the other's text, a newer one too.

Not read in Teams: a quote and files. That chat had no message to quote, and the file reading gave no answer in time. They decide nothing here: in OST they move with the text, or the text doesn't move.

Evidence for the ticks (cloud run of 2026-12-28 on this change; QML tests in tst_chat_draft_one_box.qml, two real chat views and their boxes):
- #1: test_the_main_window_holds_no_second_copy_of_the_windows_message, test_the_window_takes_the_message_whole (text, picture, quote, two files), test_files_given_back_meanwhile_move_too, test_a_calls_chat_pane_follows.
- #3: test_the_window_takes_the_message_whole and test_the_message_goes_back_whole send from the window and from the main window: one message each, and a second Send in either box puts nothing out.
- #4: the same two, with the chat shown and with another one shown; test_what_cant_move_whole_stays, test_a_clip_left_with_its_chat_stays and test_a_draft_that_cant_move_leaves_the_box_whole for what stays.
- #5: test_the_message_goes_back_whole, test_typed_in_both_neither_replaces_the_other, test_a_box_with_no_text_is_not_written_over; its own row that opens the window: chat_window_boxes.test.mjs; after a restart: a_start_gives_a_windows_draft_to_the_main_window_if_it_has_none and a_chat_has_one_place_at_a_start (backend_draft_boxes_tests.rs).
- Drills, predicted before the run: 13 faults in the QML half and 8 in the Rust half, each red in its own tests only.

Not checked live: the two boxes in the running app. OST would have to be signed in with a test account, which takes a person. What is shown here rests on the tests above, with two real chat views and their boxes, and on what was measured in Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A chat open in a window of its own has two message boxes, and each now has a draft of its own. The unsent message moves whole into the window as it opens and back as it closes, only into a box that has none; what cannot move whole stays where it is. Typed in both, both texts are kept, the window's under its own row in Drafts, also after a restart. A message that could not be sent is back in the box it was sent from. Teams' service takes one draft for a chat: the main window's, or the window's while the main window has none. This differs from Teams on purpose, where both boxes show the message and it can be sent twice.
<!-- SECTION:FINAL_SUMMARY:END -->
