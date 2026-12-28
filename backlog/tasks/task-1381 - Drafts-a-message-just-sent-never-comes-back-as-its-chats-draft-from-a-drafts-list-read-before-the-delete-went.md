---
id: TASK-1381
title: >-
  Drafts: a message just sent never comes back as its chat's draft from a drafts
  list read before the delete went
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-28T04:06:00Z'
updated_date: '2026-12-28T04:08:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Where drafts roam (messaging.enableRoamMessageDraft; off in our tenant, on with OST_ROAM_DRAFTS=1), a draft sent or cleared here is deleted on the chat service only after 400 ms and the request. A drafts list read before that still has it, and apply_roamed (desktop/src/backend_chat.rs) took it as another device's change of a draft gone here: the sent text was the chat's draft again, saved to disk, ready to be sent a second time. The lists are read when a chat opens and right after a message is scheduled, so scheduling one or sending and switching chats at once is enough. Found by reading the code for TASK-1034 (2026-12-28), not seen live. The same way a conflict's Discard was offered once more. Teams keeps a deleted draft's mark for 24 hours and a delete wins (bundle 26334, routeDraftsConflicts), so there it doesn't come back.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While a chat's own save or delete of its draft waits for its answer, a drafts list changes nothing for that chat; the next one decides
- [ ] #2 A draft deleted from here comes back from no later-applied list in the same run, also where its delete failed; another device's own draft of that chat still arrives
- [ ] #3 A text written again under the same id follows other devices' changes as before, and a discarded conflict is offered again only if its delete failed
- [ ] #4 Tests for each case as a sequence of a save's steps and lists, each with a red drill
- [ ] #5 A delete that failed, or never went because OST was closed right after sending, is not forgotten at the next start: the ids to delete are kept on disk with the drafts, bound to their account like the other kept lists, no drafts list brings those texts back, and the delete is tried once more after the start (tests with a restart in between, another account signed in meanwhile, a red drill each)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. RoamSlot: a save waits for its answer (pending) and the ids deleted from here (gone).
2. drafts_read: the list without a waiting chat's drafts and without the deleted ones; apply_roamed reads only through it.
3. A discarded conflict's id is gone too, back when its delete fails.
4. Tests of the sequences; red drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28: the ids deleted from here (RoamSlot's gone) live in memory only, so after a failed delete and a restart the text still comes back as a draft: criterion #5, a follow-up to the first PR (coordinator's review). TASK-1208 has the same question for a draft that did not roam; both can share what is kept on disk.
<!-- SECTION:NOTES:END -->
