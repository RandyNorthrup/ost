---
id: TASK-1341
title: >-
  Chat: what you were writing in a chat is lost when New chat sends a message to
  it
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T19:32:00Z'
updated_date: '2026-12-28T06:27:00Z'
labels:
  - bug
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
You write something in a chat and don't send it. Then you send a message to the same person or group from New chat. New chat's message goes through that chat's compose box, and what you had been writing there is gone: the box is empty afterwards, and so is the chat's kept draft.

Found while going over the places that replace the box's content for TASK-1083. Shown by a test on its branch (text only); main has the same lines (Conversation.qml, adoptAndSend). 0.6.9 has it too. No privacy or security matter.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What you were writing in a chat is still in its compose box after New chat has sent a message to that chat: text, formatting, pictures, files, cloud files, a clip, the quote, the delivery option and the time
- [x] #2 The message New chat sends goes out alone: nothing of what you were writing goes with it
- [x] #3 The same while New chat's message waits for its video clip, and when it can't be sent
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TASK-1071 (#1187, first commit a44d4c8352) had fixed it on main before this was looked into: New chat's message goes beside the chat's compose box, not through it, so there is nothing to put back. No app code changed for this task; what it adds is tst_new_chat_keeps_your_draft.qml, 21 cases.
Evidence (2026-12-28): 21 of 21 on main 17e154c1cb with Qt 6.11.2 and with 6.10.2, and on the code of TASK-1083 joined with main a08a08e36c. On a44d4c8352^, the commit before the fix, 18 cases are red because what you were writing is gone. The case with nothing in the box is red there too, for another reason: the message went through the box, where the test's stand-in for RichText hands back HTML, so it went as formatted text and not as plain. That one shows no loss.
#1: test_what_you_were_writing_is_there_after_it_went, all that Send would take from the box compared before and after, and the kept draft: text, formatting, a picture, a quote with text and alone, the delivery option, the time, files, a cloud file, a clip. test_yours_still_going_up_stays_yours: a file and a clip still uploading go on, and nothing is sent by itself when they're there.
#2: the same tests read what went: the one message, without your quote, delivery option or time; test_its_own_files_go_and_yours_stay.
#3: test_one_with_a_clip_waits_beside_it (its chat open, left, left and back) and test_one_that_cant_go_loses_neither (refused at Send, its clip not stored): it comes into the box ahead of what you were writing.
0.6.x still has the fault; it isn't carried over (coordinator, 2026-12-28).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
What you were writing in a chat stays in its box, and stays its draft, when New chat sends a message to that chat: fixed by TASK-1071, shown here by a test for each thing the box can hold.
RichText is a stand-in in that test, and nothing was seen live.
<!-- SECTION:FINAL_SUMMARY:END -->
