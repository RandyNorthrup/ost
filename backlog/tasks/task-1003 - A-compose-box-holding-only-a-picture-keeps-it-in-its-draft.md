---
id: TASK-1003
title: A compose box holding only a picture keeps it in its draft
status: To Do
assignee: []
created_date: '2026-12-22T16:43:00Z'
updated_date: '2026-12-25T17:12:00Z'
labels:
  - compose
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A chat's draft keeps the box's pictures only when the box also holds text (draftState saves media only with text). A box holding a pasted picture and nothing else comes back empty after a restart or a switch away, and the picture is lost.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A box holding only pictures (pasted or attached as media) keeps them in its chat's draft, and they come back after switching chats and after a restart
- [ ] #2 The Drafts list shows such a draft as Teams does
- [ ] #3 Tests: a picture-only box survives a chat switch and a restart
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 NO TEST, premise likely wrong: a probe shows getText() of a picture-only RichText box is U+FFFC, which trim() keeps, so draftState saves it and store_draft keeps it today; nothing asserts it. #2 LIVE: Teams web, OST Test 1 on linuxlt, paste a picture alone, switch away, read the Drafts row; compare OST (draft_preview strips U+FFFC, row reads 'You: '). #3 NOT BUILT.
<!-- SECTION:NOTES:END -->
