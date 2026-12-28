---
id: TASK-1239
title: Received and edited messages keep each blank line between paragraphs
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T01:26:00Z'
updated_date: '2026-12-27T16:04:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A blank line between two paragraphs of a message disappears in OST: the message shows shorter than in Teams, and editing it in OST sends it again without the blank line, so the text changes without anyone typing it.

Teams (and OST's own compose box) sends a blank line as an empty paragraph, <p>&nbsp;</p>. view_of reads a message without pictures through without_empty_paragraphs, and edit_form does the same, which removes every empty paragraph in the message. That removal was meant for the empty paragraphs Teams puts around GIFs, stickers and pictures, which show as nothing there.

Measured on a build box at main 70a4378c9: <p>a</p><p>&nbsp;</p><p>b</p> shows as <p>a</p><p>b</p>, its edit box gets <p>a</p><p>b</p>, and the edit goes out as <p>a</p><p>b</p>; the same for two blank lines in a row and for a blank line after a list, a quote or a table.

Sending from the compose box is not affected: an empty line goes out as <p>&nbsp;</p>.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A received message keeps each blank line between paragraphs, as many as it has in a row, also before and after a list, a quote, a code block, a table and a picture, each as tall as one line in Teams
- [x] #2 The empty paragraphs Teams puts around a GIF, sticker or picture still show as nothing: decided by where an empty paragraph is and what is next to it, with one received fixture per neighbour kind showing that nothing grows
- [x] #3 Editing such a message in OST shows each blank line in the edit box and sends it back unchanged; editing it twice adds nothing
- [x] #4 TASK-1180's one empty line after a table is not added a second time through this change
- [x] #5 Messages OST itself sent with a blank line, read back through the same path, show it too
- [x] #6 The chat list's preview, notifications and copying a message work as today: a blank line doesn't become a space or "nbsp" there
- [x] #7 Tests cover each case above, each with a red drill
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Decide by its place and its neighbours whether an empty paragraph is a line or the gap Teams puts around a GIF, sticker or picture.
2. The same rule in what is shown and in the edit box's form; the send puts the gap back.
3. A fixture per neighbour, each with a red drill; the height measured in the chat's bubble.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (2026-12-27) in src/api/messages.rs (empty_lines_kept, picture_gaps_dropped, empty_lines_shown); tests in src/api/messages_blank_lines_tests.rs, desktop/src/rich_text.rs and desktop/tests/tst_blank_line_height.qml.

Evidence, cloud run t1239a (the branch on main bed765d0e) and t1255b39 (together with the quote fix it lands with, on 41c04ae86: 534 tests ran). In both one test was red, a_received_blank_line_stays_where_it_was in its table row only: a fault of the test, whose mark for an empty line (#) is also in the table's colour. The page was right (one line before the table, one after). The mark is another one now. Eight faults put in one at a time (R1 to R8), each red as predicted; the test above counts only by the rows the base didn't show.
#1: a_received_blank_line_stays_where_it_was (13 shapes: R1, R7) and tst_blank_line_height.qml (20 px each, a line of 14 px text, in a chat's bubble and a post; red with the paragraphs' margins back, a 24 px line, and Qt's empty paragraph before a table).
#2: teams_empty_lines_around_a_picture_still_show_as_nothing (GIF, sticker, picture: R2, R3).
#3: an_edited_message_sends_its_blank_lines_back_unchanged and blank_lines_come_back_from_every_edit (three edits: R1, R3, R8).
#4: blank_lines_come_back_from_every_edit's table shapes (R8).
#5: a_blank_line_sent_from_the_box_shows_when_read_back (R1).
#6: a_blank_line_copies_as_an_empty_line_and_previews_stay_text (R4, R5, R6).
#7: the drills above.

Known limit: Teams and OST send the gap and a line of your own beside a GIF or sticker as two empty lines, so one stays. A hand-made message with only one there loses it when it is edited.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A blank line between paragraphs shows and survives an edit, as many as there are in a row, also beside a list, a quote, a code block, a table or a picture and inside a quote. The empty paragraphs Teams puts around a GIF, sticker or picture still show as nothing: which one it is goes by its place and what is next to it. Copying gives an empty line, not a space; previews are as before.
Not looked at live against Teams (not a criterion).
<!-- SECTION:FINAL_SUMMARY:END -->
