---
id: TASK-1315
title: >-
  The small reply fields empty themselves even when the backend can't send the
  reply
status: To Do
assignee: []
created_date: '2026-12-27T15:54:00Z'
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
- [ ] #1 Each of these fields keeps its text and shows why when the reply can't be sent (tests, red without the fix)
<!-- AC:END -->
