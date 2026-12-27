---
id: TASK-1315
title: >-
  The small reply fields empty themselves even when the backend can't send the
  reply
status: In Progress
assignee: []
created_date: '2026-12-27T15:54:00Z'
updated_date: '2026-12-27T17:18:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code. A channel window's inline reply, the main window's (send_reply), Activity's post view, Discover's cards and a card's button hand their text over by a signal and empty themselves at once. send_reply and send_thread_reply can't write to a legacy @thread.skype channel the teams list doesn't have (left, or not loaded yet): send_reply returns without a word, send_thread_reply's reason is dropped by these callers, and the text is gone. Rare, as every other channel passes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of these fields keeps its text and shows why when the reply can't be sent (tests, red without the fix)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-27, each way a small field sends a channel reply, read again in the code.
- Discover's card: its box emptied and closed whatever the send said. It keeps the text, stays open and shows the reason (send_says_no.test.mjs, red without the fix).
- A card's button, a suggested action and Activity's post view: nothing is typed there, so the reason is a toast. Main.qml sends these through one function, replyInThread; the test refuses a second way.
- A channel window's and the main window's reply box: since they became compose boxes they keep their text by themselves (tst_compose_box_refusal.qml). The old way, ChannelPosts' signal reply, Conversation's sendReply and the backend's send_reply and enqueue, had only the test harness as a caller. It is gone; --reply-test sends through send_thread_reply.
<!-- SECTION:NOTES:END -->
