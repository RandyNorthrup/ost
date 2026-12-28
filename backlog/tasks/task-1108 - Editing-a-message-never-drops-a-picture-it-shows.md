---
id: TASK-1108
title: Editing a message never drops a picture it shows
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-24T15:50:00Z'
updated_date: '2026-12-27T07:22:00Z'
labels:
  - compose
  - pictures
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
0.6.5's picture net checks every send path (a picture the box shows that the message wouldn't carry is refused, never dropped), but not the edit paths (edit_message_with, edit_message_rich, edit_scheduled). The glue test (2026-12-24) found that RichText's export never loses a picture's format, so no case is known where an edit loses one; the edit paths should hold the same rule all the same, as a net.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An edit whose HTML shows a picture that no item of the edit's pictures names is refused with the same words as Send, and the edit box keeps it
- [x] #2 Tests on each edit path, with a red drill for each check
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The three edit ways ask Send's own check before anything goes.
2. A refused edit is kept as its message's edit draft.
3. A test for each way and for the open edit box.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: edit_message_rich, edit_message_with and edit_scheduled refuse an edit whose HTML shows a picture that none of its items names, in the words a refused Send has (edit_picture_lost). What the box held is kept as the message's edit draft, with its importance, options and time, and the person is told where; only with a chat, as under none nothing would find it.

Done already asked the same check before it lets go of the box, and keeps it open. That has its test now, for a sent and a scheduled message.

Tests: backend_chat_edit_pictures_tests.rs (six), tst_compose_edit_picture.qml.

Red without it: each edit way's check taken out alone, the check answering "nothing lost", and the guard for an edit without a chat each turn their own test red (E1 to E5). Without the question before Done, the QML test is red for both boxes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An edit that would lose a picture its box shows is refused in Send's words, and what was written is kept. No case is known where that happens today; it is a net, like the one for new messages. Not tried in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
