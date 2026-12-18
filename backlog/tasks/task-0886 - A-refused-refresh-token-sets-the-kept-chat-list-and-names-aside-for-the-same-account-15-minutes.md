---
id: TASK-0886
title: >-
  A refused refresh token sets the kept chat list and names aside for the same
  account, 15 minutes
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-18T18:16:00Z'
updated_date: '2026-12-18T18:54:00Z'
labels:
  - privacy
  - performance
  - 0.6.1
dependencies: []
references:
  - src/auth/oauth.rs
  - src/config/mod.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's 2026-12-18 17:58 UTC re-measure: OST Test 2's refresh token was refused at start, clear_stored_sign_in removed chat-names.json and chat-list.json, and the desktop renewed the same account's sign-in silently 22 s later: the start read the whole list and all 18 untitled group chats' threads again. Teams keeps its local store across token renewals. Decided with the coordinator (2026-12-18): an explicit sign-out still wipes at once; an involuntary end moves the two files aside, tagged with the account's MRI, restored only if the same MRI signs back in within 15 minutes; any other account's sign-in deletes them before anything is loaded, and so does the 15 minutes passing, checked at the next start too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When the sign-in ends because its refresh token was refused, chat-names.json and chat-list.json are moved aside with the account's MRI and the time, not deleted
- [x] #2 The same MRI signing back in within 15 minutes gets them back before anything is loaded; any other account's sign-in deletes them at once
- [x] #3 Once 15 minutes have passed they are deleted, also at the next start (they never outlive a crash); an explicit sign-out still deletes the files and anything set aside at once
- [x] #4 Tests: same MRI within 15 minutes restores, a different MRI deletes, the timeout deletes, an explicit sign-out wipes
- [x] #5 The threat-model/privacy documentation says what is kept, for how long and for whom
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- auth::kept_aside: set_aside (refused refresh: end_stored_sign_in), signed_in (commit_sign_in, before anything loads), at_start (once per process, from the kept files' path getters), sign_out (clear_stored_sign_in). Tag kept-aside.json (MRI lowercase, time), 0600; files renamed to *.aside.
- Docs: data-flows.md rows for chat-list.json and chat-names.json; threat-model.md sign-out row.
- GitHub: clippy clean, 4464 tests pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
When the sign-in ends because its refresh token was refused, the chat list and group chat names kept for the next start are moved aside for the same account instead of deleted: they come back if the same MRI signs back in within 15 minutes, and any other account's sign-in, the 15 minutes passing (checked at the next start too) or an explicit sign-out deletes them.

Why: TASK-0849's 2026-12-18 re-measure: a refused refresh token deleted both files and the same account's silent renewal 22 s later started cold (the whole list and 18 group chats' threads read again). Teams keeps its local store across token renewals.

Tests: same MRI within 15 minutes restores; another MRI deletes; the timeout deletes at sign-in or start; an explicit sign-out wipes. Docs: data-flows.md, threat-model.md. GitHub: clippy clean, 4464 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
