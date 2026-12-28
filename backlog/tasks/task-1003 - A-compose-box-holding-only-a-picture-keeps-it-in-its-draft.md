---
id: TASK-1003
title: A compose box holding only a picture keeps it in its draft
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-22T16:43:00Z'
updated_date: '2026-12-27T22:09:00Z'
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
- [x] #1 A box holding only pictures (pasted or attached as media) keeps them in its chat's draft, and they come back after switching chats and after a restart
- [ ] #2 The Drafts list shows such a draft as Teams does
- [x] #3 Tests: a picture-only box survives a chat switch and a restart
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams on the web as OST Test 1: paste a picture alone into a chat, open another chat, read the row in the Drafts list.
2. The same in OST; compare the two rows (OST's reads only "You: " today, by the code).
3. If they differ: give the row what Teams shows, with a test. That is #2.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (meetx, main d32e915dd; code and tests read, nothing run): #1 NO TEST, premise likely wrong: a probe shows getText() of a picture-only RichText box is U+FFFC, which trim() keeps, so draftState saves it and store_draft keeps it today; nothing asserts it. #2 LIVE: Teams web, OST Test 1 on linuxlt, paste a picture alone, switch away, read the Drafts row; compare OST (draft_preview strips U+FFFC, row reads 'You: '). #3 NOT BUILT.

Built so far: #1 and #3. No code changed: a box holding only a pasted picture, a sticker or a GIF kept it already, in a thread's reply box too; tst_draft_picture_only.qml now holds it over a switch and over a restart (the pane opened anew from the saved draft). Drill Q6 (ComposeBox.qml, a box without words counts as empty) turns its three rows and the thread's red; cloud run of 2026-12-27 on 703604984 (these commits on the pull requests ahead of them). --draft-picture-test (HarnessMode_draft_picture_test.qml) does the same with the app's own drafts file and a real restart: green in the cloud run of 2026-12-27 on c167c178a, red with drill Q6 only after the restart ("second: ... not its picture" for all three), green again without it. Missing: #2, how Teams' Drafts list shows such a draft.
<!-- SECTION:NOTES:END -->
