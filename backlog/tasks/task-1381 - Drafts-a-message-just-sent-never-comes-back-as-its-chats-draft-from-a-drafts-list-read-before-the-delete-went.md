---
id: TASK-1381
title: >-
  Drafts: a message just sent never comes back as its chat's draft from a drafts
  list read before the delete went
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-28T04:06:00Z'
updated_date: '2026-12-28T06:26:00Z'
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
- [x] #1 While a chat's own save or delete of its draft waits for its answer, a drafts list changes nothing for that chat; the next one decides
- [x] #2 A draft deleted from here comes back from no later-applied list in the same run, also where its delete failed; another device's own draft of that chat still arrives
- [x] #3 A text written again under the same id follows other devices' changes as before, and a discarded conflict is offered again only if its delete failed
- [x] #4 Tests for each case as a sequence of a save's steps and lists, each with a red drill
- [x] #5 A delete that failed, or never went because OST was closed right after sending, is not forgotten at the next start: the ids to delete are kept on disk with the drafts, bound to their account like the other kept lists, no drafts list brings those texts back, and the delete is tried once more after the start (tests with a restart in between, another account signed in meanwhile, a red drill each)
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

2026-12-28, #1 to #3 (cloud run t1034 on f25739a475): desktop tests 1687 passed, 0 failed; clippy clean both ways. The sequences are in backend_roam_step_tests.rs (a_text_sent_here_comes_back_from_no_list, an_overtaken_saves_answer_brings_no_text_back, a_drafts_list_is_by_thread_newest_first), the wiring in backend_chat_roam_account_tests.rs (a_save_holds_the_lists_back_until_its_answer_is_in). Six red drills, each at its predicted assertion: a waiting save not looked at, the deleted ids not looked at or not noted, an id kept gone after its text was written again, an overtaken save's answer counted, another device's delete left out. #4 stays open for one case: a discarded conflict's id being gone, and back when its delete fails, is checked in the source's order only, without a drill.

Built so far (#1238): #1 to #3, and #4 but for the discarded conflict's drill. While a chat's own save or delete of its draft waits for its answer, a drafts list changes nothing for it, and a draft deleted from here stays gone for the run. Open: that drill, and #5, the ids to delete kept on disk and the delete tried once more after a restart.

2026-12-28, #5 as built (follow-up): draft_deletes.rs keeps {id, chat, account, time, a digest of the text} in draft-deletes.json from the send until the delete is answered. After a start no list brings such a draft back, and the first drafts list has it deleted once more, with its own account's sign-in only. A draft another device wrote on in since the send (its text differs and it is newer) is not deleted and arrives: this goes beyond Teams, where a delete always wins for 24 hours. It is on purpose (confirmed by the coordinator): nobody's later words are lost. What this run sent before its first drafts list is left to its own save, and each kept one is looked at again right before its delete: a text written again under the same id would have gone with it (found in the coordinator's review). teams-cli logout now also removes this file and scheduled-cancels.json, which it had left until the desktop's next start.

2026-12-28, #4 and #5 (cloud run t1381b on 387528be7a): 1693 desktop and 5174 engine tests passed, 0 failed; clippy clean both ways. 15 red drills, each at its predicted assertion: a start that doesn't hide the kept ids or hides one a draft has now, a second send keeping the first's time, no age limit, a sign-out that leaves them, the text or the time not looked at, a draft deleted there not told, a discarded conflict not left out or not given back when its delete failed, a draft changed since taken for what roamed, the digest not kept or with the quote in it, teams-cli logout leaving the file, and this run's own drafts taken for an earlier run's. The requests themselves were not run against the service: roaming is off in the test tenant.

Rebased after #1155 (TASK-1179): teams-cli logout already removes scheduled-cancels.json there, so this change adds only draft-deletes.json to its list and to the documents.
<!-- SECTION:NOTES:END -->

2026-12-28, after the review of the pull request, one rule: a kept draft is deleted only when a drafts list shows it as it went from here. One the list doesn't show waits for a list that does (a list is one page of 200); before, it was deleted unseen. Its time is that of the send, however long its delete waits and however often it's tried. Every list decides about every kept draft, also about a delete of this run that failed, not only the first list of a start; one delete of a draft at a time. The answer of a save that was on its way when the message was sent leaves the draft to be deleted, by the text that save put there. Cloud run t1381c on 573f3978e1: check, both clippys and fmt clean, the 100 draft tests passed, 9 red drills, each at its predicted assertion alone.

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A message just sent or scheduled, or a text just cleared, doesn't come back into its chat's box as a draft where Teams syncs drafts between devices. While a chat's own save or delete waits for its answer, a drafts list changes nothing for that chat, and what was deleted from here stays gone. Its id is kept on disk, with its account and a digest of the text, until the delete is answered; a delete that failed, or never went, goes again as soon as a drafts list shows that draft as it was sent. One that a list doesn't show waits, 30 days at most. A draft another device wrote on in since the send arrives and is not deleted, on purpose unlike Teams, where a delete wins for 24 hours. teams-cli logout removes the kept file too. Tests and red drills for each case; not seen live.
<!-- SECTION:FINAL_SUMMARY:END -->
