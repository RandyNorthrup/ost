---
id: TASK-1239
title: Received and edited messages keep each blank line between paragraphs
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T01:26:00Z'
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
- [ ] #1 A received message keeps each blank line between paragraphs, as many as it has in a row, also before and after a list, a quote, a code block, a table and a picture, each as tall as one line in Teams
- [ ] #2 The empty paragraphs Teams puts around a GIF, sticker or picture still show as nothing: decided by where an empty paragraph is and what is next to it, with one received fixture per neighbour kind showing that nothing grows
- [ ] #3 Editing such a message in OST shows each blank line in the edit box and sends it back unchanged; editing it twice adds nothing
- [ ] #4 TASK-1180's one empty line after a table is not added a second time through this change
- [ ] #5 Messages OST itself sent with a blank line, read back through the same path, show it too
- [ ] #6 The chat list's preview, notifications and copying a message work as today: a blank line doesn't become a space or "nbsp" there
- [ ] #7 Tests cover each case above, each with a red drill
<!-- AC:END -->
