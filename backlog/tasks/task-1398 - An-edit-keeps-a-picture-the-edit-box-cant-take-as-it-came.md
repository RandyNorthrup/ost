---
id: TASK-1398
title: An edit keeps a picture the edit box can't take, as it came
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-28T10:18:00Z'
updated_date: '2026-12-28T10:18:00Z'
labels:
  - compose
  - pictures
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Editing your own message with a picture the edit box can't take (one another app posted, a hostedContents picture, or a Teams picture without a usable id) shows an empty frame for it, and the edit can't be saved while the frame is there. The same holds for a scheduled message's edit. The picture should stay in the message as it came, unless you take it out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Such a picture stands in the edit box as a frame of its own size, named for a screen reader, wherever it stands in the message
- [x] #2 Done puts its original tag back byte for byte; deleting the frame removes the picture
- [x] #3 It goes only into an edit of its own message, and still counts as lost everywhere else
- [x] #4 A greater-than sign inside a quoted attribute doesn't end a tag, and no message makes the reading slow
- [x] #5 An edit that kept a picture and was cut off by a quit is known as saved at the next start
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The edit form holds each picture it can't take as a kept item: its original tag, stamped with its message, and a frame in its place.
2. Done puts the tag back; the one reader of a box's pictures gives a kept item only to an edit of its own message.
3. Tags are read to their real end, quoted attributes included, by one linear reader.
4. The print an edit leaves for the next start is the same with and without a kept picture.
5. Tests for each, each with the fault that turns it red.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: messages_edit_form_tests.rs a_kept_picture_stays_wherever_it_stands (four kinds of picture, in the middle, at the end and alone, from a chat's page and as a scheduled draft) and an_edit_sends_back_a_picture_it_cant_take (the frame's size); tst_edit_pasted_picture.qml (the screen reader's name: Teams' word Image and the picture's description).

#2: the same tests compare the tag that is sent byte for byte; rich_text_edit_table_tests.rs every_edit_form_saves_as_it_came takes every edit form through the box's own document and export, untouched and with a word typed; a_cut_picture_refuses_its_edit_until_its_stand_in_goes for a tag that isn't one whole img.

#3: a_kept_picture_goes_only_into_its_own_messages_edit, a_scheduled_messages_kept_picture_goes_with_its_edit, every_way_reads_the_list_through_the_one_reader.

#4: a_greater_than_in_a_quoted_value_keeps_the_tag_whole, a_greater_than_in_an_alt_keeps_the_picture_whole_for_its_edit, a_comment_with_a_quote_hides_nothing_after_it, and reading_tags_is_linear_on_unclosed_quotes, which counts the bytes read.

#5: an_edit_that_kept_a_picture_reads_as_saved_after_a_restart.

Seen red: 20 faults, one at a time, with the tests each must turn red written down before; all as written (cloud run t978a). The message's id left out of the print: only #5's test (t978b). The whole test set at t978b: 1794 desktop and 5227 engine tests, 0 failed, clippy clean.

Not tried: an edit of such a message in the running app against Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Editing your own message no longer stops at a picture the edit box can't take: the picture stands in the box as a frame and goes back into the message as it came, for a sent and a scheduled message. Deleting the frame takes it out. Received messages are read by the same rule for where a tag ends, so a greater-than sign inside a quoted attribute no longer cuts one. Not tried in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
