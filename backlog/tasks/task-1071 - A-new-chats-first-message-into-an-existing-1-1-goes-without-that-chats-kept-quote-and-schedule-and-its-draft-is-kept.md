---
id: TASK-1071
title: >-
  A new chat's first message into an existing 1:1 goes without that chat's kept
  quote and schedule, and its draft is kept
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T06:23:00Z'
updated_date: '2026-12-27T20:21:00Z'
labels:
  - compose
  - new-chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). When the New chat form's first message goes into a 1:1 that already exists, opening that chat loads its kept draft's quote and schedule into the main box (Conversation.qml:1310-1318, :1667-1679). adoptAndSend replaces only the text, pictures, importance, files and clip (:1112-1116), so the message goes with the old draft's quote and is scheduled for the old draft's time (ComposeSend.qml:39, :135-138). The form offers neither. The draft's own text is overwritten.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The first message from the New chat form goes with only what the form set: no quote and no schedule from the chat's kept draft
- [x] #2 The chat's kept draft (text, quote, schedule, files) is still there after the form's message has gone
- [x] #3 Tests: an existing 1:1 with a draft holding a quote and a schedule; the form's message goes at once without the quote, and the draft is unchanged. Red without the fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Send the New chat form's first message beside the chat's box, with only what the form set, and tell the backend that it isn't the chat's draft.
2. A message that waits for its clip is held beside the box; if it can't go it comes into the box ahead of the draft, and at a quit its text goes ahead of the draft.
3. Tests with a kept draft that has text, a quote, a time and a delivery option, each red without the fix.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed in the code (coordinator, 2026-12-24); not yet reproduced live.

- 2026-12-24: the fix (9d2561163, 9ef847728, db3b72434) was taken out of 0.6.5 (revert 7594aa45f on the release collection): 0.6.4's behaviour stays for that version. Codex on #939 found two ways it lost work, both from the guard that keeps the chat's own draft while the first message waits for its clip:
  - Leaving the chat records the chat's own draft JSON as the held message's draft (FirstMessageClip.leaving); when the clip is up, sendHeld sees it unchanged and calls setDraft(chat, ""), deleting an unrelated draft.
  - The guard stops the timer's and the quit's saves while the clip renders or uploads; a quit then loses the message's text and pictures (0.6.4 kept them as the chat's draft).
- Design for the redo (on main, as new commits after 0.6.5's merge-back; the merge-back carries the revert): while a first message waits for its clip, the chat's KEPT draft is the message followed by the own draft (as returnToBox orders them), saved at once in adoptAndSend. Went or refused: putOwnBack saves the own draft alone again. Left the chat: the held message carries a flag "own draft set aside" with that draft; sendHeld puts the own draft back instead of setDraft(chat, ""), and clears as before only when there was none.
- Tests: own draft yes/no x stays/leaves/quits/refused, the kept draft read after every step; red drills for each.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): stays To Do: its code (9d2561163, 9ef847728, db3b72434) was taken out of main again by 0.6.5's merge-back (7594aa45f, "Take TASK-1071 out of 0.6.5"), so main has none of it; the redo described above is not started.

Built anew (2026-12-27), not as the redo above: the form's message no longer goes through the chat's box when a draft is kept there, so nothing has to be set aside and put back. Both ways the first try lost work are tested: a held message never ends the chat's own draft, and a quit keeps the held message's text ahead of the draft.
Evidence: cloud run t1071a (the branch on main 6c2e37b77): 1421 desktop tests passed, clippy and the QML lint clean. Five faults put into the backend one at a time, each red only where predicted: the rich send takes the draft for its own, the flag isn't taken with that message, plain text always ends the draft, a clip always ends it, the flag isn't forgotten at another chat. Seven in the QML, each red in the new tests, among them the old way through the box, the draft's quote or time going along, a waiting message ending the draft.
#1: tst_new_chat_first_message_keeps_the_draft.qml (plain and formatted text, a picture, a file, a clip).
#2: the same tests read the draft after the message has gone; a_rich_send_that_isnt_the_chats_draft_leaves_it and plain_text_and_a_clip_that_arent_the_draft_leave_it for the backend; tst_first_message_clip.qml for a message that waits.
#3: the draft in those tests has a quote and a time.

Found while #1175 was built on this (2026-12-27), before it was pushed: a message waiting beside the box whose clip could not be stored was taken into the box by a binding that still had the chat you had just left. With a clip of its own in that chat's box, the message came into the box of the chat you opened, and Send there would have sent it to the wrong people; one that failed while another chat was open never came back. The box asks by the chat open now. Tests: tst_new_chat_first_message_keeps_the_draft.qml test_one_that_failed_never_comes_into_another_chats_box and test_one_that_failed_elsewhere_is_in_its_box_when_you_return, each red alone in a drill of its own and both red without the fix.

Codex on #1187 (2026-12-27), three findings, all right, each fixed with tests that are red without it: (1) the form's message had lost the box's check for link previews, so the linked page was loaded with Optional connected experiences off or where the messaging policy forbids previews; ComposeSend.go asks now for every message (tst_compose_send.qml test_a_preview_goes_only_where_the_chat_takes_them, tst_new_chat_first_message_keeps_the_draft.qml test_no_preview_where_theyre_off, one row per switch). (2) A message whose clip could not be stored stayed out of sight while the box had a clip of its own, also after that was sent or taken out; it comes into the box then (test_one_that_failed_is_in_the_box_once_your_clip_is_gone). (3) At a quit, a draft from another device lost its formatting, mentions and pictures, and a kept message that could not go brought its document head into the draft; both are read whole (tst_first_message_clip.qml test_quitting_keeps_the_drafts_own_form).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A first message from the New chat form into a chat with a kept draft goes with only what the form set, and the draft (text, quote, time, delivery option, files) stays as it was. A message that can't go comes into the box ahead of the draft with its reason; one that waits for its clip waits beside the box.
Not seen live (not a criterion).
<!-- SECTION:FINAL_SUMMARY:END -->
