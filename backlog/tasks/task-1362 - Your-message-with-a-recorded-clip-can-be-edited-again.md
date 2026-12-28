---
id: TASK-1362
title: Your message with a recorded clip can be edited again
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T23:52:00Z'
updated_date: '2026-12-28T00:37:00Z'
labels:
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Editing your own message that has a recorded video clip (with text or without): the edit box showed an empty frame for the clip, and Done refused the edit ("a picture in this message can't be sent") until that frame was deleted. Deleting it saved the edit and kept the clip, so nothing was lost, but nothing said so. Since 0.6.7.

The edit form gives a picture the box can't take (one without a usable id) a frame that stops the edit from losing it unsaid (TASK-1071, TASK-1108). A clip's place in the message is marked the same way and has no picture id either, so it got such a frame. A clip isn't the box's at all: the edit box shows it apart, with a way to remove it, and the edit puts it back where it was.

Found in the code while another change to the edit form was rebased (2026-12-27).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The edit box has no frame for a recorded clip: a clip alone, with text, and next to a picture that does get one
- [x] #2 Your message with text and a clip is saved after an edit of its text, the clip where it was
- [x] #3 Tests for both, red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The edit form skips a clip before it looks for a picture's id.
2. Tests: the edit form of messages with a clip; the captured message with text and a clip, its text edited and saved; the check Done asks.
3. Red without the change, in a cloud container.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (cloud run t1362, 2026-12-28, on a9a8cbf51: cargo check and both Clippy runs clean, 557 tests around messages and the desktop's chats, 0 failed):
- #1: a_clip_is_never_a_kept_picture (a clip alone, with text, next to a picture the box can't take: 0, 0 and 1 frames).
- #2: an_edited_text_keeps_the_clip_above_it (the message as Teams sent it, its text changed and saved: the clip once, above the text, its reference kept) and an_edit_of_a_message_with_a_clip_isnt_refused (what Done asks before it saves).
- #3: with the clip not skipped, exactly these three tests go red, the last one with the refusal the user saw.
Not tried in the running app against Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The edit form skips a recorded clip's place in the message before it looks for a picture's id, so a clip no longer gets the frame of a picture the box can't take, and the edit is no longer refused. The clip itself stays editClip's: kept where it was, or removed there. Three tests, red without the change.
<!-- SECTION:FINAL_SUMMARY:END -->
